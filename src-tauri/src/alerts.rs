// Tray icon tooltip and usage notifications, derived from the daemon's
// status.txt by the status watcher in main.rs.

use serde_json::Value;
use std::collections::HashMap;

use crate::config::ClaudeConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Alert {
    Above80,
    Above95,
    Reset,
}

// The threshold (0, 80 or 95) a reading has reached.
fn threshold(percent: u8) -> u8 {
    match percent {
        95.. => 95,
        80.. => 80,
        _ => 0,
    }
}

// Per limit: the threshold already announced for its current window, and the
// last reading. Each limit keeps its own track, so a limit that is missing for
// a moment (or another one followed) does not reset the others.
#[derive(Debug, Default)]
struct Track {
    announced: u8,
    last_percent: Option<u8>,
}

#[derive(Debug, Default)]
pub(crate) struct AlertState {
    tracks: HashMap<String, Track>,
}

impl AlertState {
    pub(crate) fn update(&mut self, label: &str, percent: u8, config: &ClaudeConfig) -> Vec<Alert> {
        let track = self.tracks.entry(label.to_string()).or_default();
        let Some(last) = track.last_percent.replace(percent) else {
            // First reading after the app starts (login, restart after an update),
            // or a limit first followed: the thresholds already passed are noted
            // without a notice.
            track.announced = threshold(percent);
            return Vec::new();
        };
        // A drop of 15 points or more after real use means the window reset. The
        // reset is the only notice of this reading: thresholds the new reading
        // is already above are noted, not announced.
        if last >= 20 && percent.saturating_add(15) <= last {
            track.announced = threshold(percent);
            return if config.alert_reset {
                vec![Alert::Reset]
            } else {
                Vec::new()
            };
        }
        // One notice per reading: the highest enabled threshold newly reached.
        // A threshold whose alert is off is noted, so a jump past it does not
        // announce it later.
        let alert = [
            (95, config.alert_95, Alert::Above95),
            (80, config.alert_80, Alert::Above80),
        ]
        .into_iter()
        .find(|(level, enabled, _)| *enabled && track.announced < *level && percent >= *level)
        .map(|(_, _, alert)| alert);
        track.announced = track.announced.max(threshold(percent));
        alert.into_iter().collect()
    }
}

pub(crate) fn alert_text(alert: Alert, label: &str, percent: u8, french: bool) -> (String, String) {
    if label == "All" {
        return match (alert, french) {
            (Alert::Reset, false) => (
                "Weekly limit reset".into(),
                "Your weekly Claude limit is back to 0%.".into(),
            ),
            (Alert::Reset, true) => (
                "Limite hebdomadaire remise à zéro".into(),
                "Ta limite hebdomadaire Claude est revenue à 0 %.".into(),
            ),
            (_, false) => (
                format!("Weekly limit at {percent}%"),
                "Claude usage is getting close to the weekly limit.".into(),
            ),
            (_, true) => (
                format!("Limite hebdomadaire à {percent} %"),
                "Ton usage de Claude approche de la limite hebdomadaire.".into(),
            ),
        };
    }
    match (alert, french) {
        (Alert::Reset, false) => (
            "5-hour session reset".into(),
            "Your Claude session limit is back to 0%.".into(),
        ),
        (Alert::Reset, true) => (
            "Session de 5 heures remise à zéro".into(),
            "Ta limite de session Claude est revenue à 0 %.".into(),
        ),
        (_, false) => (
            format!("5-hour session at {percent}%"),
            "Claude usage is getting close to the 5-hour limit.".into(),
        ),
        (_, true) => (
            format!("Session de 5 heures à {percent} %"),
            "Ton usage de Claude approche de la limite de 5 heures.".into(),
        ),
    }
}

// The limit the alerts follow: the 5-hour session, else the weekly limit
// (Claude Ultra has no 5-hour limit). Returns its label and percentage.
pub(crate) fn alert_limit(status: &Value) -> Option<(&'static str, u8)> {
    let limits = status.get("limits")?.as_array()?;
    ["5h", "All"].into_iter().find_map(|label| {
        let percent = limits
            .iter()
            .find(|entry| entry.get("label").and_then(Value::as_str) == Some(label))?
            .get("usedPercent")?
            .as_u64()?;
        Some((label, percent.min(100) as u8))
    })
}

// Windows caps tray tooltips at 127 characters.
pub(crate) fn tray_tooltip(status: &Value, french: bool) -> String {
    let text = |key: &str| status.get(key).and_then(Value::as_str).unwrap_or("");
    let mut lines = vec!["Claude RPC".to_string()];
    if text("claudeLine") == "Claude: Off" || text("claudeLine").is_empty() {
        lines.push(
            if french {
                "Claude n'est pas lancé"
            } else {
                "Claude is not running"
            }
            .into(),
        );
    } else {
        let model = text("modelLine").replace(" | ", " · ");
        if !model.is_empty() && model != "Auto-detect" {
            lines.push(model.trim_start_matches("Claude ").to_string());
        }
    }
    let limits = status
        .get("limits")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| {
                    let label = match entry.get("label")?.as_str()? {
                        "All" if french => "Semaine",
                        "All" => "Weekly",
                        other => other,
                    };
                    Some(format!("{label} {}%", entry.get("usedPercent")?.as_u64()?))
                })
                .collect::<Vec<_>>()
                .join(" · ")
        })
        .unwrap_or_default();
    if !limits.is_empty() {
        lines.push(limits);
    }
    lines.join("\n").chars().take(127).collect()
}

