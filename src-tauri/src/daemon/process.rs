use super::*;

#[cfg(windows)]
pub(super) struct ProcessEntry {
    process_id: u32,
    name: String,
}

#[derive(Debug, Clone)]
pub(super) struct ProcessSnapshot {
    pub(super) process_id: u32,
    pub(super) name: String,
    pub(super) executable_path: Option<String>,
    pub(super) command_line: Option<String>,
    pub(super) creation_date_ms: Option<u64>,
}

// Snapshots from the previous scan, by pid.
pub(super) type ProcessCache = HashMap<u32, ProcessSnapshot>;

#[cfg(windows)]
pub(super) fn scan_claude_processes(cache: &mut ProcessCache) -> Vec<ProcessSnapshot> {
    let snapshots: Vec<ProcessSnapshot> = list_process_entries()
        .into_iter()
        .filter(|entry| {
            entry.name.eq_ignore_ascii_case("claude.exe")
                || entry.name.eq_ignore_ascii_case("claude desktop.exe")
        })
        .map(|entry| {
            let creation_date_ms = query_process_creation_ms(entry.process_id);
            cached_snapshot(cache, entry.process_id, creation_date_ms).unwrap_or_else(|| {
                ProcessSnapshot {
                    process_id: entry.process_id,
                    name: entry.name,
                    executable_path: query_process_path(entry.process_id),
                    command_line: query_process_command_line(entry.process_id),
                    creation_date_ms,
                }
            })
        })
        .collect();
    refresh_process_cache(cache, &snapshots);
    snapshots
}

#[cfg(not(windows))]
pub(super) fn scan_claude_processes(_cache: &mut ProcessCache) -> Vec<ProcessSnapshot> {
    Vec::new()
}

// Image path and command line never change for a live process; the creation
// time tells a reused pid apart.
#[cfg(any(windows, test))]
fn cached_snapshot(
    cache: &ProcessCache,
    process_id: u32,
    creation_date_ms: Option<u64>,
) -> Option<ProcessSnapshot> {
    let created = creation_date_ms?;
    cache
        .get(&process_id)
        .filter(|cached| cached.creation_date_ms == Some(created))
        .cloned()
}

// Keeps only the pids seen this scan. A snapshot missing its creation time,
// path or command line is queried again next scan, as before the cache.
#[cfg(any(windows, test))]
fn refresh_process_cache(cache: &mut ProcessCache, snapshots: &[ProcessSnapshot]) {
    *cache = snapshots
        .iter()
        .filter(|snapshot| {
            snapshot.creation_date_ms.is_some()
                && snapshot.executable_path.is_some()
                && snapshot.command_line.is_some()
        })
        .map(|snapshot| (snapshot.process_id, snapshot.clone()))
        .collect();
}

pub(super) fn is_desktop_process(process: &ProcessSnapshot) -> bool {
    if process
        .command_line
        .as_deref()
        .is_some_and(is_background_helper)
    {
        return false;
    }
    let exe = process
        .executable_path
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();
    process.name.eq_ignore_ascii_case("claude desktop.exe")
        || exe.contains("windowsapps")
        || exe.contains("anthropicclaude")
        || exe.contains("\\program files\\claude")
        || exe.contains("\\appdata\\local\\anthropic")
        // Path unreadable: the Desktop binary is "Claude.exe" with a capital C,
        // the terminal CLI "claude.exe", and the name keeps its on-disk case.
        || (process.executable_path.is_none() && process.name == "Claude.exe")
}

pub(super) fn is_code_process(process: &ProcessSnapshot) -> bool {
    if process
        .command_line
        .as_deref()
        .is_some_and(is_background_helper)
    {
        return false;
    }
    let exe = process
        .executable_path
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase()
        .replace('\\', "/");
    (process.name.eq_ignore_ascii_case("claude.exe")
        || process.name.eq_ignore_ascii_case("claude")
        || exe.contains("/node_modules/@anthropic-ai/claude-code/")
        || exe.contains("/node_modules/claude-code/")
        || exe.contains("/.claude/local/")
        || exe.contains("/claude-code/"))
        && !is_desktop_process(process)
}

