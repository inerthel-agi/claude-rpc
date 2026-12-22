use super::*;

pub(super) fn detect_provider() -> String {
    let settings_env = read_settings_env();
    let lookup = |key: &str| {
        std::env::var(key)
            .ok()
            .or_else(|| settings_env.get(key).cloned())
    };
    let has_value = |key: &str| is_present(lookup(key).as_deref());

    if is_truthy(lookup("CLAUDE_CODE_USE_BEDROCK").as_deref())
        || has_value("ANTHROPIC_BEDROCK_BASE_URL")
        || has_value("AWS_BEARER_TOKEN_BEDROCK")
    {
        "AWS Bedrock".into()
    } else if is_truthy(lookup("CLAUDE_CODE_USE_VERTEX").as_deref())
        || has_value("ANTHROPIC_VERTEX_PROJECT_ID")
    {
        "Google Vertex".into()
    } else if is_truthy(lookup("CLAUDE_CODE_USE_FOUNDRY").as_deref()) {
        "Microsoft Azure".into()
    } else if has_value("ANTHROPIC_API_KEY") || has_value("CLAUDE_API_KEY") {
        "Anthropic API".into()
    } else if has_value("CLAUDE_CODE_OAUTH_TOKEN") {
        "Subscription".into()
    } else {
        auth_from_configs(&claude_configs(), || detect_plan().is_some())
    }
}

// Login from the parsed config files. Precedence mirrors Claude Code: an
// apiKeyHelper beats the login, and a live subscription OAuth login beats an API
// key left over from an earlier Console login (both can sit on disk at the same
// time). The OAuth token may live outside .credentials.json (OS keychain), so a
// subscription plan on the account profile counts as a live login too.
fn auth_from_configs(configs: &[Value], has_plan: impl FnOnce() -> bool) -> String {
    let any = |check: fn(&Value) -> bool| configs.iter().any(check);
    if any(has_api_key_helper) {
        "Anthropic API".into()
    } else if any(has_subscription_credentials) || has_plan() {
        "Subscription".into()
    } else if any(has_anthropic_api_auth) {
        "Anthropic API".into()
    } else if any(has_claude_account_auth) {
        "Subscription".into()
    } else {
        "Unknown".into()
    }
}

// Subscription plan of the signed-in Claude account, from the OAuth
// credentials Claude Code stores ("subscriptionType": "max",
// "rateLimitTier": "default_claude_max_5x"), falling back to the account
// profile cached in ~/.claude.json ("organizationType": "claude_max").
pub(super) fn detect_plan() -> Option<String> {
    let read = |path: PathBuf| -> Option<Value> {
        let raw = fs::read_to_string(path).ok()?;
        serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()
    };
    let from_credentials = read(claude_dir().join(".credentials.json")).and_then(|value| {
        let oauth = value.get("claudeAiOauth")?;
        plan_label(
            oauth.get("subscriptionType")?.as_str()?,
            oauth.get("rateLimitTier").and_then(Value::as_str),
        )
    });
    from_credentials.or_else(|| {
        let value = read(home_dir().join(".claude.json"))?;
        let account = value.get("oauthAccount")?;
        plan_label(
            account.get("organizationType")?.as_str()?,
            account
                .get("organizationRateLimitTier")
                .and_then(Value::as_str),
        )
    })
}

// Max 20x is shown as Claude Ultra (no 5-hour limit), Max 5x as Claude Max.
pub(super) fn plan_label(kind: &str, tier: Option<&str>) -> Option<String> {
    let kind = kind.trim().to_ascii_lowercase();
    let tier = tier.unwrap_or_default().to_ascii_lowercase();
    let label = match kind.trim_start_matches("claude_") {
        "free" => "Claude Free",
        "pro" => "Claude Pro",
        "ultra" => ULTRA_PLAN,
        "max" if tier.contains("20x") || tier.contains("ultra") => ULTRA_PLAN,
        "max" => "Claude Max",
        "team" => "Claude Team",
        "enterprise" => "Claude Enterprise",
        _ => return None,
    };
    Some(label.into())
}

pub(super) const ULTRA_PLAN: &str = "Claude Ultra";

// Claude Ultra has no 5-hour limit, only the weekly ones.
pub(super) fn plan_has_5h_limit(plan: Option<&str>) -> bool {
    plan != Some(ULTRA_PLAN)
}

pub(super) fn is_present(value: Option<&str>) -> bool {
    value.map(|value| !value.trim().is_empty()).unwrap_or(false)
}

pub(super) fn read_settings_env() -> HashMap<String, String> {
    let mut result = HashMap::new();
    read_settings_env_file(&claude_dir().join("settings.json"), &mut result);
    read_settings_env_file(&claude_dir().join("settings.local.json"), &mut result);
    result
}

pub(super) fn read_settings_env_file(path: &Path, result: &mut HashMap<String, String>) {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(_) => return,
    };
    let value: Value =
        serde_json::from_str(raw.trim_start_matches('\u{feff}')).unwrap_or(Value::Null);
    let Some(env) = value.get("env").and_then(Value::as_object) else {
        return;
    };
    result.extend(
        env.iter().filter_map(|(key, value)| {
            value.as_str().map(|value| (key.clone(), value.to_string()))
        }),
    );
}

