use std::collections::HashMap;

use anyhow::{Context, Result};

pub struct Dict {
    pub keymap: HashMap<String, String>,
}

impl Dict {
    pub fn new(text: String) -> Result<Self> {
        let pairs = text
            .lines()
            .map(|u| u.split_once(";").context("Invalid dictionary").unwrap())
            .map(|(f, t)| (f.to_string(), t.to_string()));

        Ok(Self {
            keymap: HashMap::from_iter(pairs),
        })
    }
}
