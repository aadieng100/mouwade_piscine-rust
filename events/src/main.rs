use chrono::Duration;
use events::Event::*;
#[allow(unused_imports)]
use events::{Notification, Position};
#[allow(dead_code)]
fn main() {
    let remainder = Remainder("Go to the doctor");
    println!("{}", remainder.notify());
    let registration = Registration(Duration::seconds(49094));
    println!("{}", registration.notify());
    let appointment = Appointment("Go to the doctor");
    println!("{}", appointment.notify());
    let holiday = Holiday;
    println!("{}", holiday.notify());
}
