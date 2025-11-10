use std::fs::File;

use crate::dict::Dict;
use anyhow::Context;
use crossbeam_channel::unbounded;
use enigo::Keyboard;

mod dict;
mod ui;

fn main() {
    let mut kb = enigo::Enigo::new(&enigo::Settings::default()).unwrap();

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

    let (sender, reciever) = unbounded::<String>();
    let dict = Dict::from_file(path)
        .context("Failed to read dictionary")
        .unwrap();
    ui::show_ui(dict.get_options().clone(), sender);

    if let Ok(k) = reciever.recv() {
        match dict.keymap.get(&k) {
            Some(v) => {
                println!("{k}->{v}");
                kb.text(v)
                    .context("Failed to parse dictionary value")
                    .unwrap();
            }
            None => {
                println!("Not found.")
            }
        }
    }
}
