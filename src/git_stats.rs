use anyhow::{Ok, Result};
use std::path::{Path, PathBuf};
use std::fs::{self};
use git2::{Repository,Sort};
use std::collections::HashMap; 
use chrono::{NaiveDateTime};



#[derive(Debug, Clone)]
pub struct RepoStats {
    pub name: String,
    pub nb_commits: usize,

    //pub first_commit: Option<i64>,
    //pub last_commit: Option<i64>,
    // pub interval_min: Option<i64>
    // pub interval_avg: Option<i64>

    
}

//cette fonction converti les secondes en format: HMS
fn format_duration(seconds: f64) -> String {
    if seconds < 60.0 {
        format!("{:.0} s", seconds)
    } else if seconds < 3600.0 {
        format!("{:.1} min", seconds / 60.0)
    } else {
        format!("{:.2} h", seconds / 3600.0)
    }
}
/*Cett fonction va nous servir pour combter le nombre de commits de chaque contributeurs */
pub fn analyze_repo(path: &Path) -> Result<Option<RepoStats>> {

    // Etape 1: Tenter d’ouvrir le depot si cest un depot:OK sinon NONE 
    let repo = match Repository::open(path) {
        std::result::Result::Ok(r) => r,
        std::result::Result::Err(_) => return Ok(None),
    };

    //Etape2: Ici je recupere le nom des depots, en prenant le dernier segment du chemin passé en parametre
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

    // Etape3: travail sur head du depot: donc le dernier commit de ma branche courante !
    let head= match repo.head(){
        std::result::Result::Ok(h) => h,
        std::result::Result::Err(_) =>{
            return Ok(Some(RepoStats { name, nb_commits: 0}));
        }
    };
    //Etape4:oid= c'est l'identifiant de mon head 
    let id_commit= match head.target(){
        Some(oid)=> oid,
        None=>{
            return Ok(Some(RepoStats { name, nb_commits: (0) }))
        }
    };



    let mut revwalk=  repo.revwalk()?; 
    revwalk.set_sorting(Sort::TOPOLOGICAL | Sort::TIME)?;
    revwalk.push(id_commit)?;


    let mut commit_auteur : HashMap<String, usize> = HashMap::new();  //table de comptage [auteur:nb_commit]
    let mut count = 0usize;
    let mut ts_list:Vec<i64> = Vec::new();
    let mut ecart: Vec<i64>= Vec::new();

    let mut buffer = String::new(); 
    
    

    for id_res in revwalk {
        let id = id_res?;           
        let commit = repo.find_commit(id)?; 

        let auteur= commit.author();
        let email= auteur.email().unwrap_or("unknown").to_string();
        commit_auteur.entry(email).and_modify(|c| *c+=1).or_insert(1); 

        let mut message= commit.message();

        


        println!("MESSAGE D'AUTEUR : {:#?}", message); 

        count += 1;


        let time= commit.time().seconds(); 
        ts_list.push(time);

    }


    if ts_list.len() < 2 {
    println!("Pas assez de commits pour calculer un intervalle.");
    } 
    else {
    ts_list.sort_unstable();

    for i in 1..ts_list.len() {
        ecart.push(ts_list[i] - ts_list[i - 1]);
    }

    let interval_min_commit = ecart.iter().min().copied();
    println!("Interval minimum entre deux commits par depot  : {:?}", interval_min_commit);

    if !ecart.is_empty(){
        let somme: i64= ecart.iter().sum();
        let moy= somme as f64/ ecart.len() as f64;

        println!("Interval moyen entre deux commits par depot : {:?}", moy);
    }
}



println!("\n========== Dépôt : {} ==========", name);
println!("Commits totaux              : {}", count);

// dates globales 
if let (Some(&first), Some(&last)) = (ts_list.first(), ts_list.last()) {
    let first_dt = NaiveDateTime::from_timestamp_opt(first, 0).unwrap();
    let last_dt  = NaiveDateTime::from_timestamp_opt(last, 0).unwrap();
    println!("Premier commit (UTC)        : {}", first_dt);
    println!("Dernier commit (UTC)        : {}", last_dt);
} else {
    println!("(pas assez de commits pour afficher des dates)");
}

// intervalle
if ts_list.len() >= 2 {
    let min_sec = ecart.iter().min().copied();
    let avg_sec = {
        let sum: i64 = ecart.iter().sum();
        Some(sum as f64 / ecart.len() as f64)
    };
    if let Some(s) = min_sec {
        println!("Interval min entre commits  : {}", format_duration(s as f64));
    }
    if let Some(s) = avg_sec {
        println!("Interval moy entre commits  : {}", format_duration(s));
    }
}

// commits par auteur
println!("\n--- Commits par auteur ---");
for (email, n) in &commit_auteur {
    println!("{:40} -> {:3}", email, n);

}
    println!("============================================\n");


    Ok(Some(RepoStats {name, nb_commits: count}))

}



