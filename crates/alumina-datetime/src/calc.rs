//! Calendar arithmetic the widgets and [`Period`](crate::Period) share.

use jiff::Span;
use jiff::civil::{Date, Weekday};

/// The day `day` of `month` of `year`, when there is one (and `year` is within jiff's
/// -9999–9999).
pub(crate) fn ymd(year: i32, month: u32, day: u32) -> Option<Date> {
    Date::new(
        i16::try_from(year).ok()?,
        i8::try_from(month).ok()?,
        i8::try_from(day).ok()?,
    )
    .ok()
}

/// The number of days in `month` (1–12) of `year`.
///
/// # Panics
/// When `month` is not 1–12.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    assert!((1..=12).contains(&month), "month out of range: {month}");
    ymd(year, month, 1).map_or(31, |d| d.days_in_month() as u32)
}

/// `date` moved by `months` calendar months, its day clamped to the last of the target month
/// (Jan 31 + 1 month is Feb 28 or 29).
pub fn add_months(date: Date, months: i32) -> Date {
    Span::new()
        .try_months(months)
        .ok()
        .and_then(|span| date.checked_add(span).ok())
        .unwrap_or(date)
}

/// `date` moved by `years` years, Feb 29 becoming Feb 28 in a common year.
pub fn add_years(date: Date, years: i32) -> Date {
    add_months(date, years.saturating_mul(12))
}

/// `date` moved by `days` days, stopping at the first or last day jiff has.
pub(crate) fn add_days(date: Date, days: i64) -> Date {
    Span::new()
        .try_days(days)
        .map_or(date, |span| date.saturating_add(span))
}

/// The year a US week starting on `start` is numbered in: the year `start` falls in,
/// unless `start` is that year's last Sunday and the next year opens on a Sunday.
fn week_owner_year(start: Date) -> i32 {
    let year = i32::from(start.year());
    let last_sunday = week_start(ymd(year, 12, 31).unwrap_or(start), Weekday::Sunday);
    let next_jan1 = ymd(year + 1, 1, 1).unwrap_or(start);
    if start == last_sunday && next_jan1.weekday() == Weekday::Sunday {
        year + 1
    } else {
        year
    }
}

/// The first day of the week `date` falls in, weeks starting on `first`.
pub fn week_start(date: Date, first: Weekday) -> Date {
    let back = date.weekday().since(first);
    add_days(date, -i64::from(back))
}

/// The first day of `date`'s month.
pub fn month_start(date: Date) -> Date {
    date.first_of_month()
}

/// The weekdays of a week starting on `first`, in order.
pub fn weekdays_from(first: Weekday) -> [Weekday; 7] {
    let mut out = [first; 7];
    for i in 1..7 {
        out[i] = out[i - 1].next();
    }
    out
}

/// How weeks are numbered and which day they start on, as a pair (issue #36).
///
/// The two choices are not independent: a numbering rule names the day its week
/// numbers start on, so combining them freely would leave contradictions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum WeekRule {
    /// ISO 8601: weeks start on Monday, the week holding Jan 4 is week 1.
    /// The default, and what the crate used before `WeekRule` existed.
    #[default]
    Iso,
    /// US convention: weeks start on Sunday, the week holding Jan 1 is week 1.
    Us,
}

impl WeekRule {
    /// The day weeks start on under this rule.
    pub fn first_weekday(self) -> Weekday {
        match self {
            WeekRule::Iso => Weekday::Monday,
            WeekRule::Us => Weekday::Sunday,
        }
    }

    /// The number of `date`'s week under this rule.
    ///
    /// ISO counts from the Monday of the week holding Jan 4 (its week 1 always has
    /// four or more days of the new year); US counts from the Sunday of the week
    /// holding Jan 1, so the first days of January belong to week 1 even when they
    /// fall early in the week.
    pub fn week_number(self, date: Date) -> u32 {
        match self {
            WeekRule::Iso => date.iso_week_date().week() as u32,
            WeekRule::Us => {
                // The week is numbered from the Sunday that opens its year: the first
                // Sunday of the year its own Sunday falls in, unless that Sunday is
                // the year's last and the next year opens on a Sunday, when the week
                // belongs to the year it opens.
                let start = week_start(date, Weekday::Sunday);
                let owner = week_owner_year(start);
                let jan1 = ymd(owner, 1, 1).unwrap_or(start);
                let first = week_start(jan1, Weekday::Sunday);
                let days = start.since(first).map_or(0, |span| span.get_days());
                (days / 7) as u32 + 1
            }
        }
    }

    /// The Monday (ISO) or Sunday (US) of the week `date` falls in.
    pub fn week_start(self, date: Date) -> Date {
        week_start(date, self.first_weekday())
    }

