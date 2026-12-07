use laravel::prelude::*;
use serde_json::json;

use crate::models::{Parcel, TrackingEvent};

pub async fn show(Params(code): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let Some(parcel) = Parcel::first_where(Parcel::tracking_code.eq(code)).await? else {
        return Err(laravel::abort(404));
    };

    let events = parcel.events().order_by(TrackingEvent::id.desc()).get().await?;

    Ok(Json(json!({
        "tracking_code": parcel.tracking_code,
        "status": parcel.status,
        "destination": parcel.destination,
        "events": events.iter().map(|event| json!({
            "status": event.status,
            "location": event.location,
            "at": event.created_at,
        })).collect::<Vec<_>>(),
    })))
}