// Chrome keeps this helper running even when no Claude Code session is open.
// Inspect the launch argument, not text passed later as a user prompt.
fn is_chrome_native_host(command: &str) -> bool {
    split_command_line(command)
        .get(1)
        .is_some_and(|arg| arg == "--chrome-native-host")
}

fn is_background_helper(command: &str) -> bool {
    if is_chrome_native_host(command) {
        return true;
    }

    // claude-mem keeps a stateless SDK worker alive without a user session.
    let args = launch_args(command);
    has_flag(&args, "--no-session-persistence")
        && has_option(&args, "--input-format", "stream-json")
}

// Options of a command line, without the program and anything after "--".
// Quoted prompt text stays one argument, so mentioning a flag in a prompt
// cannot change how the process is classified.
fn launch_args(command: &str) -> Vec<String> {
    split_command_line(command)
        .into_iter()
        .skip(1)
        .take_while(|arg| arg != "--")
        .collect()
}

// Splits a command line as CommandLineToArgvW (the C runtime) does, so the
// options classified here are the ones the process actually sees. Only quotes
// group text; a single quote is a plain character (C:\Users\O'Connor). A run of
// backslashes before a quote gives half as many backslashes, and an odd run also
// makes the quote literal. Two quotes inside a quoted part are one literal quote.
fn split_command_line(command: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut chars = command.chars().peekable();
    loop {
        while chars.next_if(|ch| matches!(ch, ' ' | '\t')).is_some() {}
        if chars.peek().is_none() {
            break;
        }
        let mut arg = String::new();
        let mut in_quotes = false;
        while let Some(&ch) = chars.peek() {
            if ch == '\\' {
                let mut backslashes = 0;
                while chars.next_if_eq(&'\\').is_some() {
                    backslashes += 1;
                }
                // Backslashes are plain characters unless a quote follows them.
                let quoted = chars.peek() == Some(&'"');
                arg.push_str(&"\\".repeat(if quoted { backslashes / 2 } else { backslashes }));
                if quoted && backslashes % 2 == 1 {
                    chars.next();
                    arg.push('"');
                }
                continue;
            }
            chars.next();
            match ch {
                '"' if in_quotes => {
                    if chars.next_if_eq(&'"').is_some() {
                        arg.push('"');
                    } else {
                        in_quotes = false;
                    }
                }
                '"' => in_quotes = true,
                ' ' | '\t' if !in_quotes => break,
                _ => arg.push(ch),
            }
        }
        args.push(arg);
    }
    args
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|arg| arg == flag)
}

// "--name value" or "--name=value".
fn has_option(args: &[String], name: &str, value: &str) -> bool {
    let joined = format!("{name}={value}");
    args.iter().enumerate().any(|(i, arg)| {
        arg == &joined || (arg == name && args.get(i + 1).is_some_and(|next| next == value))
    })
}

// Claude Desktop's Code tab runs its bundled Claude Code from
// %APPDATA%\Claude\claude-code\<version>\claude.exe.
// The Store (MSIX) build keeps the same folder under its package's LocalCache.
pub(super) fn is_desktop_code_session(process: &ProcessSnapshot) -> bool {
    let exe = process
        .executable_path
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase()
        .replace('\\', "/");
    exe.contains("/appdata/roaming/claude/claude-code/")
        || exe.contains("/localcache/roaming/claude/claude-code/")
}

// A Claude Code started by hand in a terminal. Desktop, IDE extensions and SDK
// workers drive it through --output-format stream-json instead.
pub(super) fn is_interactive_cli(process: &ProcessSnapshot) -> bool {
    !is_desktop_code_session(process)
        && !process.command_line.as_deref().is_some_and(|command| {
            has_option(&launch_args(command), "--output-format", "stream-json")
        })
}