    /// The week number of the week whose first day is `start`, when `start` is the
    /// rule's own first weekday; `None` for a week started on the wrong day.
    pub fn week_number_of_start(self, start: Date) -> Option<u32> {
        (start.weekday() == self.first_weekday()).then(|| self.week_number(start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i16, m: i8, day: i8) -> Date {
        Date::new(y, m, day).unwrap()
    }

    #[test]
    fn month_lengths() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(days_in_month(2026, 4), 30);
    }

    #[test]
    fn months_clamp_the_day() {
        assert_eq!(add_months(d(2026, 1, 31), 1), d(2026, 2, 28));
        assert_eq!(add_months(d(2024, 1, 31), 1), d(2024, 2, 29));
        assert_eq!(add_months(d(2026, 1, 15), -1), d(2025, 12, 15));
        assert_eq!(add_months(d(2026, 11, 3), 14), d(2028, 1, 3));
        assert_eq!(add_years(d(2024, 2, 29), 1), d(2025, 2, 28));
    }

    #[test]
    fn week_starts() {
        // 2026-11-03 is a Tuesday.
        assert_eq!(week_start(d(2026, 11, 3), Weekday::Monday), d(2026, 11, 2));
        assert_eq!(week_start(d(2026, 11, 3), Weekday::Sunday), d(2026, 11, 1));
        assert_eq!(week_start(d(2026, 11, 1), Weekday::Monday), d(2026, 10, 26));
        assert_eq!(week_start(d(2026, 11, 2), Weekday::Monday), d(2026, 11, 2));
        assert_eq!(weekdays_from(Weekday::Sunday)[6], Weekday::Saturday);
    }
}

#[cfg(test)]
mod week_rule_tests {
    use super::*;

    fn d(y: i16, m: i8, day: i8) -> Date {
        Date::new(y, m, day).unwrap()
    }

    #[test]
    fn us_week_starts_on_sunday() {
        // 2026-11-03 is a Tuesday; the US week started Sunday 2026-11-01.
        assert_eq!(WeekRule::Us.week_start(d(2026, 11, 3)), d(2026, 11, 1));
        // ISO starts the same week on Monday 2026-11-02.
        assert_eq!(WeekRule::Iso.week_start(d(2026, 11, 3)), d(2026, 11, 2));
        assert_eq!(WeekRule::default(), WeekRule::Iso);
        assert_eq!(WeekRule::Us.first_weekday(), Weekday::Sunday);
    }

    #[test]
    fn us_week_numbers() {
        // 2026-01-01 is a Thursday: its US week started Sun 2025-12-28, which is the
        // last Sunday of 2025's December and 2026 opens on a Thursday, so the week is
        // numbered in 2025 — and is its week 53.
        assert_eq!(WeekRule::Us.week_number(d(2026, 1, 1)), 53);
        // The week before — Sun 2025-12-21 .. Sat 2025-12-27 — is week 52 of 2025.
        assert_eq!(WeekRule::Us.week_number(d(2025, 12, 27)), 52);
        // The next Sunday, 2026-01-04, is 2026's first Sunday, so it opens 2026 as
        // week 2: the week holding Jan 1 is already week 1.
        assert_eq!(WeekRule::Us.week_number(d(2026, 1, 4)), 2);
        // 2026-11-03 (Tue) is in the week of Sun 2026-11-01, which is 2026's week 45
        // counted from 2026-01-04.
        assert_eq!(WeekRule::Us.week_number(d(2026, 11, 3)), 45);
    }

    #[test]
    fn iso_unchanged() {
        assert_eq!(WeekRule::Iso.week_number(d(2026, 11, 3)), 45);
        // 2027-01-01 is a Friday; its ISO week belongs to ISO year 2026, week 53.
        assert_eq!(WeekRule::Iso.week_number(d(2027, 1, 1)), 53);
    }

    #[test]
    fn weeks_crossing_the_year_boundary() {
        // US: 2026-12-27 (Sun) is 2026's last Sunday and 2027 opens on a Friday, so
        // the week is numbered in 2026 — its week 53 — and 2027-01-02 (Sat) is still
        // in it.
        assert_eq!(WeekRule::Us.week_number(d(2026, 12, 27)), 53);
        assert_eq!(WeekRule::Us.week_number(d(2027, 1, 2)), 53);
        // 2027-01-03 (Sun) is 2027's first Sunday, and 2027 opens on it, so it is
        // week 2: the week holding Jan 1 was week 1.
        assert_eq!(WeekRule::Us.week_number(d(2027, 1, 3)), 2);
        // A December Sunday that is not the last one stays in its own year: 2026-12-20
        // is week 52, counted from 2026-01-04.
        assert_eq!(WeekRule::Us.week_number(d(2026, 12, 20)), 52);
        // ISO: 2027-01-01..03 still belong to ISO week 53 of 2026.
        assert_eq!(WeekRule::Iso.week_number(d(2027, 1, 3)), 53);
        // And 2028-01-01 is a Saturday; its ISO week is week 52 of 2027.
        assert_eq!(WeekRule::Iso.week_number(d(2028, 1, 1)), 52);
    }

    #[test]
    fn week_number_of_start_rejects_wrong_day() {
        let us = WeekRule::Us.week_start(d(2026, 11, 3));
        assert_eq!(WeekRule::Us.week_number_of_start(us), Some(45));
        assert_eq!(WeekRule::Us.week_number_of_start(d(2026, 11, 2)), None);
        let iso = WeekRule::Iso.week_start(d(2026, 11, 3));
        assert_eq!(WeekRule::Iso.week_number_of_start(iso), Some(45));
        assert_eq!(WeekRule::Iso.week_number_of_start(d(2026, 11, 1)), None);
    }
}
