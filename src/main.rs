use crate::dict::Dict;
use anyhow::Context;

mod dict;
mod ui;

fn main() {
    let path = "./dict.txt";
    let dict = Dict::from_file(path.into())
        .context("Failed to read dictionary")
        .unwrap();
    ui::show_ui(dict.get_options().clone());
}
