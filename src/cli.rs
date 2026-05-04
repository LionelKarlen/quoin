use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::config::PathKind;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub mode: ModeCommand,

    /// Specify dictionary path. If not specified, uses ~/.config/quoin/dict.txt
    #[arg(short, long = "dict", value_name = "FILE")]
    dict_path: Option<PathBuf>,
}

impl Cli {
    pub fn get_path(&self) -> PathKind {
        match &self.dict_path {
            Some(path) => PathKind::Custom(path.into()),
            None => PathKind::Default,
        }
    }
}

#[derive(Subcommand, Debug, PartialEq, Eq)]
pub enum ModeCommand {
    /// Initialise an empty dictionary file. If a dict argument is passed, the file will be created there
    Init,
    /// Read key from Stdin, and output to Stdout. Expects only one key to be looked up.
    Stdio,
}
