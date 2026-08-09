use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpstreamSource {
    GitHttps { url: Url },
    LocalPath { path: PathBuf },
}
