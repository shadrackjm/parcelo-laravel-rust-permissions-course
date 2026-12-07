use laravel::console::{Console, command};
use laravel::db::values;
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::models::Parcel;

/// Mark parcels with no news for a while as stale.
#[command("parcels:mark-stale")]
pub async fn mark_stale(
    /// Days without a tracking update before a parcel is stale.
    #[arg(long, default_value_t = 14)]
    days: i64,
    console: &mut Console,
) -> laravel::Result<()> {
    let cutoff = laravel::now().minus(days.days());

    let count = Parcel::query()
        .filter(
            Parcel::status.ne("delivered")
                & Parcel::status.ne("stale")
                & Parcel::updated_at.lt(cutoff),
        )
        .update_values(values! { status: "stale" })
        .await?;

    console.success(format!("Marked {count} parcel(s) as stale."));

    Ok(())
}
