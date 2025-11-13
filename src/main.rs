use anyhow::Result;

mod cli;// à ne pas toucher
mod config;// à ne pas toucher
mod git_stats;// a compléter
mod command_exec;// a compléter
mod report;// a compléter

fn main() -> Result<()> {

    //les argument donné lors de l'execution du programme sont mit dans une structure de type cli::Args que l'on nommera "args"
    let args = cli::parse_args();
    
        // args.root_dir = chemin du dossier ".git" que l'on veut analyser
        // args.input_csv = le chemin d'un fichier csv contenant les nom, prénom et autre donnée des contributeur
        // args.output_csv = le nom du fichier csv que l'on generera a partir des données de args.input_csv et args.root_dir
        // args.config_path = la ou les commandes à executer
    println!("{:?}", args);
    
    
    // la ou les commande à executer sont mit dans une structure de type config::Config que l'on nommera "config" 
    //let config = config::load(&args.config_path)?;
    


    // les nombre de commit par contributeur du dossier .git à analyser sont mit dans "stats"
    let stats = git_stats::analyze_all(&args.root_dir)?;

    for s in &stats {
    println!("{:?}", s);
}
    
    // execution des commande stocké dan config, les resultat seront socket dans "results"

    
    //let results = command_exec::run_all(&config)?;
    
    // genere le fichier csv des stats du dossier .git
    report::generate(&args.input_csv, &args.output_csv, &stats)?;

    Ok(())
}
