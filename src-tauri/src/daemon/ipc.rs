// Discord IPC transport: framing, handshake, activity pushes, and the
// per-platform connection (named pipe on Windows, unix socket elsewhere).

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::{
    fs::{File, OpenOptions},
    os::windows::io::AsRawHandle,
    thread,
};
#[cfg(unix)]
use std::{os::unix::net::UnixStream, path::PathBuf};

#[cfg(windows)]
use windows::Win32::{Foundation::HANDLE, System::Pipes::PeekNamedPipe};

use super::sanitize_discord_user;

const IPC_READ_TIMEOUT_MS: u64 = 5_000;
const IPC_MAX_FRAME_LEN: usize = 1024 * 1024;

pub(crate) struct DiscordIpc {
    connection: IpcConnection,
    pub(crate) username: Option<String>,
    nonce: u64,
}

enum IpcConnection {
    #[cfg(windows)]
    File(File),
    #[cfg(unix)]
    Unix(UnixStream),
}

impl Write for IpcConnection {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(windows)]
            Self::File(file) => file.write(buf),
            #[cfg(unix)]
            Self::Unix(stream) => stream.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::File(file) => file.flush(),
            #[cfg(unix)]
            Self::Unix(stream) => stream.flush(),
        }
    }
}

impl IpcConnection {
    /// Fill `buf` before `deadline`, taking bytes as they arrive so that a frame
    /// larger than the pipe buffer still completes.
    fn read_exact_until(&mut self, buf: &mut [u8], deadline: Instant) -> std::io::Result<()> {
        match self {
            #[cfg(windows)]
            Self::File(file) => read_pipe_until(file, buf, deadline),
            #[cfg(unix)]
            Self::Unix(stream) => read_stream_until(stream, buf, deadline),
        }
    }
}

// Windows named pipes opened as a plain blocking `File` cannot use
// `set_read_timeout`. PeekNamedPipe (non-destructive) reports how many bytes are
// buffered; read only those so nothing blocks, and check the deadline each poll.
#[cfg(windows)]
fn read_pipe_until<R: Read + AsRawHandle>(
    pipe: &mut R,
    buf: &mut [u8],
    deadline: Instant,
) -> std::io::Result<()> {
    let handle = HANDLE(pipe.as_raw_handle());
    let mut filled = 0;
    while filled < buf.len() {
        if Instant::now() >= deadline {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "discord ipc read timed out",
            ));
        }
        let mut available: u32 = 0;
        unsafe { PeekNamedPipe(handle, None, 0, None, Some(&mut available), None) }.map_err(
            |_| std::io::Error::new(std::io::ErrorKind::BrokenPipe, "discord ipc pipe closed"),
        )?;
        if available == 0 {
            thread::sleep(Duration::from_millis(25));
            continue;
        }
        let take = (available as usize).min(buf.len() - filled);
        pipe.read_exact(&mut buf[filled..filled + take])?;
        filled += take;
    }
    Ok(())
}

// Unix sockets only have a per-read timeout, so re-arm it with what is left of
// the deadline before every read.
#[cfg(unix)]
fn read_stream_until(
    stream: &mut UnixStream,
    buf: &mut [u8],
    deadline: Instant,
) -> std::io::Result<()> {
    let mut filled = 0;
    while filled < buf.len() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "discord ipc read timed out",
            ));
        }
        stream.set_read_timeout(Some(left))?;
        match stream.read(&mut buf[filled..]) {
            Ok(0) => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "discord ipc closed",
                ))
            }
            Ok(read) => filled += read,
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::Interrupted
                        | std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::TimedOut
                ) => {}
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

/// A stream-level failure: the caller drops the connection. InvalidData is
/// reserved for a rejected SET_ACTIVITY (see `read_response`).
fn frame_error(msg: &'static str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::ConnectionAborted, msg)
}

/// Opcode and payload length from a frame header. An oversized frame means the
/// stream is out of sync.
fn frame_header(header: [u8; 8]) -> std::io::Result<(u32, usize)> {
    let opcode = u32::from_le_bytes(header[0..4].try_into().unwrap());
    let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
    if len > IPC_MAX_FRAME_LEN {
        return Err(frame_error("discord ipc frame too large"));
    }
    Ok((opcode, len))
}

/// Parse a frame payload. CLOSE (opcode 2) ends the connection before its
/// payload is parsed, since Discord may send it empty.
fn frame_value(opcode: u32, payload: &[u8]) -> std::io::Result<Value> {
    if opcode == 2 {
        return Err(frame_error("discord closed ipc"));
    }
    serde_json::from_slice(payload).map_err(|_| frame_error("discord ipc: invalid json payload"))
}

