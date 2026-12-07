use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::events::ParcelStatusChanged;
use crate::models::{Parcel, ParcelPolicy, TrackingEvent, User};

#[laravel::input(fills = TrackingEvent)]
#[validate(authenticated)]
pub struct StoreTrackingEvent {
    #[validate(required, one_of("created", "picked_up", "in_transit", "out_for_delivery", "delivered"))]
    status: String,
    #[validate(required, max_length(255))]
    location: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut parcel: Parcel,
    Valid(form): Valid<StoreTrackingEvent>,
) -> laravel::Result<Created<TrackingEvent>> {
    user.authorize(ParcelPolicy::update, &parcel).await?;

    let event = create!(TrackingEvent {
        parcel_id: parcel.id,
        ..form
    })
    .await?;

    update!(parcel { status: &event.status }).await?;

    ParcelStatusChanged { parcel_id: parcel.id }.dispatch().await?;

    Ok(Created(event))
}
