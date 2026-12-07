use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Parcel;

#[model]
pub struct TrackingEvent {
    pub id: u64,
    pub parcel_id: u64,
    pub status: String,
    pub location: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub parcel: BelongsTo<Parcel>,
}
