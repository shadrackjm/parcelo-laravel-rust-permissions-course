use laravel::event::{Event, listener};

use crate::events::ParcelStatusChanged;
use crate::jobs::SendParcelUpdate;

#[listener]
pub async fn notify_receiver(event: Event<ParcelStatusChanged>) -> laravel::Result<()> {
    SendParcelUpdate {
        parcel_id: event.parcel_id,
    }
    .dispatch()
    .await?;

    Ok(())
}
