use spatie_permission::PermissionRegistrar;

const GUARD: &str = "web";

/// Each role and the permissions it grants.
pub const ROLES: [(&str, &[&str]); 3] = [
    ("sender", &["create parcels"]),
    ("courier", &["add tracking events"]),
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
