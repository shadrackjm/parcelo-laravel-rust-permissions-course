use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::events::ParcelStatusChanged;
use crate::models::{Parcel, TrackingEvent};

#[laravel::input(fills = TrackingEvent)]
#[validate(authenticated)]
pub struct StoreTrackingEvent {
    #[validate(required, one_of("created", "picked_up", "in_transit", "out_for_delivery", "delivered"))]
    status: String,
    #[validate(required, max_length(255))]
    location: String,
}

pub async fn store(
    mut parcel: Parcel,
    Valid(form): Valid<StoreTrackingEvent>,
) -> laravel::Result<Created<TrackingEvent>> {
    let event = create!(TrackingEvent {
        parcel_id: parcel.id,
        ..form
    })
    .await?;

    update!(parcel { status: &event.status }).await?;

    ParcelStatusChanged { parcel_id: parcel.id }.dispatch().await?;

    Ok(Created(event))
}
