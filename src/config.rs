use anyhow::{Context, Result};
use std::{
    fs::{File, read_to_string},
    path::PathBuf,
};

use crate::dict::Dict;

pub enum PathKind {
    Default,
    Custom(PathBuf),
}

pub struct ConfigPath {
    path: PathBuf,
}

impl ConfigPath {
    pub fn new(path: PathKind) -> Result<Self> {
        let file_path = match path {
            PathKind::Custom(p) => p,
            PathKind::Default => xdg::BaseDirectories::with_prefix("quoin")
                .get_config_file("dict.txt")
                .context("HOME doesn't exist")
                .unwrap(),
        };

        if !file_path.exists() {
            File::create(&file_path)?;
        }

        Ok(Self { path: file_path })
    }

    pub fn parse(&self) -> Result<Dict> {
        let text = read_to_string(&self.path)?;

        Dict::new(text)
    }
}
