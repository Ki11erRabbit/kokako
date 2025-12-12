use std::path::{PathBuf};

pub mod span;
pub mod outer;
pub mod name;

pub struct Source {
    pub path: PathBuf,
    pub content: String,
}

impl Source {
    pub fn new(path: PathBuf, content: String) -> Self {
        Self { path, content }
    }
}

impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path
    }
}

pub enum Visibility {
    Public,
    Private,
}