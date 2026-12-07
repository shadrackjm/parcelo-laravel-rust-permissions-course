mod inspire;
mod mark_stale;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("parcels:mark-stale").daily_at("02:00");
}
