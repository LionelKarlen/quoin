use std::fs::File;

use crate::dict::Dict;
use anyhow::Context;

mod dict;

fn main() {
    let base_path = xdg::BaseDirectories::with_prefix("quoin");

    let config_path = match base_path.get_config_file("dict.txt") {
        Some(p) => p,
        None => base_path
            .place_config_file("dict.txt")
            .context("Failed to create config directory")
            .unwrap(),
    };

    let path = match config_path.try_exists() {
        Ok(true) => config_path,
        Ok(false) | Err(_) => {
            let _ = File::create(&config_path)
                .context("Failed to write dictionary file")
                .unwrap();
            config_path
        }
    };

    let dict = Dict::from_file(path)
        .context("Failed to read dictionary")
        .unwrap();

    let mut key = String::new();
    let _ = (std::io::stdin().read_line(&mut key)).unwrap();
    let key = key.trim().to_string();

    match dict.keymap.get(&key) {
        Some(value) => {
            println!("{value}");
        }
        None => {
            println!("")
        }
    }
}
