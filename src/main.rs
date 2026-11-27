#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "betteroffice-diagrams", about = "SigmaOS BetterOffice diagram tool")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("betteroffice-diagrams: no entries configured."),
        Commands::Status => println!("betteroffice-diagrams: ready."),
    }
}
