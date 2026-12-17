//! The words the widgets show, and the settings every calendar shares.

use std::sync::{Arc, LazyLock};

use jiff::ZonedDateTime;
use jiff::civil::{Date, Weekday};

use crate::{CalendarIcons, PeriodKind, WeekRule};

/// Every word the widgets show. [`Labels::default`] is English; an app passes its own
/// translation (corundum's Fluent strings, say) through [`CalendarConfig::labels`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Labels {
    /// January to December, as a heading reads them.
    pub months: [String; 12],
    /// January to December, short, for the month grid.
    pub months_short: [String; 12],
    /// Monday to Sunday, short, for the heading of the day grid.
    pub weekdays_short: [String; 7],
    /// The heading of the week-number column.
    pub week_column: String,
    /// The names of the kinds of period, for the switch between them.
    pub day: String,
    pub week: String,
    pub month: String,
    pub year: String,
    pub range: String,
    pub today: String,
    pub now: String,
    pub clear: String,
    pub previous: String,
    pub next: String,
    /// The tooltip of the heading that zooms out to the months / the years.
    pub choose_month: String,
    pub choose_year: String,
    pub am: String,
    pub pm: String,
    /// What a picker button reads with nothing picked.
    pub none: String,
    /// The text field's hint in the period picker.
    pub period_hint: String,
    /// How the month heading reads: `{month}` for the month name, `{year}` for the year.
    /// English default: `"{month} {year}"` (November 2026). Japanese: `"{year}年{month}"`.
    pub month_heading: String,
    /// How the year heading reads in the months view: `{year}` for the year.
    /// English default: `"{year}"`. Japanese: `"{year}年"`.
    pub year_heading: String,
    /// Whether AM/PM comes before the hour (Japanese) or after (English).
    pub ampm_first: bool,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            months: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .map(String::from),
            months_short: [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]
            .map(String::from),
            weekdays_short: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].map(String::from),
            week_column: "W".into(),
            day: "Day".into(),
            week: "Week".into(),
            month: "Month".into(),
            year: "Year".into(),
            range: "Range".into(),
            today: "Today".into(),
            now: "Now".into(),
            clear: "Clear".into(),
            previous: "Previous".into(),
            next: "Next".into(),
            choose_month: "Choose a month".into(),
            choose_year: "Choose a year".into(),
            am: "AM".into(),
            pm: "PM".into(),
            none: "—".into(),
            period_hint: "2026-11-03, 2026-W45, 2026-11, 2026 …".into(),
            month_heading: "{month} {year}".into(),
            year_heading: "{year}".into(),
            ampm_first: false,
        }
    }
}

impl Labels {
    pub fn month(&self, month: u32) -> &str {
        &self.months[(month.clamp(1, 12) - 1) as usize]
    }

    pub fn month_short(&self, month: u32) -> &str {
        &self.months_short[(month.clamp(1, 12) - 1) as usize]
    }

    pub fn weekday_short(&self, day: Weekday) -> &str {
        &self.weekdays_short[day.to_monday_zero_offset() as usize]
    }

    /// The month heading, formatted with `{month}` and `{year}` substituted.
    pub fn format_month_heading(&self, month: u32, year: i32) -> String {
        self.month_heading
            .replace("{month}", self.month(month))
            .replace("{year}", &year.to_string())
    }

    /// The year heading, formatted with `{year}` substituted.
    pub fn format_year_heading(&self, year: i32) -> String {
        self.year_heading.replace("{year}", &year.to_string())
    }

    pub fn kind(&self, kind: PeriodKind) -> &str {
        match kind {
            PeriodKind::Day => &self.day,
            PeriodKind::Week => &self.week,
            PeriodKind::Month => &self.month,
            PeriodKind::Year => &self.year,
            PeriodKind::Range => &self.range,
        }
    }
}

static ENGLISH: LazyLock<Arc<Labels>> = LazyLock::new(|| Arc::new(Labels::default()));

/// What every calendar shares: the words, the week rule, today.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct CalendarConfig {
    pub labels: Arc<Labels>,
    /// The app's icons for the buttons; none by default (arrows drawn, words for the rest).
    pub icons: Arc<CalendarIcons>,
    /// How weeks are numbered and on which day they start, as a pair: the first column,
    /// the weeks a week pick spans, and the numbers the week-number column shows.
    pub week_rule: WeekRule,
    /// A column of week numbers before the days, numbered by [`week_rule`](Self::week_rule).
    pub show_week_numbers: bool,
    /// The side of a day's cell, in points.
    pub cell_size: f32,
    /// Today, for its mark and the Today button; `None` reads the local clock.
    pub today: Option<Date>,
}

impl Default for CalendarConfig {
    fn default() -> Self {
        Self {
            labels: ENGLISH.clone(),
            icons: Arc::default(),
            week_rule: WeekRule::default(),
            show_week_numbers: false,
            cell_size: 28.0,
            today: None,
        }
    }
}

impl CalendarConfig {
    pub fn labels(mut self, labels: impl Into<Arc<Labels>>) -> Self {
        self.labels = labels.into();
        self
    }

    /// The app's icons for the buttons that can be one; [`Labels`] stay their names.
    pub fn icons(mut self, icons: impl Into<Arc<CalendarIcons>>) -> Self {
        self.icons = icons.into();
        self
    }

    /// How weeks are numbered and which day they start on. The default is ISO 8601:
    /// Monday weeks, the week holding Jan 4 numbered 1.
    pub fn week_rule(mut self, rule: WeekRule) -> Self {
        self.week_rule = rule;
        self
    }

    /// The day the weeks start on, from [`week_rule`](Self::week_rule).
    pub fn first_weekday(&self) -> Weekday {
        self.week_rule.first_weekday()
    }

    pub fn show_week_numbers(mut self, show: bool) -> Self {
        self.show_week_numbers = show;
        self
    }

    pub fn cell_size(mut self, size: f32) -> Self {
        self.cell_size = size;
        self
    }

    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    pub(crate) fn today_or_local(&self) -> Date {
        self.today.unwrap_or_else(|| ZonedDateTime::now().date())
    }

    /// Whether the week-number column is drawn, numbered by [`week_rule`](Self::week_rule).
    pub(crate) fn week_numbers_drawn(&self) -> bool {
        self.show_week_numbers
    }
}
