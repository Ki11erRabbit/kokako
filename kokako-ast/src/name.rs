use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(PartialEq)]
pub struct Name {
    /// something like `std/core`
    pub module_name: String,
    pub module_hash: u64,
    /// something like `int`
    pub local_name_qualifier: String,
    pub local_hash_qualifier: u64,
    /// something like `show`
    pub stem_name : String,
    pub stem_hash: u64,
}

impl Name {
    pub fn new_stem(stem_name: String) -> Self {
        let mut hasher = DefaultHasher::new();
        stem_name.hash(&mut hasher);
        let stem_hash = hasher.finish();
        let mut hasher = DefaultHasher::new();
        String::new().hash(&mut hasher);
        let empty_hash = hasher.finish();
        Name {
            module_name: String::new(),
            module_hash: empty_hash,
            local_name_qualifier: String::new(),
            local_hash_qualifier: empty_hash,
            stem_name,
            stem_hash,
        }
    }

    pub fn new(module_name: String, local_name_qualifier: String, stem_name: String) -> Self {
        let mut hasher = DefaultHasher::new();
        module_name.hash(&mut hasher);
        let module_hash = hasher.finish();
        let mut hasher = DefaultHasher::new();
        local_name_qualifier.hash(&mut hasher);
        let local_hash_qualifier = hasher.finish();
        let mut hasher = DefaultHasher::new();
        stem_name.hash(&mut hasher);
        let stem_hash = hasher.finish();
        Self {
            module_name,
            module_hash,
            local_name_qualifier,
            local_hash_qualifier,
            stem_name,
            stem_hash,
        }
    }
}

impl std::fmt::Debug for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.module_name.is_empty() {
            write!(f, "{}{}", self.local_name_qualifier, self.stem_name )
        } else if self.local_name_qualifier.is_empty() && self.stem_name.is_empty() {
            write!(f, "{}", self.module_name)
        } else {
            write!(f, "{}/{}{}", self.module_name, self.local_name_qualifier, self.stem_name)
        }
    }
}

pub type ModuleName = Name;