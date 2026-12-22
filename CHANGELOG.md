# Changelog

## v4.1.2 (2026-12-22)

### Fixed
- **Tray menu**: opened from the hidden-icons flyout, it now sits 12 px above the flyout instead of covering it. Both stay visible and close together. The menu scrolls when the screen is too short for it, opens at the right size when Windows scaling is above 100 %, and no longer slows the mouse while it launches Claude.
- **Claude Code sign-in**: when the credentials file could not be written after a token renewal, the new token was lost and Claude Code had to sign in again. The write is now retried and the token kept until it succeeds. A token refused right after a renewal is no longer renewed again every 10 minutes, and a new `/login` is picked up within 5 seconds in every case.
- **Private projects**: the activity could still be published when the folder of the running session was unknown, or was read from an old session. A relative path (`clients/acme`), a drive (`D:\`) and the subfolders of a named folder are now matched.
- **Custom text**: a session title that contained a variable such as `{project}` showed its value.
- **Usage**: a Claude Desktop reading no longer replaces a newer value or the exact reset time, and the 24-hour chart no longer adds points when nothing was read.
- **Alerts**: a reset no longer also sends the 80 % alert, a jump from below 80 % to 95 % is announced when only the 80 % alert is on, and a limit missing for a moment no longer resets the alerts.
- **Model and effort**: ids such as `claude-opus-5.6` and `claude-opus-5-1m` show the right version, a conversation title is no longer read as the model or the effort, and an older `/model` command no longer hides the model in use.
- **Sessions**: Claude Code started by an editor or a script is no longer counted as a terminal session when its options are quoted. The Microsoft Store version of Claude Desktop is recognised.
- **Discord**: a broken or closed connection is reopened instead of being taken for a refused activity, and the other Discord connections are tried when the first one does not answer.
- **Start with Windows** showed as off when the Windows user name has an accented letter.
- **Launch Claude Code** works when its folder name contains `&`, `^` or `%`.
- The settings window comes back when it was minimized. The tray icon is added again when Windows Explorer was not ready at sign-in; the app used to quit.
- Settings: long rows wrap instead of being cut in French, disabled controls no longer react to the keyboard, and the 24-hour chart option is greyed out when the 5-hour session is hidden.
- **Installer**: `/D=` is no longer ignored when an earlier install exists, and notifications show the Claude RPC picture.

### Changed
- With a private project set, the activity is also hidden once the session in use has not been written for 10 minutes, because its folder can no longer be confirmed.

## v4.1.1 (2026-11-23)

### Fixed
- **Installer**: when the folder of an earlier install no longer existed (for example after the Windows user folder was renamed), the installer reported success without copying anything, while it recorded the new version and moved the Start menu shortcut to that missing folder. It now installs to `%LOCALAPPDATA%\Claude RPC` in that case, and stops with an error when the program cannot be written.

## v4.1.0 (2026-11-23)

### Changed
- The settings window and the tray menu are drawn by [Slint](https://slint.dev)'s software renderer instead of a web view. Tauri and the Microsoft Edge WebView2 runtime are no longer used, and no `msedgewebview2.exe` process runs beside the app.
- The settings window is created when you open it and freed when you close it. It uses the Windows title bar in the theme's colours, with an empty caption: the name and the logo stay in the sidebar, the taskbar and Alt+Tab.
- The tray menu is a panel created when you open it and freed when you close it. It docks 12 px from the taskbar on any edge, also when the icon is in the hidden-icons flyout, and closes with `Escape` or a click anywhere else.
- The six UI styles (Classic, Discord Bento, Claude Code TUI, Split Studio, Fluent Mica, Orbit) and the four themes (Dark, OLED, System, Light) are kept. The OLED palette keeps secondary text at #b0b0b0 or brighter, so it stays sharp without font hinting.
- The interface uses the Geist font, embedded in the app (SIL Open Font License 1.1), instead of Inter. Claude Code TUI uses Cascadia Mono, and Fluent Mica and Orbit use Segoe UI Variable when Windows has it.
- Updates: the app checks GitHub releases at startup and from **Check for updates**. A newer version shows in the tray menu and the settings, and **Download** opens its release page. Nothing is installed from the app any more. Installs of v3.7.0 to v4.0.5 still update themselves to this version.
- The theme, the UI style, the hidden tray menu sections and the last settings page are stored in `%USERPROFILE%\.claude-rpc\ui.json`. The choices made in v4.0.x lived in the web view and are reset once.
- `claude-rpc.exe --settings` opens the settings at launch. The installer's Start menu shortcut and its "Run" option use it.
- Notifications are attributed to the identity `eu.inerthel.claude-rpc`, registered by the installer.
- The installer comes from `installer/windows.nsi`. It keeps the install folder, Start menu shortcut and uninstall entry of earlier versions, upgrades them in place, and deletes the old web view data in `%LOCALAPPDATA%\eu.stealthylabs.claude-rpc`. Settings in `%USERPROFILE%\.claude-rpc` are kept.
- `npm run build` runs `scripts/build.js`, which needs no npm packages. `package.json` no longer carries a version: it is read from `src-tauri/Cargo.toml`.
- CI and releases use Rust 1.95.0, required by Slint 1.19.
- The README carries the "Made with Slint" badge required by Slint's royalty-free license.

### Removed
- Hover tooltips in the settings and the tray menu.
- Inserting a template variable at the caret: a variable is added at the end of the line you edited last.

## v4.0.5 (2026-11-11)

### Fixed
- **Start with Windows** showed as on when Windows had disabled the startup entry (Task Manager > Startup apps), so Claude RPC did not start at sign-in. The setting now shows the real state, and turning it on enables the entry again.
- **Private projects**: the activity was still published while Claude Desktop was on the Chat or Cowork tab, or while the tab could not be detected, with a Claude Code session running in a private folder. `{project}` is now empty outside a coding session.
- **Hide in Chat tab** also hides the activity when the Claude Desktop tab cannot be detected.
- An unreadable `config.json` no longer publishes with the default settings. Nothing is published until the file is fixed, and the settings window shows an error instead of overwriting it.
- With several sessions writing at once, the same activity was sent to Discord again each time their order changed.
- The provider "Unknown" is no longer shown on Discord.
- A profile button URL longer than 512 characters is now dropped. Discord rejected the whole activity.
- When the Claude Code sign-in token had expired and its renewal was refused, the same renewal was sent again every 10 minutes. It now waits for a new Claude Code sign-in (`/login`), picked up within 5 seconds, or until you press Refresh.
- **Effort** was missing for Claude Desktop Code sessions whenever the Desktop window did not show it. It is now read from the session log, which records the level of each turn, so it also follows a change made during the session. Claude Code alone uses the same source before its default setting.
- The tray menu lost the effort when the model line ended with "Adaptive" or "Extended".
- Reset times read from Claude Desktop keep their capitalization ("Sun 4:00 AM" instead of "sun 4:00 am").

### Changed
- The Usage page and the tray menu always show the **Fable weekly** limit. When Claude has not reported it, the row says so and how to get it back.
- Lower CPU use while Claude runs: detection now runs once per second instead of four times, session logs are listed from the project folders only, and process details are read once per process. The Claude Desktop window is read at most 5% of the time (every 2 to 15 seconds, depending on how long a read takes). Measured with Claude Desktop and four Code sessions open: 1.6% of one core instead of 5.3% in the same conditions. `SCAN_INTERVAL_MS` now defaults to 1000.
- A model named without a version shows the family alone, such as "Claude Opus", instead of a guessed version.
- **Copy diagnostic** adds the last usage request result, the Discord connection state, a config error, the age and source of each usage limit, the Claude Desktop scan time with its model candidates, and the Start with Windows state.

## v4.0.4 (2026-11-05)

### Added
- **Session name and git branch**: two options in Presence > Details add the Claude Code session title and its git branch to the first Discord line, for example "Claude Desktop (Code) · Fix login · main". Both are off by default. The tray menu shows them under the model. They are read from the session log and are only shown while a coding session is active, not in the Chat tab.
- **UI style** (Settings > General > Appearance): switch the settings window and the tray menu between Classic, **Discord Bento** (Discord palette, Nitro banner on the live preview and the tray's usage card, tiles), **Claude Code TUI** (monospace, carbon background, segmented terminal gauges), **Split Studio** (two columns with the Discord preview and the 5-hour and weekly gauges pinned on the right, compact tray), **Fluent Mica** (Windows 11 surfaces, 8 px corners, vertical indicator on the current page, native-style tray flyout) and **Orbit** (near-black canvas lit by a soft blue glow, outlined cards, pill controls). Each style has a dark and a light version and applies at once to both windows.
- **Tray menu sections** (Settings > General > Tray menu): hide what you do not use in the tray menu: session name, 5-hour session, 24-hour chart, weekly limits, usage credits, pause, activity type, Open Claude Desktop, Launch Claude Code, updates and the Discord status. Settings and Quit always stay.
- **OLED theme** next to Dark, System and Light: true black backgrounds for OLED screens, in every UI style and in the tray menu.
- **Animations**: pages and their blocks slide in, gauges fill and the 24-hour chart draws itself, the tray menu cascades open, colours crossfade when the style or theme changes, and each style has its own touches (animated Nitro gradient, blinking terminal cursor and typed-in lines, pinned column sliding in, Windows 11 flyout and page indicator). Everything stops when Windows "Show animations" is off.
- **Template variables** `{session}`, `{branch}`, `{reset5h}` and `{resetWeekly}`. The reset variables give the time left before the limit resets, such as "1h 40m".

### Fixed
- With several Claude Code sessions working at once, the model, project and timer followed whichever session wrote to its log last and could switch back and forth. The session shown is now the one you last typed a message in.
- **Private projects** ignored Claude Desktop worktree sessions (`<project>\.claude\worktrees\<name>`): such a session was never detected, so another session could be published while you worked in a private project. A worktree session now counts as its project, and `{project}` shows the project name.
- **Private projects** did not match a folder whose name differs only by an accented capital letter ("écoles" vs "Écoles").
- **Private projects** with several Claude Code sessions open: only the most recently written session was checked, so a session in a private folder could run while another session's activity was published. Nothing is published now while any session in a private folder was active in the last 10 minutes.

## v4.0.3 (2026-11-01)

### Changed
- **Plan names**: Claude Max 20x is shown as **Claude Ultra** and Claude Max 5x as **Claude Max**. Claude Ultra has no 5-hour limit: the 5-hour bar, chart and Discord toggle are hidden, and usage alerts follow the weekly limit instead.
- The plan stays in the tray menu while Claude is closed.

### Fixed
- Start with Windows could keep launching an old portable copy of Claude RPC after the installed version was updated, bringing back bugs already fixed (the 5-hour limit disappearing after the sign-in token expired). The installed copy now takes the startup entry back.
- A sign-in token rejected before its expiry date (revoked, or renewed by another Claude Code) left the 5-hour limit missing until Claude Code was used again. It is now renewed once and the request retried.
- While signed out, or with a sign-in Claude no longer accepts, the usage request was retried every minute; it now waits 10 minutes (Refresh skips the wait).

## v4.0.2 (2026-10-16)

### Fixed
- The 5-hour limit and its chart disappeared once Claude Code's sign-in token expired, about 8 hours after Claude Code was last used (for example while working in Claude Desktop or with agents on an API key). Claude RPC now renews the token the way Claude Code does and saves it back to `~/.claude/.credentials.json`.

### Changed
- Local builds without `TAURI_SIGNING_PRIVATE_KEY` now skip the updater signature instead of failing.

## v4.0.1 (2026-10-12)

### Fixed
- A subscription user could show as "Anthropic API" when an API key from an earlier Console login was still in `~/.claude/config.json`. A subscription plan on the signed-in account now counts as a subscription login.
- Usage limits from Claude Desktop were no longer read: its usage button now says "Weekly · all models: 17%" instead of "6% of 5-hour limit". Both formats are read.

## v4.0.0 (2026-09-27)

A new interface for the tray menu and the settings window.

### Added
- **Open Claude Desktop / Launch Claude Code** in the tray menu. Claude Desktop opens when it is installed (classic or Microsoft Store), otherwise its download page. Claude Code starts in a new terminal (Windows Terminal when installed) when `claude` is on `PATH` or in `%USERPROFILE%\.local\bin`, otherwise the install guide opens.
- **Usage credits**: the Usage page shows the extra usage spent this month against its cap, and the tray menu shows it while credits are on. Amounts use the account's billing currency, formatted for your Windows region. Never sent to Discord.
- **Desktop + CLI**: when a Claude Code CLI runs in a terminal beside Claude Desktop, Discord shows "Claude Desktop (Code) + CLI". The `{client}` variable follows.
- **About page** with links to the source code, the author's GitHub profile, the release notes and the issue tracker.
- A notice on the Profile buttons page: without Discord Nitro on your account, other people do not see the buttons.
- Discord's elapsed timer now starts with the Claude Code session in use, instead of the time Claude Desktop was opened.

### Changed
- **Redesigned tray menu**: model and client at the top, the 5-hour session in large with its 24-hour chart, weekly limits side by side, a pause switch with 30 min / 1 h / Tomorrow, the activity type as icons, and the Discord account and elapsed time at the bottom. Start with Windows moved to Settings > General.
- **Redesigned settings window** with a sidebar: Presence (live Discord preview, activity type, details, custom text with clickable variables), Usage, Privacy, Profile buttons, General and About. The footer shows when changes were last saved.
- Sessions count only Claude Desktop Code tabs and Claude Code CLIs started in a terminal, not IDE or background SDK workers.
- The browser right-click menu (Back, Refresh, Print…) is gone; text fields keep cut, copy and paste.

### Fixed
- A tray action (pause, activity type…) could replace an unreadable `config.json` with defaults, dropping private projects.
- A pause or Do Not Disturb set from the tray could be undone by typing in an open settings window.
- A rejected Discord update made the app reconnect four times a second.
- Claude Code subagent logs could be taken for the session, switching the model and start time.
- The usage cache was rewritten four times a second while Claude Desktop was open, and session logs were re-read at the same rate.
- The tray menu could open off-screen or over the taskbar on a second monitor or with a different display scale.
- Usage alerts were sent again after every app start.
- The internal engine could stop silently after an error; opening the settings restarts it. Quit waits at most 2 seconds.
- Two update installs could run at once, and an update that was withdrawn stayed offered.
- Start with Windows showed as on when the startup entry pointed to an old copy of the app.
- Launching Claude Code from the app inherited the environment of the session that started Claude RPC.
- Copy diagnostic could stay disabled when the clipboard did not answer.

## v3.9.0 (2026-09-26)

Claude RPC is now Windows only: macOS support has been removed.

### Added
- **Usage alerts**: Windows notifications when the 5-hour session passes 80% and 95%, and when it resets. Each one can be turned off in Settings > Notifications.
- **Pause activity**: the tray menu can hide the activity for 30 minutes, 1 hour or until midnight, then resume on its own. "Always" is the permanent Do Not Disturb.
- **Private projects**: nothing is published while you work in the listed folders (a folder name or a full path). An option also hides the activity while the Claude Desktop Chat tab is open.
- **Custom Discord text**: write the two Discord lines yourself with variables such as `{model}`, `{plan}`, `{effort}`, `{limit5h}`, `{project}` or `{sessions}`. Leave them empty for the default text.
- **Usage chart**: the tray menu draws the 5-hour usage of the last 24 hours under its bar. The history stays on your PC.
- **French interface**: settings and tray menu in French or English, following Windows by default (Settings > App > Language).
- **Claude plan label**: a **Plan** option next to Provider shows your Claude plan (Claude Free, Pro, Max (5x), Max (20x), Team or Enterprise) instead of "Subscription". It is read from Claude Code's local sign-in data.
- **Live tray tooltip**: hovering the tray icon shows the model and the usage limits.
- **Model icon** (optional): the small Discord image shows the model family (Opus, Sonnet, Fable, Haiku) instead of the terminal icon.
- **Sessions count**: the tray menu shows how many Claude Code sessions are open; Discord can show it too.
- **What's new**: release notes appear before an update is installed, and once more after the restart.
- **Copy diagnostic**: Settings > App copies what the app detects (processes, model source, provider) to paste in a bug report.

### Changed
- **Redesigned tray menu**: a status card shows the Discord connection, the model and effort, the app and plan, and a usage bar with its reset time for every limit, whatever Discord shows. The bars keep updating when Claude is closed. The menu window now fits its content.
- **Redesigned settings window**: status tiles, the Discord preview, and sections for Activity, Details shown, Notifications, Privacy, Discord text, Buttons and App.
- Settings save automatically; the Apply button is gone. Closing the window saves any pending edit first, and changes made from the tray menu are picked up by an open settings window instead of being overwritten.
- The preview says why nothing is on Discord (paused, private project, Claude not running) instead of showing a card that is not published, and hides buttons whose address Discord would reject.
- Refresh re-reads usage directly instead of opening the usage page in the browser.
- Detection does less work: the Claude Desktop window is read every 2 seconds instead of 4 times a second, the provider files every 5 seconds, and the status file is only rewritten when it changes.
- The usage request runs in the background, so a slow answer no longer freezes Discord updates, the settings or Quit.

### Fixed
- Conversation text containing "set model to" could be published as the model on Discord. Model and effort detection now require a complete local-command output record instead of matching ordinary user or assistant prose.
- When private-project filters are configured, coding activity is now hidden until its project directory is known, instead of publishing when the directory cannot be read.
- A half-written settings file could reset every setting to its default (DND off, everything shown). The file is now replaced in one step, and a file that cannot be read keeps the last good settings.
- A fallback usage value of 1 could be shown as 100%.
- In long Claude Desktop conversations the "Model:" button could be missed, which let other labels be taken for the model.
- With the usage popover open in the Code tab, the model could show as "Claude Fable 0". Labels with a percentage or a version 0 are no longer taken for models, and the session log is used when the "Model:" button is not found.
- Outside a project, Claude Desktop could show a project name such as `claude-rpc` as the model.
- The Inter font is bundled with the app; it was blocked by the app's security policy and the system font was used instead.
- Settings checkboxes showed no checkmark.
- The tray menu reports a failed update download, and says "Up to date" after a check that finds nothing.
- The "System" theme follows Windows when its theme changes.


## v3.8.0 (2026-09-25)

### Added
- **Weekly Fable limit**: the weekly usage limit scoped to Claude Fable is now read from the usage endpoint and can be shown in Discord RPC. A new `Fable` chip in Settings → Limits toggles it (`showLimitFable` in `config.json`, on by default).
- Claude Desktop's Code tab: the 5-hour usage shown on the composer's usage button is now read directly, so the 5h limit stays available without opening the usage popover.

### Changed
- **Provider labels**: `Amazon Bedrock` is now `AWS Bedrock`, `Google GCP Vertex` is now `Google Vertex`, `Microsoft Foundry` is now `Microsoft Azure`, and `Claude Account` is now `Subscription`.
- **Provider detection precedence** follows Claude Code: an `apiKeyHelper` wins over a login, and an active subscription login wins over an API key left on disk by an earlier Console login. A `CLAUDE_CODE_OAUTH_TOKEN` environment variable is reported as `Subscription`.
- The limits line no longer shows a bucket count: `Limits: 5h 3%` instead of `Limits (1): 5h 3%`.
- Settings → Limits is laid out as a row of chips with a short help line, and the settings window uses a themed scrollbar.

### Removed
- **Idle presence**: the option to keep a Discord presence while no Claude client runs is gone. The presence now always clears when neither Claude Code nor Claude Desktop is running. The `showIdle` setting is ignored.
- **Session title and project name**: Claude Code's details line no longer appends the session title or the project folder name. The `showSessionTitle` setting and its toggle are removed.
- Unused internal code: the `daemon_status` command, the `version` and `summary` keys of `status.txt`, unused status fields, unused CSS variables and the `scripts/export-tauri-exe.js` alias.

### Fixed
- **Desktop model and effort detection**: in Claude Desktop's Code tab, the `Model: …` and `Effort: …` picker buttons now take precedence over free text on screen (chat messages, usage popover labels), which previously caused the wrong model or no model to be detected.
- An open Claude Desktop Code session is now recognized as Code mode even when the home-screen markers are no longer visible.
- The weekly limit no longer disappears when the Desktop usage popover is closed: usage-endpoint values and on-screen values are merged instead of one replacing the other.
- Per-model weekly buckets shown in the Desktop usage popover are no longer mislabelled as the all-models weekly limit.
- A subscription OAuth token (`sk-ant-oat…`) is no longer mistaken for an Anthropic API key.
- Background Claude Code SDK workers started without a user session (for example by plugins, detected by `--no-session-persistence` with `--input-format stream-json`) no longer count as an active Claude Code session.

## v3.7.0 (2026-09-23)

### Added
- Claude Fable 5.1, Opus 5.5, Sonnet 5, and Haiku 4.5 model IDs and display names are recognized across CLI and Desktop detection.
- macOS Code detection recognizes bare `fable-` model tokens.

### Changed
- Model version parsing ignores snapshot dates; bare family names now resolve to Fable 5.1, Opus 5.5, Sonnet 5, or Haiku 4.5. The `opusplan` label no longer embeds a version.
- Removed cost and token accounting, debug output, the Sonnet-only limit, and decorative shadows from settings and the tray.
- Updated vulnerable Rust dependencies and the updater signing key. Existing installations require one manual installation of v3.7.0 to trust the new key; automatic updates resume afterwards.

### Fixed
- The Chrome native host no longer appears as an active Claude Code session. Discord presence clears when neither Claude Code nor Claude Desktop is running, even if a recent session log remains.

## v3.6.0 (2026-07-07)

### Changed
- **Internal restructure**: the daemon is now split into focused modules — `daemon/ipc.rs` (Discord IPC transport), `daemon/usage.rs` (costs, usage limits, OAuth) and `daemon/mod.rs` (detection/presence) — instead of a single 4,300-line file. No behavior change.
- **Single shared config model**: `ClaudeConfig` now lives in one shared `config.rs` used by both the tray app and the daemon, eliminating the duplicated-struct drift that previously caused saved settings to be silently wiped (the `show_idle` bug class).
- **Zero-warning policy**: the codebase is clippy-clean (macOS-only helpers are properly `#[cfg]`-gated, dead cross-platform stubs removed) and CI now enforces `cargo fmt --check` and `cargo clippy -D warnings` so warnings can't accumulate again.

### Fixed
- Stale UI comment still referencing the removed `Design` usage-limit filter.


## v3.5.0 (2026-06-20)

### Added
- **Usage cost panel**: a new Settings → Usage cost section breaks spend down per model family (Opus / Sonnet / Haiku / Fable) for the current session and across all projects, with token counts and the input/output split. The current session is computed live from the session log (cache-aware); the all-projects figures use Claude's own per-model accounting, with the active project's live session counted once (it replaces, not adds to, that project's stored last session). Optional Discord RPC labels expose per-model cost, the all-projects `$` total, current-project tokens, and the all-projects token total (the `Cost` / `Total` / `Proj tokens` / `All tokens` toggles in Settings → Mode, mutually exclusive per scope).
- **Custom window title bar**: the native Windows title bar is replaced by a minimal frameless bar — app logo on the left, window controls (minimize / maximize / close) on the right. The whole bar drags the window, double-click toggles maximize, and Close hides to the tray (same as the footer Close and the old window `X` — it never kills the daemon).

## v3.4.0 (2026-06-19)

### Added
- **Single instance**: a second launch (autostart + manual, double-click, installer post-run) no longer starts a second tray/daemon — it focuses/opens the existing settings window. Prevents two daemons fighting over the Discord presence. (`tauri-plugin-single-instance`.)
- **`Ultracode` effort tier**: when `/effort ultracode` is active, the RPC now shows `Ultracode`. The tier leaves `settings.json` `effortLevel` at `xhigh` (it is xhigh + workflow orchestration), so the real signal is the `/effort` "this session only" override recorded in the session log; it is parsed (and cached per session) and takes precedence over `effortLevel`.
- **Claude Fable 5 model**: `claude-fable-5` (including the Bedrock/Vertex IDs and the `[1m]` variant) now displays as `Claude Fable 5`. Mythos is intentionally not surfaced (invitation-only).
- **`Refresh limits`** button now forces an immediate OAuth usage re-fetch (it previously only opened the usage page).

### Changed
- **Usage percentages stay fresh**: any live Claude client now polls the OAuth usage endpoint every 60s instead of the 10-minute idle floor, and `Refresh limits` bypasses the poll interval/backoff.
- **Per-bucket usage freshness**: each limit bucket now carries its own timestamp and expires individually after 1h (kept below the 5h window) instead of a single 6h global cache — a stale bucket can no longer outlive its own reset, and a partial OAuth response no longer re-marks absent buckets as fresh.
- **Preview parity**: the Settings preview (header, body lines, buttons, and the limits tooltip) is now driven entirely by the daemon's real layout, removing the transient split-brain when switching RPC mode.
- **Settings → Limits row** redesigned: the `5h` / `All` / `Sonnet only` filters are now chips (the switch knob no longer overlaps the labels) laid out with flex-wrap.
- **Settings visual refresh**: premium dark desktop styling across the window (typography, spacing, controls, theme switch).

### Fixed
- **Idle presence now persists**: `main.rs`'s config struct was missing `show_idle`, so the toggle was silently wiped on every save and never took effect.
- **Windows Discord IPC hang**: if Discord accepted a presence write but never replied (half-open pipe), the single daemon thread — and app Quit — could block forever. Reads now time out (`PeekNamedPipe` poll on Windows, socket read/write timeouts on Unix) and the loop reconnects.
- A presence push whose acknowledgement never arrived was treated as successful; it now reconnects instead of caching a possibly-stale presence.
- Config reload no longer reads the file mtime twice (TOCTOU), so the cached stamp always matches the content actually loaded.
- UI-scraped usage percentages over 100% are clamped to 100 instead of being dropped (which previously skewed the `Limits (N)` count).

### Removed
- **`Design` usage-limit category** removed end-to-end — the Settings chip, config flag, OAuth/UI parsing, and display.
- Dead `webhook_url` config field removed from both config structs (it was never read and had no UI; existing config files still load).

## v3.3.1 (2026-05-14)

### Added
- **Idle presence**: new toggle in Settings → Mode — when enabled, Claude appears in Discord RPC even when no Claude Code or Claude Desktop is running. Displays usage limits if the Limits toggle is on.

### Changed
- Settings UI: "Idle presence" toggle added below DND in the Mode section.

## v3.3.0 (2026-05-14)

### Added
- Built-in auto-updater via `tauri-plugin-updater`: checks the latest signed GitHub release on startup, notifies in the settings window (banner) and tray menu, downloads and installs in place. Release workflow now signs the NSIS installer and publishes `latest.json`.
- Optional `Session title` visibility toggle — controls whether the Claude Code session title (or project-name fallback) is appended to the Discord RPC details.
- Resilient Claude Code model detection: the last detected model is cached per session so it survives the 256 KB tail-read window being filled by large attachments, with a `~/.claude.json` `lastModelUsage` fallback for fresh sessions before the first reply.

### Changed
- Discord RPC identity renamed to `Clawd` (activity name) with the Clawd mascot as the large image.
- App, system tray, and window icons switched to the transparent Clawd mascot (`logo/clawd.ico`); the settings window header uses the Clawd mascot.
- Settings preview now mirrors Discord's per-activity-type card layout exactly — the daemon computes the real header/primary/secondary/tertiary lines instead of the UI reconstructing them.
- Settings window reworked: smaller default size, `RPC` labels renamed to `IPC`, collapsed-section summaries, removed the Logo (URL/asset) option, footer rebalanced.
- README: banner image, updated feature list and versions.

### Fixed
- OAuth usage limit parsing: `utilization` is a 0..100 percentage and is no longer mistaken for a 0..1 ratio (e.g. `seven_day: 1.0` now shows `1%` instead of `100%`).
- When `Session title` is disabled, the project-name fallback (`- repo`) is no longer appended either.

### Security
- OAuth usage response dump (`oauth-usage-debug.json`) is now gated behind the `verbose` flag instead of being written on every poll.
- Discord IPC `read_frame` ping loop is bounded so a process squatting the `discord-ipc-*` pipe cannot keep the daemon thread spinning.

### Build
- `tauri.conf.json` gains `createUpdaterArtifacts` and the `updater` plugin config (endpoint + public key). Signing keys are supplied to CI via the `TAURI_SIGNING_PRIVATE_KEY` secret.

## v3.2.1 (2026-05-08)

### Fixed
- Fixed `5h 255%` saturation in OAuth usage parsing — `utilization` is returned as a percentage (e.g. `20.0`) not a 0..1 ratio. Parser now auto-detects scale.
- Fixed missing `Sonnet only` and `Design` limit categories — corrected OAuth bucket keys to `seven_day_sonnet` and `seven_day_omelette` (verified from live API response).

### Added
- Near-real-time usage refresh: when the active session JSONL is modified (i.e. a prompt completes), an OAuth fetch is scheduled with a 60s minimum interval (down from the 10 min idle cadence). Backoff on HTTP 429 reduced to 5 min.
- OAuth response is dumped to `~/.claude-rpc/oauth-usage-debug.json` for debugging.

## v3.2.0 (2026-05-08)

### Added
- AI session title in Discord RPC details for Claude Code (reads `ai-title` entry from session JSONL — e.g. `Claude Code - Build Claude RPC app with diagnostics`).
- Automatic Claude Pro/Max usage limits fetch via OAuth `https://api.anthropic.com/api/oauth/usage` endpoint — 5h and 7-day percentages now populate without needing Claude Desktop's Usage page open. Polls every 10 min with 30 min backoff on HTTP 429.

### Fixed
- Eliminated 1-second white window flash on app launch by creating the Settings webview lazily on first tray click instead of at startup.
- Eliminated console window flash when toggling "Start on Windows" or opening the tray menu — `reg.exe` calls now use `CREATE_NO_WINDOW` flag.
- Fixed false-positive Claude Sonnet 4.5 detection during idle — `read_session_tail` now skips `isSidechain: true` entries (Task subagent calls) and only considers `assistant`-type entries from the main thread.
- Fixed brief Sonnet 4.5 flash caused by background Claude SDK observers (e.g. `claude-mem-observer-sessions`) becoming the most-recently-modified JSONL — `find_latest_jsonl_file` now rejects sessions whose `cwd` traverses a hidden directory (`.claude-mem`, etc.).

### Build
- Quoted `process.execPath` in `scripts/build-tauri.js` to fix `'C:\Program' is not recognized` when Node lives under `C:\Program Files\nodejs`.

## v3.1.1 (2026-04-27)

### Added
- Added macOS Tauri build output with `.app`, `.dmg`, and portable arm64 binary artifacts.
- Added macOS Claude Code and Claude Desktop process detection.
- Added macOS Discord RPC IPC support through Unix `discord-ipc-*` sockets.
- Added macOS start-at-login support through a LaunchAgent.
- Added Claude account provider detection from `~/.claude.json` `oauthAccount`.
- Added macOS Claude Desktop model fallbacks for Chat, Cowork, and Code modes.
- Added macOS Claude Desktop Code effort detection from `ccd-effort-level`.

### Changed
- Build scripts now export platform-specific Tauri binaries and validate the signed macOS app bundle.
- `Refresh` opens Claude Usage with the native platform URL opener.
- Claude Code model detection now prioritizes the active session tail, including `/model` command output, before settings fallback.
- Default detection polling is now 250 ms so Desktop model/effort switches reach Discord faster.

### Fixed
- Fixed Claude Code showing `Unknown` after `/model default` when the active JSONL session contains the model label.
- Fixed provider showing `Unknown` for Claude Code account login on macOS.
- Fixed Claude Desktop on macOS falling back to plain `Claude` instead of the selected model.
- Fixed Claude Desktop `Code` mode on macOS being misclassified as `Cowork`.
- Fixed Claude Desktop `Cowork` mode on macOS being missed when Claude stores it as `task`.
- Fixed Claude Desktop `Cowork` model detection on macOS by reading `sticky-model-*` local storage entries.
- Fixed Claude Desktop `Cowork` model detection preferring stale local agent sessions over the active local storage model.
- Fixed Claude Desktop `Code` effort on macOS using CLI settings instead of the active Desktop effort value.
- Fixed Claude Desktop `Code` model detection on macOS preferring stale Claude Code session JSONL over the active Desktop model selector.
- Fixed macOS model detection reading stale LevelDB manifest entries before active `.ldb` / `.log` data files.
- Added macOS parsing for readable `Adaptive` and `Extended` model markers when Claude Desktop exposes them in local storage labels.

## v3.1.0 (2026-04-27)

### Added
- Added a tray menu toggle to start Claude RPC with Windows.

## v3.0.1 (2026-04-26)

### Changed
- Improved settings layout spacing, alignment, and window height.
- Added collapsible settings sections.
- Restored vertical scrolling only when expanded content overflows.
- Fixed dark theme dropdown option readability.

## v3.0.0 (2026-04-26)

### Added
- Native Tauri/Rust settings window and system tray.
- In-process Rust Discord IPC, process detection, status writing, and presence updates.
- Discord RPC modes: Playing, Watching, Listening, and Competing.
- Optional Discord buttons in Watching mode.
- DND toggle that clears Discord activity while Claude detection keeps running.
- Dark/System/Light settings themes.
- Claude Desktop UI Automation detection for mode, submode, model, effort, and usage limits.
- Usage limit controls for 5h, All, Sonnet only, and Design values.
- Cached usage limit values so RPC can keep showing percentages away from the Usage page.
- Refresh button to open Claude Usage and update cached limits.
- Optional RPC visibility toggles for provider and effort labels.
- Preview card that mirrors current RPC configuration.

### Changed
- Refactored Claude RPC to a native Tauri/Rust daemon.
- Removed the Node.js/Python/PyInstaller runtime path from the main build.
- Discord IPC, process detection, status writing, tray settings, and presence updates now run in-process.
- Build output is a single lightweight `bin/claude-rpc.exe`.
- Task Manager now groups settings and daemon under the same Tauri app process tree.
- Settings window resized for the expanded controls.

### Removed
- Bundled `node.exe`, `node_modules`, PyInstaller sidecar, PowerShell tray, and legacy JS daemon entry points.
- Legacy Python/Node entry points and build scripts.

## v2.4.0 (2026-04-18)

### Removed
- **Away / Idle / inactive states** — no more "Away" or "Idle" in Discord presence. While a Claude session (CLI or Desktop) is running, the presence reflects the live state; when no session is running, the presence is **cleared** instead of showing an Idle placeholder.
- `idleTimeoutMinutes` config key and `--no-idle` CLI flag (removed: always disabled now).
- PowerShell watcher `GetLastInputInfo` plumbing (`inputAgoMs` field). Watcher bumped to v23 without it.

## v2.3.5 (2026-04-18)

### Changed
- **Activity type**: `Watching Claude AI` → `Playing Claude AI` (Discord RPC `type: 3` → `type: 0`)
- **Idle detection** now driven by system keyboard/mouse activity via Win32 `GetLastInputInfo`. Typing anywhere (including inside the Claude Code CLI input box) keeps the presence active; "Away" only fires after `idleTimeoutMinutes` of zero user input.

### Added
- PowerShell watcher emits `inputAgoMs` field (system idle time in ms) — v22 watcher
- 15s startup grace window so the presence never flashes "Away" during watcher warm-up
- Event-driven presence refresh — first input observation fires an immediate update instead of waiting for the next 1s poll

## v2.3.4 (2026-04-18)

### Added
- **Claude Desktop Dispatch submode** detection via UI Automation scoring (e.g. `Cowork - Dispatch`)
- **Adaptive / Extended thinking** detection via `TogglePattern` — checks element, parent, and children so toggle state isn't inferred from label presence alone
- **Effort level** display (Low / Medium / High / Extra high / Max) for both:
  - Claude Desktop (parsed from UI button labels, e.g. `Sonnet 4.6 · High`)
  - Claude Code CLI (read from `~/.claude/settings.json` `effortLevel` field)
- **Provider expansion** — `detectProvider()` now also reads `~/.claude/settings.json` `env` block, supporting:
  - Anthropic API
  - Claude Account
  - Amazon Bedrock (`CLAUDE_CODE_USE_BEDROCK`)
  - Google GCP Vertex (`CLAUDE_CODE_USE_VERTEX`)
  - Microsoft Foundry (`CLAUDE_CODE_USE_FOUNDRY`)

### Changed
- **Tray menu redesign** (Codex-style layout):
  ```
  Claude Rich Presence
  Claude: Off / CLI (Code) / Desktop (Chat | Cowork | Cowork - Dispatch | Code)
  Claude Sonnet 4.6 · Extra high
  Provider: Anthropic API
  Discord: Connected
  ```
- Model line no longer carries `Model:` prefix (matches Codex Rich Presence style)
- Faster refresh intervals for Discord Rich Presence updates

### Fixed
- **`cachedModel` bakes in effort suffix** — effort is now re-read each tick, so `/effort medium` updates Discord within seconds without needing a session/model restart
- **PowerShell regex middle dot (`·`)** — `\u00b7` escape fixes effort extraction under Windows-1252 decode
- **`Sort-Object` on hashtables** — now uses a script block `{ $_.Score }`; sorting by property name silently ignored hashtable keys and broke mode scoring
- **Adaptive/Extended leaks between modes** — `watcherState` now resets `adaptive`/`extended` when mode or model changes

### Build
- `requirements.txt` bumped for Python 3.14: `pyinstaller>=6.15.0`, `Pillow>=11.0.0`
- `build.bat` uses `call` prefix for `.cmd` shims (npm, pip, pyinstaller) so the outer batch doesn't exit early

## v2.3.0 (2026-04-07)

### Added
- **All-in-one exe** — single `claude-rpc.exe` (~47 MB) embeds node.exe, JS runtime, node_modules, and logo assets. No external folders needed — double-click and go.
- **`scripts/build-dist.js`** — local build script matching the release CI pipeline
- **`launcher.js`** — experimental pure Node.js launcher with single-instance lock (Windows named pipe), not used in default build
- **`logo/tray-icon.b64`** — base64-encoded PNG tray icon source file
- **`sea-config.json`** + `build:sea` npm script — experimental Node.js Single Executable Application support

### Fixed
- **Zero console window** — PyInstaller `--windowed` (GUI subsystem) + `node.exe` with `CREATE_NO_WINDOW` ensures no CMD/PowerShell flash on launch
- **Tray process leak** — SIGINT/SIGTERM now explicitly kill the PowerShell tray before exit

### Changed
- **Release artifact** — single exe replaces the previous zip archive (exe + runtime/ + logo/)
- Tray icon loaded from `logo/tray-icon.b64` at runtime instead of inline base64 constant
- `.gitignore` now excludes `.claude/` local settings directory

## v2.2.1 (2026-04-06)

### Security
- **Pin Python deps to exact versions** - `requirements.txt` switched from `>=` to `==` for all 5 deps (`pystray`, `Pillow`, `python-dotenv`, `watchdog`, `uiautomation`), eliminating the supply-chain risk of unpinned PyPI resolution at release build time

### Removed
- `psutil` and `keyring` from `requirements.txt` - orphaned by removal of `presence.py` and `secure_env.py`

### Fixed
- `version_info.txt` version corrected to `2.2.0.0` (was incorrectly set to `2.1.0.0`)

## v2.2.0 (2026-04-04)

### Added
- **Config file** (`~/.claude-rpc/config.json`) for persistent preferences (idle timeout, DND, logo mode, webhook, verbose)
- **CLI flags**: `--version`, `--help`, `--verbose`, `--dnd`, `--no-idle`
- **Do Not Disturb mode** via config or `--dnd` flag - hides Discord presence
- **File-based logging** at `~/.claude-rpc/rpc.log` with automatic 1 MB rotation
- **Linux support** in watcher script (Claude Code detection via pgrep)
- **Multi-instance display** - shows instance count when multiple Claude Code sessions are running
- **Discord webhook notifications** (optional) on session start/end/away events
- **System tray for Node.js** (`tray.js`) - Windows NotifyIcon with DND toggle, Start on Boot, Quit
- **Automated CI/CD** - GitHub Actions for testing (Node 18/20/22) and release builds
- **Test suite** - 20 tests covering formatModelName, compareVersions, sanitizeString, config
- **Status file** (`~/.claude-rpc/status.txt`) for tray communication

### Fixed
- **LOGO_URL** pointed to old repo name `anthropic-rich-presence` instead of `claude-rpc`
- **findLatestJsonlFile()** now scans recursively (depth-limited to 3, excludes node_modules/.git/.venv)
- **Provider cache** now expires after 5 minutes instead of being permanent
- **DND mode** was referencing `global.dndMode` which was never set (dead code)
- **Idle timeout** now configurable via config file (was hardcoded to env var only)
- **.env loading** now checks `__dirname` first, fixing "DISCORD_CLIENT_ID missing" errors
- **Duplicate `atexit` import** in main.py
- **Build script** now installs production-only dependencies (`--omit=dev`), saving ~50 MB

### Removed
- `presence.py` (737 lines) - legacy RPC logic fully replaced by index.js
- `discord_ipc.py` (152 lines) - replaced by @xhayper/discord-rpc
- `secure_env.py` (77 lines) - replaced by secure-env.js
- `anthropic-rich-presence.spec` - legacy PyInstaller spec

### Changed
- `index.js` refactored to export `start()` function (importable by tray.js without side effects)
- `package.json` updated: main points to index.js, added vitest, keywords, engines, files field
- `.gitignore` cleaned up: added .venv, *.log, IDE dirs
- Watcher script bumped to v11 with Linux support
- Release workflow now builds `claude-rpc.exe` via PyInstaller + bundles Node.js runtime

## v2.1.0 (2026-03-31)

### Added
- Display "Opus Plan / Sonnet 4.6" in Discord RPC for Opus Plan Mode

## v2.0.0 (2026-03-20)

### Added
- Initial release
- Auto-detect Claude Code and Claude Desktop
- Live model tracking (Opus, Sonnet, Haiku)
- Extended thinking detection
- 1M context badge for supported models
- Session elapsed time from JSONL timestamps
- Idle timeout (15 minutes)
- Windows system tray with Start on Boot
- Zero-config Discord Application ID
- DPAPI/Keychain credential encryption
