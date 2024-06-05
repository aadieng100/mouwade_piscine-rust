use chrono::{ Datelike, NaiveDate };
pub use chrono::Weekday as wd;

pub fn middle_day(year: i32) -> Option<wd> {
    let year_bisextile = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match year_bisextile {
        true => None,
        false => Some(NaiveDate::from_yo_opt(year, 183)?.weekday()),
    }
}
