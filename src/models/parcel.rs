use laravel::auth::policy;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{TrackingEvent, User};

#[model]
pub struct Parcel {
    pub id: u64,
    pub user_id: u64,
    pub tracking_code: String,
    pub receiver_name: String,
    pub receiver_email: String,
    pub destination: String,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub events: HasMany<TrackingEvent>,
}

pub struct ParcelPolicy;

#[policy]
impl ParcelPolicy {
    pub fn view(user: &User, parcel: &Parcel) -> bool {
        user.id == parcel.user_id
    }

    pub fn update(user: &User, parcel: &Parcel) -> bool {
        user.id == parcel.user_id
    }

    pub fn delete(user: &User, parcel: &Parcel) -> bool {
        user.id == parcel.user_id
    }
}