// verifie que le dossier donné en argument contient un dossier ".git"
fn analyse_rep_git(path: &str)-> Result<()>{
    if &path[path.len()-1..] == "/"{
        if !Path::new(&(String::from(path) + ".git")).exists(){
            return Err(anyhow::anyhow!("chemin invalide"));
        }
    }
    else{
        if !Path::new(&(String::from(path) + "/.git")).exists(){
            return Err(anyhow::anyhow!("chemin invalide"));
        }
    }
    return Ok(());
}

// verifie que le dossier path contient un dossier ".git" pour n'importe quel dossiers passé en parametre

fn analyse_rep_git_bis(path: &str)-> Result<()>{
    let depot= Path::new(path); 
    if !depot.join(".git").exists(){
        return Err(anyhow::anyhow!("chemin invalide"));
    }
    return Ok(())
}


//analyse du dossier ".git" et generation d'un vecteur contenant le nombre de commit par contributeur ainsi que leur noms(vecteurs des strcuctures RepoStats)
pub fn analyze_all(root: &str) -> Result<Vec<RepoStats>> {

    let root_path = Path::new(root);

    /*cest un vecteurs des chemins de mes depots git  */
    let mut depots_git: Vec<PathBuf>= Vec::new(); 

    //je verifie si mon dossier root est belle te bien un depot git 
    if !root_path.is_dir(){
        anyhow::bail!("n'est pas un depot git  {}" , root);
    }

    //read_dir() renvoie un iterateur sur les entrés d'un repertoir
    //je parcours les sous repertoires  de mon depots root
    for entry in fs::read_dir(root_path)?{
        let entry= entry?;
        let path= entry.path();   //path ici represente mon sous dossier dans root 

        //si dans root mon sous-dossier est bel et bien un depot git je le ramasse et je le met dans mon vecteur des chemins depots GIT                                                                                                                          
        if path.is_dir(){

            let chemin= path.to_str();
            if let Some(s)= chemin{
                if analyse_rep_git(s).is_ok(){
                    depots_git.push(path);
                }
            }
        }
    }

    let mut vecteur_depots: Vec<RepoStats> = Vec::new(); 

    for dep in depots_git {
        if let Some(stats)= analyze_repo(&dep)?{
            vecteur_depots.push(stats);
        } 
    }
    return Ok(vecteur_depots);   

    /*ouvrir le dossier root et parcourir ses .git et les push dans le vecteur des git;  
    puis pour chaque git recuperer le nb de ses commits par nom de contributeur*/

}




























#[test]
fn analyse_rep_git_test(){
    let root1 = String::from(".");
    let root2 = root1.clone() + "/src";
    let root3 = root1.clone() + "/";
    
    assert!(analyse_rep_git(&root1).is_ok());
    assert_eq!("chemin invalide", analyse_rep_git(&root2).unwrap_err().to_string());
    assert!(analyse_rep_git(&root3).is_ok());
}