/// Username from the reply to the handshake. Anything but READY (an ERROR from
/// a pipe that is not Discord, say) means this slot is unusable.
fn handshake_username(ready: &Value) -> std::io::Result<Option<String>> {
    if ready.get("evt").and_then(Value::as_str) != Some("READY") {
        return Err(frame_error("discord ipc: handshake not READY"));
    }
    Ok(ready
        .get("data")
        .and_then(|data| data.get("user"))
        .and_then(|user| user.get("username"))
        .and_then(Value::as_str)
        .and_then(sanitize_discord_user))
}

impl DiscordIpc {
    pub(crate) fn connect(client_id: &str) -> std::io::Result<Self> {
        // One budget for every slot: run() retries on each tick while Discord is
        // closed, so the whole scan must stay bounded. A slot gets half of what is
        // left, so a silent one cannot starve those after it.
        let deadline = Instant::now() + Duration::from_millis(IPC_READ_TIMEOUT_MS);
        for connection in discord_ipc_connections() {
            let now = Instant::now();
            let slot_deadline = now + deadline.saturating_duration_since(now) / 2;
            let mut client = Self {
                connection,
                username: None,
                nonce: 0,
            };
            if client.handshake(client_id, slot_deadline).is_ok() {
                return Ok(client);
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "discord ipc",
        ))
    }

    fn handshake(&mut self, client_id: &str, deadline: Instant) -> std::io::Result<()> {
        self.send_frame(0, &json!({ "v": 1, "client_id": client_id }))?;
        let ready = self.read_frame(deadline)?;
        self.username = handshake_username(&ready)?;
        Ok(())
    }

    pub(crate) fn set_activity(&mut self, activity: Value) -> std::io::Result<()> {
        let nonce = self.next_nonce();
        self.send_frame(
            1,
            &json!({
                "cmd": "SET_ACTIVITY",
                "args": { "pid": std::process::id(), "activity": activity },
                "nonce": nonce,
            }),
        )?;
        self.read_response(&nonce)
    }

    pub(crate) fn clear_activity(&mut self) -> std::io::Result<()> {
        let nonce = self.next_nonce();
        self.send_frame(
            1,
            &json!({
                "cmd": "SET_ACTIVITY",
                "args": { "pid": std::process::id() },
                "nonce": nonce,
            }),
        )?;
        self.read_response(&nonce)
    }

    fn read_response(&mut self, nonce: &str) -> std::io::Result<()> {
        // One deadline for the whole round trip, not one per frame.
        let deadline = Instant::now() + Duration::from_millis(IPC_READ_TIMEOUT_MS);
        for _ in 0..4 {
            let frame = self.read_frame(deadline)?;
            if frame.get("nonce").and_then(Value::as_str) == Some(nonce) {
                if frame.get("evt").and_then(Value::as_str) == Some("ERROR") {
                    // Rejected payload, connection still healthy.
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "discord rpc error",
                    ));
                }
                return Ok(());
            }
        }
        // No frame carried our nonce within the budget: treat the push as
        // unconfirmed rather than silently successful, so the run loop drops the
        // connection and reconnects instead of caching a presence that may never
        // have landed. With no event subscriptions the response is normally the
        // very first frame, so this only fires on a genuinely wedged/desynced peer.
        Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "discord rpc: no matching response",
        ))
    }

    fn next_nonce(&mut self) -> String {
        self.nonce += 1;
        format!("claude-rpc-{}-{}", std::process::id(), self.nonce)
    }

    fn send_frame(&mut self, opcode: u32, payload: &Value) -> std::io::Result<()> {
        let data = serde_json::to_vec(payload)?;
        self.connection.write_all(&opcode.to_le_bytes())?;
        self.connection
            .write_all(&(data.len() as u32).to_le_bytes())?;
        self.connection.write_all(&data)?;
        self.connection.flush()
    }

    fn read_frame(&mut self, deadline: Instant) -> std::io::Result<Value> {
        // Bound the loop: a peer that only ever sends PING (opcode 3) must not
        // be able to keep this thread spinning forever.
        for _ in 0..16 {
            let mut header = [0u8; 8];
            self.connection.read_exact_until(&mut header, deadline)?;
            let (opcode, len) = frame_header(header)?;
            let mut payload = vec![0u8; len];
            self.connection.read_exact_until(&mut payload, deadline)?;
            let value = frame_value(opcode, &payload)?;
            match opcode {
                1 => return Ok(value),
                3 => {
                    let _ = self.send_frame(4, &value);
                }
                _ => {}
            }
        }
        Err(frame_error("discord ipc: too many control frames"))
    }
}

