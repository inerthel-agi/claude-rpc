use super::*;

pub(super) fn strip_ansi(value: &str) -> String {
    let mut output = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            // A CSI sequence ends on any byte from 0x40 to 0x7E, "@" included.
            for next in chars.by_ref() {
                if ('\u{40}'..='\u{7e}').contains(&next) {
                    break;
                }
            }
        } else {
            output.push(ch);
        }
    }
    output
}

pub(super) fn map_desktop_mode(value: &str) -> Option<String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "cowork" | "task" => Some("Cowork".into()),
        "epitaxy" => Some("Code".into()),
        "chat" => Some("Chat".into()),
        "code" => Some("Code".into()),
        _ => None,
    }
}

pub(super) fn sanitize_field(value: Option<&str>, max_len: usize) -> Option<String> {
    let cleaned = value?
        .chars()
        // Line breaks and tabs become spaces, so "fix\nbug" stays two words.
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .filter(|ch| !matches!(ch, '<' | '>' | '"' | '\'' | '`'))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        None
    } else {
        Some(take_utf16(&cleaned, max_len))
    }
}

// Discord counts length in UTF-16 units (an emoji is two). Cuts on a char
// boundary, never inside a surrogate pair.
pub(crate) fn take_utf16(value: &str, max_units: usize) -> String {
    let mut units = 0;
    value
        .chars()
        .take_while(|ch| {
            units += ch.len_utf16();
            units <= max_units
        })
        .collect()
}

pub(super) fn sanitize_discord_user(value: &str) -> Option<String> {
    sanitize_field(Some(value), 32)
}

pub(super) fn is_truthy(value: Option<&str>) -> bool {
    matches!(
        value.map(|value| value.trim().to_ascii_lowercase()),
        Some(value) if value == "1" || value == "true"
    )
}

// "2026-11-23T22:00:00.123+01:00" -> Unix ms. A missing zone is UTC; a date
// before 1970 or a malformed value gives None.
pub(super) fn parse_iso_ms(value: &str) -> Option<u64> {
    let value = value.trim();
    let bytes = value.as_bytes();
    if bytes.len() < 19
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b' ')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let number = |range: std::ops::Range<usize>| -> Option<u32> {
        let digits = value.get(range)?;
        if digits.bytes().all(|byte| byte.is_ascii_digit()) {
            digits.parse().ok()
        } else {
            None
        }
    };
    let year = number(0..4)? as i32;
    let (month, day) = (number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    // Fraction of a second, then "Z" or "+HH[:MM]" / "-HH[:MM]".
    let zone = value
        .get(19..)?
        .trim_start_matches(|ch: char| ch == '.' || ch.is_ascii_digit());
    let offset_minutes: i64 = match zone {
        "" | "Z" => 0,
        _ => {
            let sign = match zone.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let clock = &zone[1..];
            let (hours, minutes) = clock.split_once(':').unwrap_or((clock, "00"));
            let (hours, minutes): (i64, i64) = (hours.parse().ok()?, minutes.parse().ok()?);
            if hours > 23 || minutes > 59 {
                return None;
            }
            sign * (hours * 60 + minutes)
        }
    };
    let local_ms = datetime_to_unix_ms(year, month, day, hour, minute, second);
    u64::try_from(local_ms - offset_minutes * 60_000).ok()
}

pub(super) fn datetime_to_unix_ms(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> i64 {
    let days = days_from_civil(year, month as i32, day as i32);
    (days * 86_400 + (hour as i64) * 3_600 + (minute as i64) * 60 + second as i64) * 1000
}

pub(super) fn days_from_civil(year: i32, month: i32, day: i32) -> i64 {
    let year = year - if month <= 2 { 1 } else { 0 };
    let era = (if year >= 0 { year } else { year - 399 }) / 400;
    let yoe = year - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146097 + doe - 719468) as i64
}

pub(super) fn truncate(value: String, max_len: usize) -> String {
    if value.encode_utf16().count() <= max_len {
        value
    } else {
        take_utf16(&value, max_len.saturating_sub(3)) + "..."
    }
}

