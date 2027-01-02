use std::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub struct Clock {
    hours: i32,
    minutes: i32,
}

impl Display for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.hours, self.minutes)
    }
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        let all_minutes = hours * 60 + minutes;
        let minutes = all_minutes.rem_euclid(60);
        let mut hours = all_minutes / 60;
        if all_minutes < 0 && minutes.rem_euclid(60) != 0 {
            hours -= 1;
        }
        hours = hours.rem_euclid(24);
        Clock { hours, minutes }
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        Clock::new(self.hours, self.minutes + minutes)
    }
}
