use combobulate_permissions::PermissionGrant;
use serde::{Deserialize, Serialize};

use crate::credentials::CredentialSource;
use crate::source::UpstreamSource;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpstreamConfig {
    pub source: UpstreamSource,
    pub grants: Vec<PermissionGrant>,
    pub credentials: Option<CredentialSource>,
}
