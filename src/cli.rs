use clap::Parser;

#[derive(Parser)]
#[command(name = "portscanner", version, about = "Scanner de ports TCP")]
pub struct Cli {
    #[arg(help = "Adresse IP, nom de domaine ou URL à scanner")]
    pub host: String,

    #[arg(
        default_value = "1-1024",
        help = "Ports à scanner, par exemple 80, 1-1024 ou 22,80,8000-8100"
    )]
    pub ports: String,

    #[arg(
        short,
        long,
        default_value_t = 200,
        value_parser = clap::value_parser!(u32).range(1..=5000),
        help = "Nombre de threads"
    )]
    pub threads: u32,

    #[arg(
        short = 'w',
        long,
        default_value_t = 1000,
        value_parser = clap::value_parser!(u64).range(1..=60000),
        help = "Délai d'attente par port en millisecondes"
    )]
    pub timeout: u64,

    #[arg(short, long, help = "Récupère la bannière des services ouverts")]
    pub banner: bool,

    #[arg(long, help = "Affiche le résultat au format JSON")]
    pub json: bool,
}
