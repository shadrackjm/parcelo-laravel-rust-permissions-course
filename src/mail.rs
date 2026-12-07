use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Your parcel {tracking_code} is now {status}")]
pub struct ParcelUpdate {
    pub receiver_name: String,
    pub tracking_code: String,
    pub status: String,
}