#[cfg(windows)]
fn query_process_command_line(process_id: u32) -> Option<String> {
    use windows::{
        Wdk::System::Threading::{NtQueryInformationProcess, ProcessCommandLineInformation},
        Win32::Foundation::UNICODE_STRING,
    };

    let handle = open_process_query(process_id)?;
    // A Windows command line is bounded by 32,767 UTF-16 characters.
    let mut buffer = vec![0u16; 32_768 + std::mem::size_of::<UNICODE_STRING>() / 2];
    let mut returned = 0;
    let status = unsafe {
        NtQueryInformationProcess(
            handle,
            ProcessCommandLineInformation,
            buffer.as_mut_ptr().cast(),
            (buffer.len() * 2) as u32,
            &mut returned,
        )
    };
    close_handle(handle);
    status.ok().ok()?;
    let value = unsafe { buffer.as_ptr().cast::<UNICODE_STRING>().read_unaligned() };
    let offset = (value.Buffer.0 as usize).checked_sub(buffer.as_ptr() as usize)?;
    let end = offset.checked_add(value.Length as usize)?;
    if offset < std::mem::size_of::<UNICODE_STRING>()
        || offset % 2 != 0
        || value.Length % 2 != 0
        || end > returned as usize
        || end > buffer.len() * 2
    {
        return None;
    }
    Some(String::from_utf16_lossy(&buffer[offset / 2..end / 2]))
}

#[cfg(windows)]
pub(super) fn list_process_entries() -> Vec<ProcessEntry> {
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return Vec::new();
    };

    let mut entries = Vec::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
        loop {
            entries.push(ProcessEntry {
                process_id: entry.th32ProcessID,
                name: wide_to_string(&entry.szExeFile),
            });

            if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                break;
            }
        }
    }

    close_handle(snapshot);
    entries
}

#[cfg(windows)]
pub(super) fn query_process_path(process_id: u32) -> Option<String> {
    let handle = open_process_query(process_id)?;
    let mut buffer = vec![0u16; 32_768];
    let mut len = buffer.len() as u32;
    let result = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        )
    };
    close_handle(handle);
    result.ok()?;
    Some(String::from_utf16_lossy(&buffer[..len as usize]))
}

#[cfg(windows)]
pub(super) fn query_process_creation_ms(process_id: u32) -> Option<u64> {
    let handle = open_process_query(process_id)?;
    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    let result =
        unsafe { GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user) };
    close_handle(handle);
    result.ok()?;
    filetime_to_unix_ms(creation)
}

#[cfg(windows)]
pub(super) fn open_process_query(process_id: u32) -> Option<HANDLE> {
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) }.ok()
}

#[cfg(windows)]
pub(super) fn close_handle(handle: HANDLE) {
    let _ = unsafe { CloseHandle(handle) };
}

#[cfg(windows)]
pub(super) fn wide_to_string(value: &[u16]) -> String {
    let len = value.iter().position(|ch| *ch == 0).unwrap_or(value.len());
    String::from_utf16_lossy(&value[..len])
}

