<p align="center"><img src="logo/banner.svg" alt="Claude RPC" width="100%"></p>

# Claude RPC

Claude RPC shows your Claude Code and Claude Desktop activity as a Discord Rich Presence on Windows. A tray app detects the running Claude client, the model and effort, the provider or plan and the usage limits, then publishes them to the Discord desktop app.

## Requirements

- Windows 10 or 11.
- The Discord desktop app, running and signed in.
- Claude Code (CLI) or Claude Desktop.

To build from source:

- Rust 1.95.0 (the version used by CI and releases; Slint 1.19 needs it).
- Node.js 22 and npm, to run the build and test scripts.
- Visual Studio Build Tools with the C++ workload.
- NSIS 3 (`makensis`), to build the installer.

## Install

Download one of these files from the latest GitHub release:

- `Claude.RPC_4.1.1_x64-setup.exe`: installer. It installs to `%LOCALAPPDATA%\Claude RPC` and replaces an earlier version in place.
- `claude-rpc.exe`: portable executable.

Updates:

- v3.7.0 to v4.0.5 install the current version from the update item of their tray menu.
- From v4.1.0, the app checks GitHub releases. When a newer version exists, the tray menu and the settings show it, and **Download** opens its release page.
- Versions before v3.7.0 cannot verify the current update signature. Install the new version manually.

Build from source:

```powershell
npm test
npm run build
```

