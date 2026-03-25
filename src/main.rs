use std::path::PathBuf;
use clap::{Parser};
use colored::Colorize;
use config::initialize_waiter_config;
use crate::config::load_config;
mod cli;
mod config;

#[derive(Debug, clap::Parser)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>
}

#[derive(Debug, clap::Subcommand)]
enum Commands {
    Init {
        #[arg(long, default_value = ".", help = "Inicializar a configuração do Waiter")]
        path: PathBuf
    },

    Start {
        #[arg(long, default_value = ".", help = "Inicializar waiter")]
        path: PathBuf
    }
}

#[tokio::main]
async fn main() {
    match Args::parse().command {
        Some(Commands::Init { path }) => initialize_waiter_config(path).await.expect("Error inicializando configuração"),
        Some(Commands::Start { path }) => {
            if let Ok(conf) = load_config(&path).await {
                println!("{:?}", conf);
            } else {
                eprintln!("» Arquivo de configuração {}", "não encontrado".red());
                eprintln!("\t · Primeiro, crie um com: waiter init")
            }
        },
        None => todo!(),
    }
}
