use crate::config::ConfigPath;
use anyhow::Result;

mod config;
mod dict;

fn main() -> Result<()> {
    let config = ConfigPath::new(config::PathKind::Default)?;

    let dict = config.parse()?;

    let mut key = String::new();
    let _ = (std::io::stdin().read_line(&mut key)).unwrap();
    let key = key.trim().to_string();

    match dict.keymap.get(&key) {
        Some(value) => {
            println!("{value}");
        }
        None => {
            println!()
        }
    };
    Ok(())
}
