use laravel::mail;
use laravel::queue::{Queueable, job};

use crate::mail::ParcelUpdate;
use crate::models::Parcel;

#[derive(Queueable)]
pub struct SendParcelUpdate {
    pub parcel_id: u64,
}

#[job]
impl SendParcelUpdate {
    async fn handle(self) -> laravel::Result<()> {
        let parcel = Parcel::find_or_fail(self.parcel_id).await?;

        mail::to(parcel.receiver_email.as_str())
            .send(ParcelUpdate {
                receiver_name: parcel.receiver_name.clone(),
                tracking_code: parcel.tracking_code.clone(),
                status: parcel.status.clone(),
            })
            .await?;

        Ok(())
    }
}
