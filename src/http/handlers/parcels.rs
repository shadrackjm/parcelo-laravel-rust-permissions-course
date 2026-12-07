use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;

use crate::models::{Parcel, ParcelPolicy, User};

#[laravel::input(fills = Parcel)]
#[validate(authenticated)]
pub struct StoreParcel {
    #[validate(required, max_length(255))]
    receiver_name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    receiver_email: String,
    #[validate(required, max_length(255))]
    destination: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<laravel::pagination::Paginator<Parcel>>> {
    let parcels = Parcel::query()
        .filter(Parcel::user_id.eq(user.id))
        .order_by(Parcel::id.desc())
        .paginate(15)
        .await?;

    Ok(Json(parcels))
}

pub async fn all() -> laravel::Result<Json<laravel::pagination::Paginator<Parcel>>> {
    let parcels = Parcel::query().order_by(Parcel::id.desc()).paginate(15).await?;

    Ok(Json(parcels))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreParcel>,
) -> laravel::Result<Created<Parcel>> {
    let parcel = create!(Parcel {
        user_id: user.id,
        tracking_code: tracking_code(),
        ..form
    })
    .await?;

    Ok(Created(parcel))
}

pub async fn show(Authenticated(user): Authenticated<User>, parcel: Parcel) -> laravel::Result<Json<Parcel>> {
    user.authorize(ParcelPolicy::view, &parcel).await?;

    Ok(Json(parcel))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut parcel: Parcel,
    Valid(form): Valid<StoreParcel>,
) -> laravel::Result<Json<Parcel>> {
    user.authorize(ParcelPolicy::update, &parcel).await?;

    update!(parcel { ..form }).await?;

    Ok(Json(parcel))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, parcel: Parcel) -> laravel::Result<NoContent> {
    user.authorize(ParcelPolicy::delete, &parcel).await?;

    parcel.delete().await?;

    Ok(NoContent)
}

fn tracking_code() -> String {
    format!("PCL-{}", str::random(10).to_uppercase())
}
