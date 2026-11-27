#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-statsmodels", about = "SigmaOS Statsmodels manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-statsmodels: no entries configured."),
        Commands::Status => println!("sigmaos-statsmodels: ready."),
    }
}
