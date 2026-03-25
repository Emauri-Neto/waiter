use std::{collections::HashMap, path::PathBuf};
use colored::Colorize;
use serde::{Deserialize, Serialize};
/*
* Text icons terminal
* » • ·
*/

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    name: String,
    ignore: HashMap<String, bool>,
    cmd: Vec<String>
}

async fn create_config_file(path: &mut PathBuf) -> std::io::Result<()> {
    let conf = Config {
        name: String::new(),
        ignore: HashMap::new(),
        cmd: vec!["".to_owned()]
    };

    tokio::fs::write(path, serde_json::to_string_pretty(&conf)?).await
}

pub async fn load_config(path: &PathBuf) -> std::io::Result<Config> {
    Ok(serde_json::from_str(&tokio::fs::read_to_string(path).await?)?)
}

pub async fn initialize_waiter_config(path: PathBuf) -> std::io::Result<()> {
    let mut path = path.clone();
    path.push("waiter.json");

    if !path.exists() {
        match create_config_file(&mut path).await {
            Ok(_) => eprintln!("» Configuração {} em {}", "criada".green(), path.display()),
            Err(e) => panic!("Erro criando arquivo de configuração: {}", e),
        }
    }

    Ok(())
}
