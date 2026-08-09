use combobulate_core::CombobulateError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub entries: Vec<ManifestEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub name: String,
    pub requires: Vec<String>,
    pub conflicts: Vec<String>,
}

pub fn parse(_json: &str) -> Result<Manifest, CombobulateError> {
    todo!()
}