// "auto" follows the Windows display language.
pub(crate) fn is_french(language: &str) -> bool {
    match language {
        "fr" => true,
        "en" => false,
        _ => windows_locale().is_some_and(|locale| locale.to_ascii_lowercase().starts_with("fr")),
    }
}

#[cfg(windows)]
fn windows_locale() -> Option<String> {
    use windows::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buffer = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(&mut buffer) };
    (len > 1).then(|| String::from_utf16_lossy(&buffer[..len as usize - 1]))
}

#[cfg(not(windows))]
fn windows_locale() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn announces_each_threshold_once_per_window() {
        let config = ClaudeConfig::default();
        let mut state = AlertState::default();
        assert!(state.update("5h", 40, &config).is_empty());
        assert_eq!(state.update("5h", 81, &config), [Alert::Above80]);
        assert!(state.update("5h", 85, &config).is_empty());
        assert_eq!(state.update("5h", 96, &config), [Alert::Above95]);
        assert!(state.update("5h", 99, &config).is_empty());
        // The window resets: one reset notice, then thresholds re-arm.
        assert_eq!(state.update("5h", 2, &config), [Alert::Reset]);
        assert_eq!(state.update("5h", 83, &config), [Alert::Above80]);

        let quiet = ClaudeConfig {
            alert_80: false,
            ..ClaudeConfig::default()
        };
        let mut state = AlertState::default();
        assert!(state.update("5h", 40, &quiet).is_empty());
        assert!(state.update("5h", 82, &quiet).is_empty());

        // Following another limit starts over: no reset notice for the drop.
        let mut state = AlertState::default();
        assert!(state.update("5h", 60, &config).is_empty());
        assert!(state.update("All", 10, &config).is_empty());
        assert_eq!(state.update("All", 81, &config), [Alert::Above80]);
    }

    #[test]
    fn does_not_repeat_alerts_after_a_restart() {
        let config = ClaudeConfig::default();
        let mut state = AlertState::default();
        // The app starts while the session is already at 85%.
        assert!(state.update("5h", 85, &config).is_empty());
        assert!(state.update("5h", 86, &config).is_empty());
        assert_eq!(state.update("5h", 96, &config), [Alert::Above95]);
    }

    /// Notices per reading: (label, percent) readings, with the alert switches.
    #[test]
    fn notices_follow_the_state_table() {
        fn run(
            readings: &[(&str, u8)],
            alert_80: bool,
            alert_95: bool,
            alert_reset: bool,
        ) -> Vec<Vec<Alert>> {
            let config = ClaudeConfig {
                alert_80,
                alert_95,
                alert_reset,
                ..ClaudeConfig::default()
            };
            let mut state = AlertState::default();
            readings
                .iter()
                .map(|(label, percent)| state.update(label, *percent, &config))
                .collect()
        }
        // 50 -> 96 with only the 80 % alert on: that notice is not lost.
        assert_eq!(
            run(&[("5h", 50), ("5h", 96)], true, false, true)[1],
            [Alert::Above80]
        );
        // Both on: one notice, the highest one.
        assert_eq!(
            run(&[("5h", 50), ("5h", 96)], true, true, true)[1],
            [Alert::Above95]
        );
        assert_eq!(
            run(&[("5h", 50), ("5h", 96)], false, true, true)[1],
            [Alert::Above95]
        );
        assert!(run(&[("5h", 50), ("5h", 96)], false, false, true)[1].is_empty());
        // 85 was already above 80 when followed: 96 adds nothing with 95 off.
        assert!(run(&[("5h", 85), ("5h", 96)], true, false, true)[1].is_empty());
        // 100 -> 85 is a reset: its notice only, 85 counts as already above 80.
        let reset = run(&[("5h", 100), ("5h", 85), ("5h", 96)], true, true, true);
        assert_eq!(reset[1], [Alert::Reset]);
        assert_eq!(reset[2], [Alert::Above95]);
        assert!(run(&[("5h", 100), ("5h", 85)], true, true, false)[1].is_empty());
        // A limit missing for one reading (the "All" weekly one) leaves the 5-hour track alone.
        let missing = run(
            &[("5h", 85), ("All", 10), ("5h", 86), ("5h", 96)],
            true,
            true,
            true,
        );
        assert!(missing[2].is_empty());
        assert_eq!(missing[3], [Alert::Above95]);
    }

    #[test]
    fn builds_tray_tooltip() {
        let status = json!({
            "claudeLine": "Claude: Desktop (Code)",
            "modelLine": "Claude Opus 5.5 | High",
            "limits": [
                {"label": "5h", "usedPercent": 66},
                {"label": "All", "usedPercent": 24}
            ]
        });
        assert_eq!(
            tray_tooltip(&status, false),
            "Claude RPC\nOpus 5.5 · High\n5h 66% · Weekly 24%"
        );
        assert_eq!(alert_limit(&status), Some(("5h", 66)));
        // Claude Ultra: no 5-hour limit, the alerts follow the weekly one.
        let ultra = json!({"limits": [{"label": "All", "usedPercent": 24}]});
        assert_eq!(alert_limit(&ultra), Some(("All", 24)));
        assert_eq!(
            alert_text(Alert::Above80, "All", 81, false).0,
            "Weekly limit at 81%"
        );
        let off = json!({"claudeLine": "Claude: Off", "limits": []});
        assert_eq!(
            tray_tooltip(&off, true),
            "Claude RPC\nClaude n'est pas lancé"
        );
    }
}
