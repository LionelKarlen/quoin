use std::{collections::HashMap, fs::read_to_string, path::PathBuf};

use anyhow::{Context, Result};

pub struct Dict {
    pub keymap: HashMap<String, String>,
}

impl Default for Dict {
    fn default() -> Self {
        Self {
            keymap: HashMap::new(),
        }
    }
}

impl Dict {
    pub fn from_file(path: PathBuf) -> Result<Self> {
        let file = read_to_string(path).context("Failed to open file")?;
        let pairs = file
            .lines()
            .map(|u| u.split_once("->").context("Invalid dictionary").unwrap())
            .map(|(f, t)| (f.to_string(), t.to_string()));

        Ok(Self {
            keymap: HashMap::from_iter(pairs),
        })
    }

    pub fn get_options(&self) -> Vec<String> {
        let mut options: Vec<String> = self.keymap.clone().into_keys().collect();
        options.sort();

        options
    }
}