pub(super) fn min_option(left: Option<u64>, right: Option<u64>) -> Option<u64> {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.min(right)),
        (Some(left), None) => Some(left),
        (None, Some(right)) => Some(right),
        (None, None) => None,
    }
}

pub(super) fn modified_ms(path: &Path) -> Option<u64> {
    let modified = path.metadata().ok()?.modified().ok()?;
    system_time_ms(modified)
}

pub(crate) fn now_ms() -> u64 {
    system_time_ms(SystemTime::now()).unwrap_or(0)
}

pub(super) fn system_time_ms(value: SystemTime) -> Option<u64> {
    Some(value.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64)
}

pub(super) fn sleep_polling(stop: &Arc<AtomicBool>, interval_ms: u64) {
    let mut slept = 0;
    while slept < interval_ms && !stop.load(Ordering::SeqCst) {
        let step = (interval_ms - slept).min(100);
        thread::sleep(Duration::from_millis(step));
        slept += step;
    }
}

pub(super) fn parse_env_u64(key: &str, default: u64, min: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value >= min)
        .unwrap_or(default)
}

pub(super) fn claude_dir() -> PathBuf {
    std::env::var("CLAUDE_DIR_PATH")
        .ok()
        .map(|value| expand_home(&value))
        .unwrap_or_else(|| home_dir().join(".claude"))
}

pub(crate) fn app_dir() -> PathBuf {
    std::env::var("CLAUDE_RPC_DIR")
        .ok()
        .map(|value| expand_home(&value))
        .unwrap_or_else(|| home_dir().join(".claude-rpc"))
}

pub(super) fn roaming_app_data() -> PathBuf {
    if let Some(app_data) = std::env::var_os("APPDATA") {
        return PathBuf::from(app_data);
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support");
    }
    home_dir()
}

pub(super) fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

pub(super) fn expand_home(value: &str) -> PathBuf {
    if value == "~" {
        return home_dir();
    }
    if let Some(rest) = value
        .strip_prefix("~/")
        .or_else(|| value.strip_prefix("~\\"))
    {
        return home_dir().join(rest);
    }
    PathBuf::from(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_and_truncates_text() {
        assert_eq!(truncate("abcdef".into(), 10), "abcdef");
        assert_eq!(truncate("abcdefghijkl".into(), 8), "abcde...");
        assert_eq!(
            sanitize_field(Some("  <b>Hi</b>\n  there  "), 64).as_deref(),
            Some("bHi/b there")
        );
        assert_eq!(sanitize_field(Some("   "), 10), None);
        assert_eq!(
            sanitize_field(Some("fix\nbug\tnow"), 64).as_deref(),
            Some("fix bug now")
        );
        // Discord counts an emoji as two units: the cut lands before the pair.
        assert_eq!(sanitize_field(Some("ab😀cd"), 3).as_deref(), Some("ab"));
        assert_eq!(truncate("a😀b😀c".into(), 6), "a😀...");
        assert_eq!(strip_ansi("\u{1b}[1mOpus\u{1b}[22m 5"), "Opus 5");
        assert_eq!(strip_ansi("a\u{1b}[2@b"), "ab");
    }

    #[test]
    fn parses_iso_timestamps_with_their_zone() {
        assert_eq!(parse_iso_ms("1970-01-01T00:00:01Z"), Some(1000));
        assert_eq!(parse_iso_ms("1970-01-01T01:00:00+01:00"), Some(0));
        assert_eq!(parse_iso_ms("1970-01-01T00:00:00-01:00"), Some(3_600_000));
        assert_eq!(parse_iso_ms("1970-01-01T00:00:01.500Z"), Some(1000));
        assert_eq!(parse_iso_ms("1970-01-01 00:00:01"), Some(1000));
        assert_eq!(parse_iso_ms("1969-12-31T23:59:59Z"), None);
        assert_eq!(parse_iso_ms("2026-13-01T00:00:00Z"), None);
        assert_eq!(parse_iso_ms("2026-11-05T10:00:00+25:00"), None);
        assert_eq!(parse_iso_ms("2026-11-05T10:00:00 Europe"), None);
        assert_eq!(parse_iso_ms("soon"), None);
    }
}
