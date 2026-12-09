use crate::journal::{EntryFilters, normalize_tag};
use crate::time::{days_in_month, today};
use anyhow::Result;
use chrono::{Datelike, Duration, NaiveDate};
use chrono_tz::Tz;

/// Parse relative date strings into NaiveDate
///
/// A relative date string can be:
/// - "today", "yesterday", "tomorrow"
/// - "last week", "last month", "last year"
/// - "next week", "next month", "next year"
/// - "X days ago", "X days from now"
/// - "X weeks ago", "X weeks from now"
/// - "this week" -> It is interpreted as the nearest Monday (start of the week)
///
/// "Today" is the current date in `tz` (system local if `None`).
pub fn parse_relative_date(input: &str, tz: Option<Tz>) -> Result<NaiveDate, String> {
    let input = input.trim().to_lowercase();
    let today = today(tz);

    match input.as_str() {
        // Absolute dates
        "today" => Ok(today),
        "yesterday" => Ok(today - Duration::days(1)),
        "tomorrow" => Ok(today + Duration::days(1)),

        // This week
        "this week" => {
            let weekday = today.weekday().num_days_from_monday() as i64;
            Ok(today - Duration::days(weekday))
        }

        // Last relative dates
        "last week" => Ok(today - Duration::weeks(1)),
        "last month" => {
            let mut year = today.year();
            let mut month = today.month() as i32 - 1;

            if month == 0 {
                month = 12;
                year -= 1;
            }

            let day = today
                .day()
                .min(days_in_month(year, month as u32).ok_or("Invalid date")?);
            NaiveDate::from_ymd_opt(year, month as u32, day).ok_or("Invalid date".to_string())
        }
        "last year" => {
            let year = today.year() - 1;
            let day = if today.month() == 2 && today.day() == 29 {
                28 // Handle leap year edge case
            } else {
                today.day()
            };
            NaiveDate::from_ymd_opt(year, today.month(), day).ok_or("Invalid date".to_string())
        }

        // Next relative dates
        "next week" => Ok(today + Duration::weeks(1)),
        "next month" => {
            let mut year = today.year();
            let mut month = today.month() as i32 + 1;

            if month == 13 {
                month = 1;
                year += 1;
            }

            let day = today
                .day()
                .min(days_in_month(year, month as u32).ok_or("Invalid date")?);
            NaiveDate::from_ymd_opt(year, month as u32, day).ok_or("Invalid date".to_string())
        }
        "next year" => {
            let year = today.year() + 1;
            let day = if today.month() == 2 && today.day() == 29 {
                28 // Handle leap year edge case
            } else {
                today.day()
            };
            NaiveDate::from_ymd_opt(year, today.month(), day).ok_or("Invalid date".to_string())
        }

        // Days/weeks ago/from now
        s if s.ends_with("days ago") || s.ends_with("day ago") => offset_date(today, s, 1, -1),
        s if s.ends_with("days from now") || s.ends_with("day from now") => {
            offset_date(today, s, 1, 1)
        }
        s if s.ends_with("weeks ago") || s.ends_with("week ago") => offset_date(today, s, 7, -1),
        s if s.ends_with("weeks from now") || s.ends_with("week from now") => {
            offset_date(today, s, 7, 1)
        }

        // Maybe it is not a relative date, try parsing as YYYY-MM-DD.
        _ => chrono::NaiveDate::parse_from_str(&input, "%Y-%m-%d")
            .map_err(|_| format!("Could not parse: {}", input)),
    }
}

/// `today` moved by the leading number of `input` times `days_per_unit`, in
/// direction `sign`. Errors (instead of panicking) when the result is out of range.
fn offset_date(
    today: NaiveDate,
    input: &str,
    days_per_unit: i64,
    sign: i64,
) -> Result<NaiveDate, String> {
    let count: i64 = input
        .split_whitespace()
        .next()
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| format!("Could not parse: {input}"))?;
    count
        .checked_mul(days_per_unit * sign)
        .and_then(Duration::try_days)
        .and_then(|offset| today.checked_add_signed(offset))
        .ok_or_else(|| format!("Date out of range: {input}"))
}

pub fn parse_entry_filters(
    date: Option<&str>,
    since: Option<&str>,
    until: Option<&str>,
    journal: Option<&str>,
    tags: &[String],
    tz: Option<Tz>,
) -> Result<EntryFilters> {
    Ok(EntryFilters {
        date: parse_optional_date(date, "date", tz)?,
        since: parse_optional_date(since, "since date", tz)?,
        until: parse_optional_date(until, "until date", tz)?,
        journal: journal.map(str::to_string),
        tags: parse_tags(tags)?,
    })
}

/// Validate and normalize tag names given on the command line.
pub fn parse_tags(tags: &[String]) -> Result<Vec<String>> {
    tags.iter()
        .map(|raw| {
            normalize_tag(raw).ok_or_else(|| {
                anyhow::anyhow!(
                    "Invalid tag '{raw}': tags start with a letter and contain only letters, digits, '-' and '_'"
                )
            })
        })
        .collect()
}

fn parse_optional_date(
    value: Option<&str>,
    label: &str,
    tz: Option<Tz>,
) -> Result<Option<NaiveDate>> {
    value
        .map(|v| parse_relative_date(v, tz))
        .transpose()
        .map_err(|e| anyhow::anyhow!("Invalid {label}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_move_today_by_days_and_weeks() {
        let today = today(None);
        let parse = |s| parse_relative_date(s, None).unwrap();
        assert_eq!(parse("3 days ago"), today - Duration::days(3));
        assert_eq!(parse("1 day from now"), today + Duration::days(1));
        assert_eq!(parse("2 weeks ago"), today - Duration::weeks(2));
        assert_eq!(parse("1 week from now"), today + Duration::weeks(1));
    }

    #[test]
    fn huge_offsets_are_errors_not_panics() {
        for input in [
            "999999999999 days ago",
            "99999999 weeks from now",
            "9223372036854775807 weeks ago",
            "-9223372036854775808 days ago",
        ] {
            let err = parse_relative_date(input, None).unwrap_err();
            assert!(err.contains("out of range"), "{input}: {err}");
        }
    }

    #[test]
    fn non_numeric_offsets_are_rejected() {
        assert!(parse_relative_date("some days ago", None).is_err());
    }
}