#[cfg(windows)]
pub(super) fn filetime_to_unix_ms(value: FILETIME) -> Option<u64> {
    const WINDOWS_TO_UNIX_EPOCH_MS: u64 = 11_644_473_600_000;
    let ticks = ((value.dwHighDateTime as u64) << 32) | value.dwLowDateTime as u64;
    let ms = ticks / 10_000;
    ms.checked_sub(WINDOWS_TO_UNIX_EPOCH_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_stateless_sdk_workers_but_keeps_user_clients() {
        let mut process = ProcessSnapshot {
            process_id: 1,
            name: "claude.exe".into(),
            executable_path: Some(r"C:\Users\test\.local\bin\claude.exe".into()),
            command_line: None,
            creation_date_ms: None,
        };
        for command in [
            "claude.exe --output-format stream-json --verbose --input-format stream-json --model sonnet --permission-prompt-tool stdio --permission-mode dontAsk --no-session-persistence",
            r#""C:\Users\Test User\.local\bin\claude.exe" --no-session-persistence --input-format "stream-json""#,
            "/usr/local/bin/claude --no-session-persistence --input-format=stream-json",
        ] {
            process.command_line = Some(command.into());
            assert!(!is_code_process(&process), "{command}");
            assert!(!is_desktop_process(&process), "{command}");
        }
        for command in [
            "claude.exe --resume",
            "claude.exe --input-format stream-json",
            "claude.exe -p --no-session-persistence explain",
            r#"claude.exe -p "Explain --input-format stream-json --no-session-persistence""#,
            r#"claude.exe -p "Explain \"flags\" --no-session-persistence" --input-format stream-json"#,
            "claude.exe -- --input-format stream-json --no-session-persistence",
        ] {
            process.command_line = Some(command.into());
            assert!(is_code_process(&process), "{command}");
        }
        process.executable_path = Some(r"C:\Program Files\Claude\Claude.exe".into());
        process.command_line = Some(r#""C:\Program Files\Claude\Claude.exe""#.into());
        assert!(is_desktop_process(&process));
        assert!(!is_code_process(&process));
    }

    #[test]
    fn separates_desktop_sessions_terminal_clis_and_workers() {
        let process = |exe: &str, command: &str| ProcessSnapshot {
            process_id: 1,
            name: "claude.exe".into(),
            executable_path: Some(exe.into()),
            command_line: Some(command.into()),
            creation_date_ms: None,
        };
        let bundled = r"C:\Users\test\AppData\Roaming\Claude\claude-code\2.1.281\claude.exe";
        let native = r"C:\Users\test\.local\bin\claude.exe";

        let desktop_tab = process(
            bundled,
            "claude.exe --output-format stream-json --verbose --input-format stream-json --effort medium",
        );
        assert!(is_code_process(&desktop_tab));
        assert!(is_desktop_code_session(&desktop_tab));
        assert!(!is_interactive_cli(&desktop_tab));

        // IDE extensions and SDK workers (claude-mem under bun) stream JSON.
        let worker = process(
            native,
            "claude.exe --output-format stream-json --verbose --input-format stream-json --model claude-sonnet-4-5",
        );
        assert!(is_code_process(&worker));
        assert!(!is_desktop_code_session(&worker));
        assert!(!is_interactive_cli(&worker));
        let worker = process(native, "claude.exe --output-format=stream-json -p hi");
        assert!(!is_interactive_cli(&worker));

        for command in [
            "claude.exe",
            "claude.exe --resume",
            "claude.exe -p \"explain --output-format stream-json\"",
            "claude.exe --output-format json -p hi",
        ] {
            let cli = process(native, command);
            assert!(is_interactive_cli(&cli), "{command}");
            assert!(!is_desktop_code_session(&cli), "{command}");
        }
    }

    #[test]
    fn excludes_chrome_host_but_keeps_code_sessions() {
        let mut process = ProcessSnapshot {
            process_id: 1,
            name: "claude.exe".into(),
            executable_path: Some(r"C:\Users\test\.local\bin\claude.exe".into()),
            command_line: None,
            creation_date_ms: None,
        };
        for command in [
            r"C:\Users\test\.local\bin\claude.exe --chrome-native-host",
            r#""C:\Users\Test User\.local\bin\claude.exe" --chrome-native-host"#,
            "/usr/local/bin/claude --chrome-native-host",
        ] {
            process.command_line = Some(command.into());
            assert!(!is_code_process(&process), "{command}");
            assert!(!is_desktop_process(&process), "{command}");
        }
        for command in [
            "claude.exe",
            "claude.exe --resume",
            r#"claude.exe -p "Explain --chrome-native-host""#,
            "claude.exe -- --chrome-native-host",
        ] {
            process.command_line = Some(command.into());
            assert!(is_code_process(&process), "{command}");
        }
        process.command_line = None;
        assert!(is_code_process(&process));
    }

    #[test]
    fn reuses_process_snapshots_only_for_the_same_process() {
        let snapshot = |pid: u32, created: Option<u64>, command: Option<&str>| ProcessSnapshot {
            process_id: pid,
            name: "claude.exe".into(),
            executable_path: Some(r"C:\claude.exe".into()),
            command_line: command.map(str::to_string),
            creation_date_ms: created,
        };
        let mut cache = ProcessCache::new();
        refresh_process_cache(
            &mut cache,
            &[
                snapshot(1, Some(100), Some("claude.exe --resume")),
                snapshot(2, None, Some("claude.exe")),
                snapshot(3, Some(300), None),
                snapshot(4, Some(400), Some("claude.exe")),
            ],
        );
        // Incomplete snapshots are not kept.
        assert_eq!(cache.len(), 2);

        let reused = cached_snapshot(&cache, 1, Some(100)).unwrap();
        assert_eq!(reused.command_line.as_deref(), Some("claude.exe --resume"));
        // Same pid, other creation time: a new process.
        assert!(cached_snapshot(&cache, 1, Some(101)).is_none());
        assert!(cached_snapshot(&cache, 1, None).is_none());
        assert!(cached_snapshot(&cache, 5, Some(100)).is_none());

        // Pids gone from the scan are evicted; a refreshed one replaces the old.
        refresh_process_cache(&mut cache, &[snapshot(1, Some(101), Some("claude.exe"))]);
        assert_eq!(cache.len(), 1);
        assert!(cached_snapshot(&cache, 4, Some(400)).is_none());
        assert_eq!(
            cached_snapshot(&cache, 1, Some(101))
                .unwrap()
                .command_line
                .as_deref(),
            Some("claude.exe")
        );
    }

    #[test]
    fn splits_command_lines_like_the_c_runtime() {
        let split = |command: &str| split_command_line(command);
        // A single quote is part of the path.
        assert_eq!(
            split(r"C:\Users\O'Connor\.local\bin\claude.exe --resume"),
            [r"C:\Users\O'Connor\.local\bin\claude.exe", "--resume"]
        );
        assert_eq!(split(r"\\server\\share a"), [r"\\server\\share", "a"]);
        // 2n backslashes before a quote close the quoted part: "D:\\" is D:\.
        assert_eq!(split(r#""D:\\" --resume"#), [r"D:\", "--resume"]);
        // An odd run escapes the quote: "D:\" keeps the rest of the line in one
        // argument, as the process itself reads it.
        assert_eq!(split(r#""D:\" --resume"#), [r#"D:" --resume"#]);
        assert_eq!(split(r#"claude.exe "D:\""#), ["claude.exe", "D:\""]);
        // A quote in the middle of an argument joins it.
        assert_eq!(
            split(r#"claude.exe --output-format="stream-json" -p hi"#),
            ["claude.exe", "--output-format=stream-json", "-p", "hi"]
        );
        // Two quotes inside a quoted part are one literal quote.
        assert_eq!(split(r#"x "a""b c""#), ["x", r#"a"b c"#]);
        assert!(split("   ").is_empty());
    }

    #[test]
    fn classifies_quoted_and_mid_argument_options() {
        let process = |command: &str| ProcessSnapshot {
            process_id: 1,
            name: "claude.exe".into(),
            executable_path: Some(r"C:\Users\O'Connor\.local\bin\claude.exe".into()),
            command_line: Some(command.into()),
            creation_date_ms: None,
        };
        // The option is recognised whether or not its value is quoted.
        let worker = process(r#"claude.exe --output-format="stream-json" -p hi"#);
        assert!(!is_interactive_cli(&worker));
        let worker = process(r#"claude.exe --no-session-persistence --input-format="stream-json""#);
        assert!(!is_code_process(&worker));
        assert!(is_background_helper(
            r#"claude.exe --no-session-persistence --input-format="stream-json""#
        ));
        // A quote in the install path does not hide the options after it.
        let cli = process(r"C:\Users\O'Connor\.local\bin\claude.exe --resume");
        assert!(is_interactive_cli(&cli));
    }

    #[test]
    fn unreadable_claude_exe_is_not_a_terminal_cli() {
        let process = |name: &str, exe: Option<&str>| ProcessSnapshot {
            process_id: 1,
            name: name.into(),
            executable_path: exe.map(str::to_string),
            command_line: None,
            creation_date_ms: None,
        };
        // Claude.exe with its capital C is the Desktop binary.
        let desktop = process("Claude.exe", None);
        assert!(is_desktop_process(&desktop));
        assert!(!is_code_process(&desktop));
        // A terminal CLI whose path cannot be read stays a CLI.
        let cli = process("claude.exe", None);
        assert!(is_code_process(&cli));
        assert!(is_interactive_cli(&cli));
    }

    #[test]
    fn finds_the_desktop_code_session_in_the_store_package() {
        let store = r"C:\Users\test\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Claude\claude-code\2.1.281\claude.exe";
        let process = ProcessSnapshot {
            process_id: 1,
            name: "claude.exe".into(),
            executable_path: Some(store.into()),
            command_line: Some(
                "claude.exe --output-format stream-json --input-format stream-json".into(),
            ),
            creation_date_ms: None,
        };
        assert!(is_desktop_code_session(&process));
        assert!(!is_interactive_cli(&process));
    }
}