`npm run build` writes `src-tauri\target\release\claude-rpc.exe`, a copy at `bin\claude-rpc.exe`, and the installer under `src-tauri\target\release\bundle\nsis\`. With `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` set, it also writes the installer's `.sig` with `npx @tauri-apps/cli@2.10.1 signer sign`.

## Usage

Start Claude RPC. It runs in the notification area.

<p align="center">
  <img src="docs/tray-menu.png" alt="Tray menu" height="520">
  <img src="docs/settings.png" alt="Settings window" height="520">
</p>

The screenshots use sample data.

- Right-click the icon to open the menu: model and client, usage limits with a 24-hour chart of the 5-hour session, usage credits, pause, activity type, Open Claude Desktop, Launch Claude Code, settings, updates.
- Left-click the icon to open the settings: Presence, Usage, Privacy, Profile buttons, General, About.
- Hover the icon to see the model and the usage limits.
- Press `Escape` or click elsewhere to close the menu.
- Run `claude-rpc.exe --settings` to open the settings at launch. Starting the app while it runs opens its settings.

Settings > General picks the theme (Dark, OLED, System, Light) and the UI style (Classic, Discord Bento, Claude Code TUI, Split Studio, Fluent Mica, Orbit) of the settings and the tray menu.

The menu opens Claude Desktop when it is installed, or its download page. It starts `claude` in a new terminal when Claude Code is on `PATH` or in `%USERPROFILE%\.local\bin`, or opens the install guide.

Settings save as soon as they change. The Discord preview at the top of the settings shows the card as published, or why nothing is published.

## Configuration

Settings are stored in `%USERPROFILE%\.claude-rpc\config.json`. The settings window edits every key below. The theme, the UI style, the hidden tray menu sections and the last settings page are stored in `ui.json` in the same folder.

| Key | Type | Default | Effect |
|---|---|---|---|
| `rpcMode` | string | `playing` | Activity type: `playing`, `watching`, `listening` or `competing`. |
| `dnd` | bool | `false` | Publish nothing while detection keeps running. |
| `pauseUntilMs` | number | `0` | Publish nothing until this Unix time in milliseconds. |
| `showProvider` | bool | `true` | Show the provider (Subscription, Anthropic API, AWS Bedrock, Google Vertex, Microsoft Azure). |
| `showPlan` | bool | `true` | Replace "Subscription" with the Claude plan (Free, Pro, Max, Ultra, Team, Enterprise). Max 20x is shown as Claude Ultra, Max 5x as Claude Max. Needs `showProvider`. |
| `showEffort` | bool | `true` | Show the thinking effort. |
| `showSessions` | bool | `false` | Show the number of open Claude Code sessions when there are two or more. |
| `modelIcon` | bool | `false` | Use the model family icon as the small Discord image. |
| `showSessionName` | bool | `false` | Add the Claude Code session title (set by `/rename` or by Claude Desktop) to the first Discord line. |
| `showBranch` | bool | `false` | Add the session's git branch to the first Discord line. |
| `showLimits` | bool | `true` | Show usage limits on Discord. |
| `showLimit5h`, `showLimitAll`, `showLimitFable` | bool | `true` | Choose the 5-hour, weekly and Fable weekly limits shown on Discord. Claude Ultra has no 5-hour limit. |
| `detailsTemplate`, `stateTemplate` | string | `""` | Custom Discord lines. Empty uses the default text. |
| `privateProjects` | string list | `[]` | Folder names or paths whose sessions are never published. A name also covers its subfolders. Nothing is published while any session in these folders was active in the last 10 minutes, or while the folder of a running session is unknown. |
| `hideInChat` | bool | `false` | Publish nothing while the Claude Desktop Chat tab is open. |
| `alert80`, `alert95`, `alertReset` | bool | `true` | Windows notifications for the 5-hour session, or the weekly limit on Claude Ultra. |
| `language` | string | `auto` | Interface language: `auto`, `en` or `fr`. |
| `buttons` | list | Claude, GitHub Repo | Up to two `{ "label", "url" }` buttons, sent in `watching` mode only. |

Template variables: `{model}`, `{effort}`, `{plan}`, `{provider}`, `{limits}`, `{limit5h}`, `{limitWeekly}`, `{limitFable}`, `{reset5h}`, `{resetWeekly}`, `{sessions}`, `{project}`, `{session}`, `{branch}`, `{client}`, `{mode}`. `{reset5h}` and `{resetWeekly}` give the time left before the limit resets, such as `1h 40m`. `{session}` and `{branch}` are empty in the Chat tab and when no session log was written in the last hour.

Environment variables:

| Variable | Default | Effect |
|---|---|---|
| `CLAUDE_RPC_DIR` | `%USERPROFILE%\.claude-rpc` | Folder for settings, status, usage cache and usage history. |
| `CLAUDE_DIR_PATH` | `%USERPROFILE%\.claude` | Claude Code data folder. |
| `DISCORD_CLIENT_ID` | built-in application | Discord application used for the presence. |
| `SCAN_INTERVAL_MS` | `1000` | Process scan interval, minimum 250. |
| `CLAUDE_MODEL`, `ANTHROPIC_MODEL` | none | Model fallback when no session names one. |

## Detection

| Target | Source |
|---|---|
| Claude Desktop | `claude.exe` process path. |
| Desktop mode and model | UI Automation labels of the Claude window, read every 2 seconds, and `%APPDATA%\Claude\claude_desktop_config.json`. |
| Claude Code model | Latest session log in `~\.claude\projects`, `/model` output, then settings and environment fallbacks. |
| Plan | `~\.claude\.credentials.json`, then `~\.claude.json`. |
| Usage limits | Claude usage API with the Claude Code sign-in, and the Claude Desktop usage button and popover. |
| Session title and git branch | `custom-title` and `gitBranch` fields of the same session log. |
| Usage credits | `extra_usage` in the same Claude usage API response, in the account's billing currency. Never sent to Discord. |

## Limitations

- Windows only. macOS support was removed in v3.9.0.
- Desktop detection reads window labels. A Claude Desktop interface change can break model or mode detection until the app is updated.
- Discord shows buttons only in `watching` mode. Without Discord Nitro on your account, other people do not see them.
- The model icons load from this repository's `main` branch on GitHub.
- Usage limits need a Claude subscription signed in to Claude Code, or Claude Desktop open.
- Claude Code is detected from its `claude.exe` process. An install that runs through `node.exe` is not detected. A session inside WSL is not detected.

## License

MIT. See `LICENSE`.

The interface uses [Slint](https://slint.dev) under the Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0. This badge is the attribution that license requires:

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)

The Geist font in `src-tauri/ui/fonts/` is under the SIL Open Font License 1.1.
