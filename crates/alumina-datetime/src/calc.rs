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

/// The year a US week starting on `start` is numbered in: its Saturday's year, so
/// the week containing Jan 1 belongs to that year even when it opens in December.
fn week_owner_year(start: Date) -> i32 {
    i32::from(add_days(start, 6).year())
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
/// numbers start on, so combining them freely would leave contradictions. This enum is
/// deliberately exhaustive so callers can build a complete toggle over its rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum WeekRule {
    /// ISO 8601: weeks start on Monday, the week holding Jan 4 is week 1.
    /// The default, and what the crate used before `WeekRule` existed.
    #[default]
    Iso,
    /// US convention: weeks start on Sunday, and the week containing Jan 1 is week 1
    /// of that year. A week belongs to its Saturday's year, so a week that opens in
    /// December and contains Jan 1 is the new year's week 1. Every year has a week 1.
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
    /// holding Jan 1. A US week belongs to its Saturday's year, including when that
    /// year differs from its Sunday's, so the week containing Jan 1 is always week 1.
    pub fn week_number(self, date: Date) -> u32 {
        self.week_year_and_number(date).1
    }

    /// The year and number of `date`'s week under this rule. The year is the ISO
    /// week-numbering year or, for US weeks, the year of the week's Saturday.
    pub(crate) fn week_year_and_number(self, date: Date) -> (i32, u32) {
        match self {
            WeekRule::Iso => {
                let week = date.iso_week_date();
                (i32::from(week.year()), week.week() as u32)
            }
            WeekRule::Us => {
                let start = week_start(date, Weekday::Sunday);
                let owner = week_owner_year(start);
                let first =
                    ymd(owner, 1, 1).map_or(start, |jan1| week_start(jan1, Weekday::Sunday));
                // The owner is the week's Saturday's year, hence start >= first.
                let days = start.since(first).map_or(0, |span| span.get_days());
                (owner, (days / 7) as u32 + 1)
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
        // 2026-01-01 is a Thursday: its US week started Sun 2025-12-28 and is 2026's
        // week 1 because the week contains Jan 1.
        assert_eq!(WeekRule::Us.week_year_and_number(d(2026, 1, 1)), (2026, 1));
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
        // US: 2027 opens on a Friday, so Sun 2026-12-27 .. Sat 2027-01-02 contains
        // Jan 1 and is 2027's week 1.
        assert_eq!(
            WeekRule::Us.week_year_and_number(d(2026, 12, 27)),
            (2027, 1)
        );
        assert_eq!(WeekRule::Us.week_year_and_number(d(2027, 1, 2)), (2027, 1));
        // 2027-01-03 (Sun) opens the following week, 2027's week 2.
        assert_eq!(WeekRule::Us.week_number(d(2027, 1, 3)), 2);
        // A December Sunday that is not the last one stays in its own year: 2026-12-20
        // is week 52, counted from 2026-01-04.
        assert_eq!(WeekRule::Us.week_number(d(2026, 12, 20)), 52);
        // 2023 opens on a Sunday. The preceding week belongs wholly to 2022 and is
        // its week 53, counted from 2022-W01's start on 2021-12-26. 2023-01-01..07
        // is 2023's week 1; neither subtraction can go negative.
        assert_eq!(
            WeekRule::Us.week_year_and_number(d(2022, 12, 25)),
            (2022, 53)
        );
        assert_eq!(
            WeekRule::Us.week_year_and_number(d(2022, 12, 31)),
            (2022, 53)
        );
        assert_eq!(WeekRule::Us.week_year_and_number(d(2023, 1, 1)), (2023, 1));
        assert_eq!(WeekRule::Us.week_year_and_number(d(2023, 1, 7)), (2023, 1));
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

    /// The two `map_or` fallbacks in [`WeekRule::week_year_and_number`] are
    /// unreachable, and this pins why.
    ///
    /// `week_year_and_number` falls back to `start` when `ymd(owner, 1, 1)` fails
    /// and to `0` days when `start.since(first)` fails. Both are dead: `owner` is
    /// the year of `start + 6`, so Jan 1 of `owner` always exists as a `Date`, and
    /// `first` — the Sunday of that Jan 1 — is never after `start`, because a US
    /// week belongs to its Saturday's year. A change that breaks either half would
    /// silently shift a week number rather than fail, so the invariant is asserted
    /// directly instead of through the numbers.
    #[test]
    fn us_week_year_fallbacks_are_unreachable() {
        // (1) `ymd(owner, 1, 1)` succeeds for every year `owner` can take. `owner`
        // comes from `add_days(start, 6).year()`, so it is a `Date`'s own year and
        // always fits the `i16` that `ymd` converts to — the ends of jiff's range
        // included, which is where such a conversion could otherwise fail.
        for year in [-9999, -1, 0, 1, 2026, 9999] {
            assert!(ymd(year, 1, 1).is_some(), "ymd({year}, 1, 1) must succeed");
        }

        // (2) `start >= first` for every date, so `since` cannot fail and cannot
        // be negative. The cases are the ones that straddle a year boundary, where
        // `owner` differs from the date's own year.
        for &(y, m, day) in &[
            (2026, 1, 1),   // Jan 1, a Thursday: its week opened in December 2025
            (2026, 12, 31), // Dec 31: its week's Saturday is in 2027
            (2022, 12, 25), // the boundary the existing tests already cover
            (2023, 1, 1),
            (2027, 1, 2),  // the Saturday of the week holding Jan 1 2027
            (2026, 6, 15), // an ordinary mid-year date, as a control
        ] {
            let date = d(y, m, day);
            let start = week_start(date, Weekday::Sunday);
            let owner = week_owner_year(start);
            let first = week_start(
                ymd(owner, 1, 1).expect("owner's Jan 1 exists"),
                Weekday::Sunday,
            );
            let days = start
                .since(first)
                .expect("first is never after start")
                .get_days();
            assert!(
                days >= 0,
                "start {start:?} must not precede first {first:?} for {date:?}"
            );
            // And the week number it yields is the one the numbering rule gives.
            assert_eq!(
                WeekRule::Us.week_year_and_number(date),
                (owner, (days / 7) as u32 + 1)
            );
        }
    }
}
