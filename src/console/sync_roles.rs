use laravel::console::{Console, command};

use crate::permissions;

/// Create the roles and permissions Parcelo needs.
#[command("roles:sync")]
pub async fn sync_roles(console: &mut Console) -> laravel::Result<()> {
    permissions::sync().await?;

    console.success("Roles and permissions are up to date.");

    Ok(())
}
