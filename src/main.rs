use crate::{
    cli::{Cli, ModeCommand},
    config::ConfigPath,
};
use anyhow::Result;
use clap::Parser;

mod cli;
mod config;
mod dict;

fn main() -> Result<()> {
    let args = Cli::parse();

    let path = args.get_path();
    let config = ConfigPath::new(path)?;

    if args.mode == ModeCommand::Init {
        println!("Init complete");
    }

    if args.mode == ModeCommand::Stdio {
        let dict = config.parse()?;

        let mut key = String::new();
        let _ = (std::io::stdin().read_line(&mut key)).unwrap();
        let key = key.trim().to_string();

        let value = dict.lookup(key);
        println!("{value}");
    }
    Ok(())
}
