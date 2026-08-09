use crate::{PermissionAction, PermissionGrant, PermissionScope};

pub fn is_allowed(
    _grants: &[PermissionGrant],
    _action: PermissionAction,
    _scope: &PermissionScope,
) -> bool {
    todo!()
}