// The parsed auth-related config files. Auth is read from the JSON structure: a
// substring match would also see `"apiKeyHelper": null` as a helper.
pub(super) fn claude_configs() -> Vec<Value> {
    let paths = [
        claude_dir().join("config.json"),
        claude_dir().join(".credentials.json"),
        claude_dir().join("settings.json"),
        claude_dir().join("settings.local.json"),
        home_dir().join(".claude.json"),
    ];

    paths
        .into_iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .filter_map(|raw| serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok())
        .collect()
}

// A non-empty apiKeyHelper command. A null or empty value is not a helper.
pub(super) fn has_api_key_helper(config: &Value) -> bool {
    is_present(config.get("apiKeyHelper").and_then(Value::as_str))
}

// An API key anywhere in the file. OAuth tokens also start with "sk-ant-"
// ("sk-ant-oat01-…"), so only the API-key prefix counts.
pub(super) fn has_anthropic_api_auth(config: &Value) -> bool {
    has_api_key_helper(config) || contains_text(config, "sk-ant-api")
}

fn contains_text(value: &Value, needle: &str) -> bool {
    match value {
        Value::String(text) => text.contains(needle),
        Value::Array(items) => items.iter().any(|item| contains_text(item, needle)),
        Value::Object(map) => map.values().any(|item| contains_text(item, needle)),
        _ => false,
    }
}

pub(super) fn has_subscription_credentials(config: &Value) -> bool {
    config.get("claudeAiOauth").is_some_and(Value::is_object)
}

pub(super) fn has_claude_account_auth(config: &Value) -> bool {
    has_subscription_credentials(config)
        || config.get("oauthAccount").is_some_and(Value::is_object)
        || config.pointer("/env/CLAUDE_CODE_OAUTH_TOKEN").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_provider_auth_markers() {
        assert!(has_anthropic_api_auth(
            &json!({"apiKeyHelper": "/usr/local/bin/anthropic-key"})
        ));
        assert!(has_anthropic_api_auth(
            &json!({"key": "sk-ant-api03-redacted"})
        ));
        // A subscription OAuth token is not an API key.
        assert!(!has_anthropic_api_auth(
            &json!({"claudeAiOauth": {"accessToken": "sk-ant-oat01-redacted"}})
        ));
        assert!(has_subscription_credentials(
            &json!({"claudeAiOauth": {"accessToken": "sk-ant-oat01-redacted"}})
        ));
        assert!(has_claude_account_auth(
            &json!({"oauthAccount": {"email": "user@example.com"}})
        ));
        assert!(has_claude_account_auth(&json!({"claudeAiOauth": {}})));
        assert!(!is_present(Some("  ")));
    }

    #[test]
    fn null_or_empty_values_are_not_auth() {
        // The substring search used to take these for a helper or a login.
        let null_helper = json!({"apiKeyHelper": null});
        assert!(!has_api_key_helper(&null_helper));
        assert!(!has_anthropic_api_auth(&null_helper));
        assert!(!has_api_key_helper(&json!({"apiKeyHelper": ""})));
        assert!(!has_claude_account_auth(&json!({"oauthAccount": null})));
        assert!(!has_subscription_credentials(
            &json!({"claudeAiOauth": null})
        ));
    }

    #[test]
    fn login_precedence_follows_claude_code() {
        let helper = json!({"apiKeyHelper": "/bin/key"});
        let subscription = json!({"claudeAiOauth": {"accessToken": "sk-ant-oat01-x"}});
        let console_key = json!({"env": {"ANTHROPIC_API_KEY": "sk-ant-api03-x"}});
        let null_helper_login = json!({"apiKeyHelper": null, "claudeAiOauth": {}});
        let no_plan = || false;
        assert_eq!(
            auth_from_configs(&[subscription.clone(), helper], no_plan),
            "Anthropic API"
        );
        // A live login beats the leftover Console key.
        assert_eq!(
            auth_from_configs(&[console_key.clone(), subscription], no_plan),
            "Subscription"
        );
        assert_eq!(
            auth_from_configs(&[null_helper_login], no_plan),
            "Subscription"
        );
        assert_eq!(auth_from_configs(&[console_key], no_plan), "Anthropic API");
        assert_eq!(
            auth_from_configs(&[json!({"oauthAccount": {}})], no_plan),
            "Subscription"
        );
        // A plan on the account profile is a live login too.
        assert_eq!(auth_from_configs(&[], || true), "Subscription");
        assert_eq!(auth_from_configs(&[], no_plan), "Unknown");
    }

    #[test]
    fn labels_subscription_plans() {
        for (kind, tier, expected) in [
            ("max", Some("default_claude_max_5x"), Some("Claude Max")),
            ("max", Some("default_claude_max_20x"), Some("Claude Ultra")),
            (
                "claude_max",
                Some("default_claude_ultra"),
                Some("Claude Ultra"),
            ),
            ("ultra", None, Some("Claude Ultra")),
            ("claude_max", None, Some("Claude Max")),
            ("pro", None, Some("Claude Pro")),
            ("free", None, Some("Claude Free")),
            ("team", Some("default_claude_team"), Some("Claude Team")),
            ("claude_enterprise", None, Some("Claude Enterprise")),
            ("unknown", None, None),
        ] {
            assert_eq!(plan_label(kind, tier).as_deref(), expected);
        }
        assert!(!plan_has_5h_limit(Some("Claude Ultra")));
        assert!(plan_has_5h_limit(Some("Claude Max")));
        assert!(plan_has_5h_limit(None));
    }
}
