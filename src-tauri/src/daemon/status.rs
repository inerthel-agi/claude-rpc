use super::*;

pub(super) fn build_status(
    result: &DetectionResult,
    discord_user: Option<&str>,
    config: &ClaudeConfig,
) -> Value {
    let claude_line = match result.client {
        ClientType::Desktop => desktop_mode_label(result)
            .map(|mode| format!("Claude: Desktop ({mode})"))
            .unwrap_or_else(|| "Claude: Desktop".into()),
        ClientType::Code => {
            if result.code_instances > 1 {
                format!("Claude: CLI (Code) [{}]", result.code_instances)
            } else {
                "Claude: CLI (Code)".into()
            }
        }
        ClientType::Idle => "Claude: Off".into(),
    };
    let discord_line = match discord_user {
        Some(user) => format!("Discord: Connected ({user})"),
        None => "Discord: RPC disabled".into(),
    };

    // Mirror Discord's per-activity-type card layout:
    // - Playing (type 0): header is just the verb; the `name` ("Clawd")
    //   takes the bold line, then details, then state.
    // - Watching/Listening/Competing: header is "{verb} {name}", then details
    //   (bold), then state, then large_text ("Powered by Anthropic").
    let hidden = hidden_reason(result, config);
    let (preview_header, preview_primary, preview_secondary, preview_tertiary) =
        if result.client == ClientType::Idle || hidden.is_some() {
            (None, None, None, None)
        } else {
            let mode = normalize_mode(&config.rpc_mode);
            let verb = activity_verb(&mode);
            let details = final_details(result, &mode, config);
            let state = final_state(result, config);
            if mode == "playing" {
                (
                    Some("Playing".to_string()),
                    Some("Clawd".to_string()),
                    Some(details),
                    Some(state),
                )
            } else {
                (
                    Some(format!("{verb} Clawd")),
                    Some(details),
                    Some(state),
                    Some("Powered by Anthropic".to_string()),
                )
            }
        };

    json!({
        "claudeLine": claude_line,
        "modelLine": result.model.clone().unwrap_or_else(|| "Auto-detect".into()),
        "limitsLine": result.limits_line.clone(),
        "limits": result
            .limits
            .iter()
            .map(|entry| json!({
                "label": entry.label,
                "usedPercent": entry.used_percent,
                "reset": entry.reset,
            }))
            .collect::<Vec<_>>(),
        "providerLine": match result.plan.as_deref() {
            Some(plan) => format!("Provider: {} ({plan})", result.provider),
            None => format!("Provider: {}", result.provider),
        },
        "discordLine": discord_line,
        "hiddenReason": hidden,
        "sessions": result.code_instances,
        "cliAlongside": result.cli_alongside,
        "history5h": result.history_5h,
        "previewHeader": preview_header,
        "previewPrimary": preview_primary,
        "previewSecondary": preview_secondary,
        "previewTertiary": preview_tertiary,
        // Session start (Discord's "elapsed" timer), for the settings preview
        // and the tray footer.
        "credits": result.credits,
        // Private: tray menu only. Discord shows them only when enabled.
        "sessionTitle": result.session_title,
        "gitBranch": result.git_branch,
        "startedAtMs": if result.client == ClientType::Idle {
            None
        } else {
            result.started_at_ms
        },
    })
}

// True when the file now holds `value`.
pub(super) fn write_status(path: &Path, value: &Value) -> bool {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("txt.tmp");
    fs::write(&tmp, value.to_string()).is_ok() && fs::rename(tmp, path).is_ok()
}

// Credentials hold OAuth tokens: the temp file is created exclusively in the same
// folder (mode 0600 on Unix, then the original mode) and removed on any failure.
pub(super) fn write_credentials(path: &Path, value: &Value) -> bool {
    let tmp = path.with_extension("json.tmp");
    let _ = fs::remove_file(&tmp);
    // Versions up to 4.1.1 could leave tokens in this one.
    let _ = fs::remove_file(path.with_extension("txt.tmp"));
    let written =
        write_temp_credentials(&tmp, path, value).is_ok() && fs::rename(&tmp, path).is_ok();
    if !written {
        let _ = fs::remove_file(&tmp);
    }
    written
}

fn write_temp_credentials(tmp: &Path, original: &Path, value: &Value) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(tmp)?;
    file.write_all(value.to_string().as_bytes())?;
    file.sync_all()?;
    #[cfg(unix)]
    if let Ok(meta) = fs::metadata(original) {
        let _ = file.set_permissions(meta.permissions());
    }
    #[cfg(not(unix))]
    let _ = original;
    Ok(())
}

pub(super) fn clear_status(path: &Path) {
    let _ = fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_credentials_without_leaving_a_temp_file() {
        let dir = std::env::temp_dir().join(format!("claude-rpc-status-{}", now_ms()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(".credentials.json");
        let value = json!({
            "claudeAiOauth": {"accessToken": "fake-access", "refreshToken": "fake-refresh"},
            "mcpOAuth": {"server": {}}
        });
        // Left behind by an earlier version.
        fs::write(dir.join(".credentials.txt.tmp"), "{}").unwrap();
        assert!(write_credentials(&path, &value));
        let read: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(read, value);
        assert!(!dir.join(".credentials.json.tmp").exists());
        assert!(!dir.join(".credentials.txt.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_credentials_write_removes_its_temp_file() {
        let dir = std::env::temp_dir().join(format!("claude-rpc-status-fail-{}", now_ms()));
        // A folder where the file should be: the rename cannot replace it.
        fs::create_dir_all(dir.join(".credentials.json")).unwrap();
        let value = json!({"claudeAiOauth": {"accessToken": "fake-access"}});
        assert!(!write_credentials(&dir.join(".credentials.json"), &value));
        assert!(!dir.join(".credentials.json.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn builds_status_lines() {
        let config = ClaudeConfig::default();
        let result = DetectionResult {
            client: ClientType::Desktop,
            mode: Some("Code".into()),
            provider: "Subscription".into(),
            plan: Some("Claude Max".into()),
            ..DetectionResult::default()
        };
        let status = build_status(&result, Some("inerthel"), &config);
        assert_eq!(status["claudeLine"], "Claude: Desktop (Code)");
        assert_eq!(
            status["providerLine"],
            "Provider: Subscription (Claude Max)"
        );
        assert_eq!(status["discordLine"], "Discord: Connected (inerthel)");

        let result = DetectionResult {
            client: ClientType::Code,
            code_instances: 2,
            ..DetectionResult::default()
        };
        let status = build_status(&result, None, &config);
        assert_eq!(status["claudeLine"], "Claude: CLI (Code) [2]");
        assert_eq!(status["discordLine"], "Discord: RPC disabled");
        assert_eq!(status["providerLine"], "Provider: Unknown");
    }
}
