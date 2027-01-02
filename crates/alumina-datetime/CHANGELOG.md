# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.1](https://github.com/sapphire-turtle/alumina/compare/alumina-datetime-v0.4.0...alumina-datetime-v0.4.1) - 2027-01-02

### Other

- *(datetime)* pin the US week-year invariant that makes the map_or fallbacks unreachable
- *(datetime)* pin the US week-year invariant that makes the map_or fallbacks unreachable

## [0.4.0](https://github.com/sapphire-turtle/alumina/compare/alumina-datetime-v0.3.2...alumina-datetime-v0.4.0) - 2026-12-21

### Added

- *(datetime)* a week rule pairs the week's start day with its numbering ([#36](https://github.com/sapphire-turtle/alumina/pull/36))

### Fixed

- *(alumina-datetime)* correct week-rule parsing and year boundaries
- *(datetime)* correct US week_number for year-boundary weeks

### Other

- Merge pull request #63 from sapphire-turtle/maintain/alumina-datetime-week-rule-merge
- *(alumina-datetime)* cargo fmt the widget test imports
- Merge branch 'main' into maintain/alumina-datetime-week-rule

## [0.3.2](https://github.com/sapphire-turtle/alumina/compare/alumina-datetime-v0.3.1...alumina-datetime-v0.3.2) - 2026-12-17

### Added

- *(datetime)* Japanese headings and 12-hour AM/PM placement ([#37](https://github.com/sapphire-turtle/alumina/pull/37))

### Fixed

- *(datetime)* review fixes — padding, labels-aware parsing, demo

### Other

- *(datetime)* rustfmt the PR's imports and padding branch

## [0.3.1](https://github.com/sapphire-turtle/alumina/compare/alumina-datetime-v0.3.0...alumina-datetime-v0.3.1) - 2026-12-10

### Other

- *(deps)* Bump the cargo group with 7 updates

## [0.3.0](https://github.com/sapphire-turtle/alumina/compare/alumina-datetime-v0.2.0...alumina-datetime-v0.3.0) - 2026-11-19

### Other

- *(alumina-datetime)* [**breaking**] dates and times are jiff's, not chrono's ([#44](https://github.com/sapphire-turtle/alumina/pull/44))

## [0.2.0](https://github.com/sapphire-turtle/alumina/compare/alumina-datetime-v0.1.0...alumina-datetime-v0.2.0) - 2026-11-05

### Added

- *(alumina-datetime)* the app's icons for the calendar's buttons ([#13](https://github.com/sapphire-turtle/alumina/pull/13))

### Fixed

- *(alumina-datetime)* a chevron icon keeps its aspect ratio ([#13](https://github.com/sapphire-turtle/alumina/pull/13))
- *(alumina-datetime)* non_exhaustive config, icon sizes, and tests that see the icons ([#13](https://github.com/sapphire-turtle/alumina/pull/13))

### Changed

- **breaking** *(alumina-datetime)* `Labels`, `CalendarConfig` and the new `CalendarIcons` are `#[non_exhaustive]` (build them from `default()` and set fields)

### Added

- *(alumina-datetime)* CalendarIcons: the app's icons for the calendar's buttons ([#13](https://github.com/sapphire-turtle/alumina/issues/13))

## [0.1.0](https://github.com/sapphire-turtle/alumina/releases/tag/alumina-datetime-v0.1.0) - 2026-11-03

### Added

- *(alumina-datetime)* DateTimePicker puts the drums under the calendar when narrow
- *(alumina-datetime)* a calendar, time drums and picker buttons ([#7](https://github.com/sapphire-turtle/alumina/pull/7))

### Other

- *(alumina-datetime)* a README and the crates.io metadata
- the workspace: alumina-datetime, alumina-markdown and alumina-demo
