use serde::{Deserialize, Serialize};

use crate::action::PermissionAction;
use crate::scope::PermissionScope;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionGrant {
    pub action: PermissionAction,
    pub scope: PermissionScope,
    pub deny: bool,
}
