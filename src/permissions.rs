use spatie_permission::{PermissionConfig, PermissionRegistrar, Subject};

const GUARD: &str = "web";

/// Each role and the permissions it grants.
pub const ROLES: [(&str, &[&str]); 4] = [
    ("sender", &["create parcels"]),
    ("courier", &["add tracking events"]),
    ("super admin", &[]),
    ("admin", &["create parcels", "add tracking events", "view all parcels", "delete parcels"]),
];

/// Create every role and permission, and attach them. Safe to run again.
pub async fn sync() -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;

    for (name, permissions) in ROLES {
        let role = registrar.find_or_create_role(name, GUARD, None).await?;

        for permission in permissions {
            let permission = registrar.find_or_create_permission(permission, GUARD).await?;
            role.give_permission_to(&permission).await?;
        }
    }

    Ok(())
}

/// The registrar the whole app uses. A user with the super admin role passes every permission check.
pub fn registrar() -> laravel::Result<PermissionRegistrar> {
    Ok(PermissionRegistrar::new(PermissionConfig::default())?.before(|subject: Subject| async move {
        let registrar = laravel::resolve::<PermissionRegistrar>().await?;
        let super_admin = registrar.user(subject)?.has_role("super admin").await?;

        Ok(super_admin.then_some(true))
    }))
}
