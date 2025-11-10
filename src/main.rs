use crate::dict::Dict;
use anyhow::Context;
use crossbeam_channel::unbounded;
use enigo::Keyboard;

mod dict;
mod ui;

fn main() {
    let mut kb = enigo::Enigo::new(&enigo::Settings::default()).unwrap();
    let path = "./dict.txt";
    let (sender, reciever) = unbounded::<String>();
    let dict = Dict::from_file(path.into())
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
