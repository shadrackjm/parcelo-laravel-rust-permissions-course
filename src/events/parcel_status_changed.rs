use laravel::event::Event;

#[derive(Event)]
pub struct ParcelStatusChanged {
    pub parcel_id: u64,
}