// Each slot is opened only when reached, so a failed handshake moves on without
// keeping the previous pipe open. With Discord closed, every open fails at once.
#[cfg(windows)]
fn discord_ipc_connections() -> impl Iterator<Item = IpcConnection> {
    (0..10).filter_map(|id| {
        let path = format!(r"\\?\pipe\discord-ipc-{id}");
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .ok()
            .map(IpcConnection::File)
    })
}

#[cfg(unix)]
fn discord_ipc_connections() -> impl Iterator<Item = IpcConnection> {
    discord_ipc_roots()
        .into_iter()
        .flat_map(|base| (0..10).map(move |id| base.join(format!("discord-ipc-{id}"))))
        .filter_map(|path| UnixStream::connect(path).ok())
        .map(|stream| {
            // Bound blocking writes so a wedged Discord can't hang the daemon
            // thread (and Quit's handle.join); reads are re-armed per call.
            let _ = stream.set_write_timeout(Some(Duration::from_millis(IPC_READ_TIMEOUT_MS)));
            IpcConnection::Unix(stream)
        })
}

#[cfg(unix)]
fn discord_ipc_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for name in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
        if let Some(path) = std::env::var_os(name).map(PathBuf::from) {
            push_unique_path(&mut roots, path);
        }
    }
    for path in ["/tmp", "/var/tmp", "/usr/tmp"] {
        push_unique_path(&mut roots, PathBuf::from(path));
    }
    roots
}

#[cfg(unix)]
fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.iter().any(|existing| existing == &path) {
        paths.push(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_frame_drops_the_connection() {
        let mut header = [0u8; 8];
        header[4..8].copy_from_slice(&((IPC_MAX_FRAME_LEN as u32) + 1).to_le_bytes());
        let err = frame_header(header).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::ConnectionAborted);
    }

    #[test]
    fn close_frame_with_empty_payload_drops_the_connection() {
        let err = frame_value(2, &[]).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::ConnectionAborted);
    }

    #[test]
    fn invalid_json_drops_the_connection() {
        let err = frame_value(1, b"{").unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::ConnectionAborted);
    }

    #[test]
    fn handshake_requires_ready_and_reads_username() {
        let error = json!({ "cmd": "DISPATCH", "evt": "ERROR", "data": {} });
        let err = handshake_username(&error).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::ConnectionAborted);

        let ready = json!({ "evt": "READY", "data": { "user": { "username": "alice" } } });
        assert_eq!(
            handshake_username(&ready).unwrap(),
            Some("alice".to_string())
        );
    }

    #[cfg(windows)]
    #[test]
    fn read_times_out_at_the_deadline_on_a_silent_pipe() {
        let (mut reader, _writer) = std::io::pipe().unwrap();
        let start = Instant::now();
        let mut buf = [0u8; 8];
        let err = read_pipe_until(
            &mut reader,
            &mut buf,
            Instant::now() + Duration::from_millis(100),
        )
        .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[cfg(windows)]
    #[test]
    fn frame_larger_than_pipe_buffer_is_read_in_chunks() {
        let (mut reader, mut writer) = std::io::pipe().unwrap();
        let expected = vec![7u8; 300_000];
        let data = expected.clone();
        let feeder = std::thread::spawn(move || writer.write_all(&data).unwrap());
        let mut out = vec![0u8; expected.len()];
        read_pipe_until(
            &mut reader,
            &mut out,
            Instant::now() + Duration::from_secs(5),
        )
        .unwrap();
        feeder.join().unwrap();
        assert_eq!(out, expected);
    }

    #[cfg(unix)]
    #[test]
    fn read_times_out_at_the_deadline_on_a_silent_socket() {
        let (_peer, mut stream) = UnixStream::pair().unwrap();
        let start = Instant::now();
        let mut buf = [0u8; 8];
        let err = read_stream_until(
            &mut stream,
            &mut buf,
            Instant::now() + Duration::from_millis(100),
        )
        .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[cfg(unix)]
    #[test]
    fn frame_larger_than_socket_buffer_is_read_in_chunks() {
        let (mut peer, mut stream) = UnixStream::pair().unwrap();
        let expected = vec![7u8; 300_000];
        let data = expected.clone();
        let feeder = std::thread::spawn(move || peer.write_all(&data).unwrap());
        let mut out = vec![0u8; expected.len()];
        read_stream_until(
            &mut stream,
            &mut out,
            Instant::now() + Duration::from_secs(5),
        )
        .unwrap();
        feeder.join().unwrap();
        assert_eq!(out, expected);
    }
}
