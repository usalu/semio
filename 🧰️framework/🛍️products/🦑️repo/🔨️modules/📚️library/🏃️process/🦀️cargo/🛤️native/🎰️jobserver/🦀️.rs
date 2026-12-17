//! 🎰️ GNU make compatible job-token pool of one Cargo run: a named fifo on Unix, a named semaphore on Windows.
//! The grammar of the client variables and the vectors are those of the unit-cache jobserver module (`../../../⚡️caching/🦀️cargo/🗃️unit-cache/🎰️jobserver`).
//! @see https://www.gnu.org/software/make/manual/html_node/POSIX-Jobserver.html
//! @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎰️jobserver/🟦️.ts

use serde_json::Value;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎰️jobserver/🧬️schema/🔣️.json")).expect("jobserver schema"));

fn protocol(key: &str) -> &'static Value {
    &SCHEMA["definitions"]["Protocol"]["const"][key]
}

fn words(key: &str) -> Vec<&'static str> {
    protocol(key).as_array().expect("jobserver word list").iter().filter_map(Value::as_str).collect()
}

/// 🔤️ The variables a job-token client reads, in the order the `jobserver` crate (so Cargo, rustc and `cc`) reads them.
pub fn variables() -> Vec<&'static str> { words("authPrecedence") }

/// 🪪️ The variable the POSIX stand-ins export: the descriptor pair they found open before their runtime started.
pub const VERIFIED_VARIABLE: &str = "SEMIO_UNIT_CACHE_JOBSERVER_FDS";

/// 🧱️ The highest descriptor number a child can be handed.
pub const MAXIMUM_DESCRIPTOR: i64 = 63;

/// 🔝️ The most tokens one pool can hold (the maximum count of its Win32 semaphore).
pub const MAXIMUM_TOKENS: usize = 1024;

/// 🚫️ Why a named pool is unreachable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason { Malformed, Disabled, NotInherited, OutOfRange, MissingFifo }

impl Reason {
    /// 🏷️ The schema spelling of the reason.
    pub fn name(self) -> &'static str {
        match self { Self::Malformed => "malformed", Self::Disabled => "disabled", Self::NotInherited => "not-inherited", Self::OutOfRange => "out-of-range", Self::MissingFifo => "missing-fifo" }
    }
}

/// 🎰️ The pool a process is told about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    None,
    Pipe { read: i64, write: i64 },
    Fifo { path: String },
    Semaphore { name: String },
    Closed { variable: String, reason: Reason },
}

/// 🔎️ The `--jobserver-auth` (else `--jobserver-fds`) value of the first variable that is set: the last declaration wins and the value ends at the first space.
pub fn auth(environment: &dyn Fn(&str) -> Option<String>) -> Option<(String, Option<String>)> {
    let variable = variables().into_iter().find(|name| environment(name).is_some())?;
    let text = environment(variable)?;
    for flag in ["--jobserver-auth=", "--jobserver-fds="] {
        if let Some(at) = text.rfind(flag) {
            return Some((variable.to_owned(), Some(text[at + flag.len()..].split(' ').next().unwrap_or("").to_owned())));
        }
    }
    Some((variable.to_owned(), None))
}

fn decimal(text: &str) -> Option<i64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

/// 🧭️ Classifies the pool the environment names on `windows` or POSIX, with the grammar of the `jobserver` crate: `fifo:PATH` or `R,W` on POSIX, any non-empty name on Windows. Descriptors are trusted only when the census variable lists them.
pub fn endpoint(environment: &dyn Fn(&str) -> Option<String>, windows: bool, is_fifo: &dyn Fn(&str) -> bool) -> Endpoint {
    let Some((variable, Some(value))) = auth(environment) else { return Endpoint::None };
    let closed = |reason| Endpoint::Closed { variable: variable.clone(), reason };
    if windows { return if value.is_empty() { closed(Reason::Malformed) } else { Endpoint::Semaphore { name: value } }; }
    if value.split(':').next() == Some("fifo") {
        let path = value.split_once(':').map_or("", |(_, path)| path);
        return if path.is_empty() { closed(Reason::Malformed) } else if is_fifo(path) { Endpoint::Fifo { path: path.to_owned() } } else { closed(Reason::MissingFifo) };
    }
    let Some((first, second)) = value.split_once(',') else { return closed(Reason::Malformed) };
    let (Some(read), Some(write)) = (decimal(first), decimal(second)) else { return closed(Reason::Malformed) };
    if read < 0 || write < 0 { return closed(Reason::Disabled); }
    if read > MAXIMUM_DESCRIPTOR || write > MAXIMUM_DESCRIPTOR { return closed(Reason::OutOfRange); }
    let census = environment(VERIFIED_VARIABLE).and_then(|text| text.split_once(',').map(|(left, right)| (left.to_owned(), right.to_owned())));
    match census {
        Some((left, right)) if left.bytes().all(|b| b.is_ascii_digit()) && right.bytes().all(|b| b.is_ascii_digit()) && !left.is_empty() && !right.is_empty() && left.parse() == Ok(read) && right.parse() == Ok(write) => Endpoint::Pipe { read, write },
        _ => closed(Reason::NotInherited),
    }
}

/// 🗂️ Whether a path is a named pipe.
pub fn is_fifo(path: &str) -> bool {
    #[cfg(unix)]
    { use std::os::unix::fs::FileTypeExt; std::fs::metadata(path).is_ok_and(|meta| meta.file_type().is_fifo()) }
    #[cfg(not(unix))]
    { let _ = path; false }
}

/// 🔒️ The environment of a command whose pool is unreachable: every client variable that is set loses its jobserver words and names the empty pool (or just `-j1`), and `NUM_JOBS` is 1.
pub fn closed_pool_environment(environment: &dyn Fn(&str) -> Option<String>, empty: Option<&str>) -> BTreeMap<String, String> {
    let mut patch = BTreeMap::from([("NUM_JOBS".to_owned(), "1".to_owned())]);
    for name in variables() {
        let Some(value) = environment(name) else { continue };
        let mut kept: Vec<String> = value.split(' ').filter(|word| !word.is_empty() && !word.starts_with("--jobserver-auth=") && !word.starts_with("--jobserver-fds=") && !is_jobs_word(word)).map(str::to_owned).collect();
        kept.push("-j1".to_owned());
        if let Some(empty) = empty { kept.extend([format!("--jobserver-fds=fifo:{empty}"), format!("--jobserver-auth=fifo:{empty}")]); }
        patch.insert(name.to_owned(), kept.join(" "));
    }
    patch
}

#[path = "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎰️jobserver/🦀️.rs"]
mod local_limit;
pub use local_limit::local_cargo_limit;

fn is_jobs_word(word: &str) -> bool {
    word.strip_prefix("-j").is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
}

/// 🏳️ The `MAKEFLAGS` value that hands the pool to a client.
pub fn makeflags(tokens: usize, endpoint: &str, semaphore: bool) -> String {
    let flag = protocol("authFlag").as_str().expect("auth flag");
    format!("-j{tokens} {flag}{}", if semaphore { endpoint.to_owned() } else { format!("fifo:{endpoint}") })
}

#[cfg(unix)]
mod channel {
    use super::*;
    use std::fs::File;
    use std::io::{Read, Write};
    use std::os::unix::fs::OpenOptionsExt;

    unsafe extern "C" { fn mkfifo(path: *const std::ffi::c_char, mode: u32) -> i32; }

    #[cfg(target_os = "macos")]
    const NONBLOCK: i32 = 0x0004;
    #[cfg(not(target_os = "macos"))]
    const NONBLOCK: i32 = 0o4000;

    /// 🧵️ A named fifo holding the published tokens, read without blocking.
    pub struct Channel { pub endpoint: String, file: File }

    impl Channel {
        pub fn open(directory: &Path, name: &str, published: usize) -> io::Result<Self> {
            std::fs::create_dir_all(directory)?;
            let path = directory.join(name);
            let _ = std::fs::remove_file(&path);
            let text = std::ffi::CString::new(path.to_string_lossy().as_bytes()).map_err(io::Error::other)?;
            if unsafe { mkfifo(text.as_ptr(), 0o600) } != 0 { return Err(io::Error::last_os_error()); }
            let file = std::fs::OpenOptions::new().read(true).write(true).custom_flags(NONBLOCK).open(&path)?;
            let mut channel = Self { endpoint: path.to_string_lossy().into_owned(), file };
            channel.add(published)?;
            Ok(channel)
        }

        pub fn try_acquire(&mut self) -> io::Result<bool> {
            match self.file.read(&mut [0u8; 1]) {
                Ok(1) => Ok(true),
                Ok(_) => Ok(false),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(false),
                Err(error) => Err(error),
            }
        }

        pub fn add(&mut self, count: usize) -> io::Result<()> {
            if count == 0 { return Ok(()); }
            let token = protocol("token").as_str().expect("token").as_bytes()[0];
            self.file.write_all(&vec![token; count])
        }

        pub fn close(self) {
            let endpoint = self.endpoint.clone();
            drop(self);
            let _ = std::fs::remove_file(endpoint);
        }
    }
}

#[cfg(windows)]
mod channel {
    use super::*;
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateSemaphoreW(attributes: *mut c_void, initial: i32, maximum: i32, name: *const u16) -> *mut c_void;
        fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
        fn ReleaseSemaphore(handle: *mut c_void, count: i32, previous: *mut i32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    /// 🪟️ A named Win32 semaphore holding the published tokens, polled with a zero timeout.
    pub struct Channel { pub endpoint: String, handle: *mut c_void }
    unsafe impl Send for Channel {}

    impl Channel {
        pub fn open(_directory: &Path, _name: &str, published: usize) -> io::Result<Self> {
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
            let endpoint = format!("{}{}-{:012x}", protocol("semaphorePrefix").as_str().expect("semaphore prefix"), std::process::id(), nonce & 0xffff_ffff_ffff);
            let name: Vec<u16> = endpoint.encode_utf16().chain([0]).collect();
            let handle = unsafe { CreateSemaphoreW(std::ptr::null_mut(), published as i32, MAXIMUM_TOKENS as i32, name.as_ptr()) };
            if handle.is_null() { return Err(io::Error::last_os_error()); }
            Ok(Self { endpoint, handle })
        }

        pub fn try_acquire(&mut self) -> io::Result<bool> { Ok(unsafe { WaitForSingleObject(self.handle, 0) } == 0) }

        pub fn add(&mut self, count: usize) -> io::Result<()> {
            if count == 0 || unsafe { ReleaseSemaphore(self.handle, count as i32, std::ptr::null_mut()) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
        }

        pub fn close(self) { unsafe { CloseHandle(self.handle); } }
    }
}

use channel::Channel;

struct State {
    capacity: usize,
    debt: usize,
    held: usize,
    implicit_free: bool,
    closed: bool,
    channel: Option<Channel>,
}

/// 🏊️ A GNU make compatible job-token pool of `tokens` slots: the owner keeps one implicit slot and publishes the rest, as a top-level `make` does.
pub struct Jobserver {
    directory: PathBuf,
    state: Mutex<State>,
}

/// 🎫️ One held job slot, given back on drop.
pub struct Slot<'a> { server: &'a Jobserver, implicit: bool }

impl Slot<'_> {
    /// 🪢️ Whether this is the implicit slot of the pool owner.
    pub fn implicit(&self) -> bool { self.implicit }
}

impl Drop for Slot<'_> {
    fn drop(&mut self) { self.server.give_back(self.implicit); }
}

impl Jobserver {
    /// 🆕️ Creates a pool of `tokens` slots (1 to [`MAXIMUM_TOKENS`]) below `directory`.
    pub fn create(tokens: usize, directory: &Path) -> io::Result<Self> {
        if !(1..=MAXIMUM_TOKENS).contains(&tokens) { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Jobserver size out of range")); }
        let channel = Channel::open(directory, protocol("fifoName").as_str().expect("fifo name"), tokens - 1)?;
        Ok(Self { directory: directory.to_owned(), state: Mutex::new(State { capacity: tokens, debt: 0, held: 0, implicit_free: true, closed: false, channel: Some(channel) }) })
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, State> { self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) }

    /// 📏️ The pool as it is sized now.
    pub fn tokens(&self) -> usize { self.locked().capacity }

    /// 🔌️ The published endpoint (fifo path or semaphore name).
    pub fn endpoint(&self) -> String { self.locked().channel.as_ref().map(|channel| channel.endpoint.clone()).unwrap_or_default() }

    /// 🌱️ The client variables that hand the pool to Cargo and every compiler it starts.
    pub fn environment(&self) -> Vec<(String, String)> {
        let state = self.locked();
        let Some(channel) = &state.channel else { return Vec::new() };
        let flags = makeflags(state.capacity, &channel.endpoint, cfg!(windows));
        words("clientEnvironment").into_iter().map(|name| (name.to_owned(), flags.clone())).collect()
    }

    /// 🔁️ Sizes the live pool to `tokens`: added tokens are published at once, tokens clients hold are retired as they come back.
    pub fn resize(&self, tokens: usize) -> io::Result<()> {
        if !(1..=MAXIMUM_TOKENS).contains(&tokens) { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Jobserver size out of range")); }
        let mut state = self.locked();
        if state.closed { return Err(io::Error::other("Jobserver closed")); }
        if tokens > state.capacity {
            let delta = tokens - state.capacity;
            let forgiven = state.debt.min(delta);
            state.debt -= forgiven;
            if let Some(channel) = state.channel.as_mut() { channel.add(delta - forgiven)?; }
        } else if tokens < state.capacity {
            let delta = state.capacity - tokens;
            let mut removed = 0;
            while removed < delta && state.channel.as_mut().is_some_and(|channel| channel.try_acquire().unwrap_or(false)) { removed += 1; }
            state.debt += delta - removed;
        }
        state.capacity = tokens;
        Ok(())
    }

    /// 🎫️ Takes one slot if one is free right now: the implicit slot first, then a published token.
    pub fn try_acquire(&self) -> Option<Slot<'_>> {
        let mut state = self.locked();
        if state.closed || state.held >= state.capacity { return None; }
        if state.implicit_free {
            state.implicit_free = false;
            state.held += 1;
            return Some(Slot { server: self, implicit: true });
        }
        if state.channel.as_mut()?.try_acquire().ok()? {
            state.held += 1;
            return Some(Slot { server: self, implicit: false });
        }
        None
    }

    /// ⏳️ Takes one slot, polling the pool until one frees up, `cancelled` says stop or `timeout` passes.
    pub fn acquire(&self, cancelled: &dyn Fn() -> bool, timeout: Option<Duration>) -> Option<Slot<'_>> {
        let started = Instant::now();
        let poll = Duration::from_millis(protocol("pollMs").as_u64().expect("poll"));
        loop {
            if let Some(slot) = self.try_acquire() { return Some(slot); }
            if cancelled() || self.locked().closed || timeout.is_some_and(|limit| started.elapsed() >= limit) { return None; }
            std::thread::sleep(poll);
        }
    }

    /// 🧮️ How many slots are held.
    pub fn held(&self) -> usize { self.locked().held }

    fn give_back(&self, implicit: bool) {
        let mut state = self.locked();
        state.held = state.held.saturating_sub(1);
        if state.closed { return; }
        if implicit { state.implicit_free = true; } else if state.debt > 0 { state.debt -= 1; } else if let Some(channel) = state.channel.as_mut() { let _ = channel.add(1); }
    }

    /// 🔗️ Runs `run` with the client environment; afterwards the fifo holds exactly the tokens that belong in it: tokens that a killed client took with it are replaced by a new fifo.
    pub fn with_client<T>(&self, run: impl FnOnce(&[(String, String)]) -> T) -> T {
        let environment = self.environment();
        let outcome = run(&environment);
        let _ = self.reconcile();
        outcome
    }

    fn reconcile(&self) -> io::Result<()> {
        let mut state = self.locked();
        if state.closed { return Ok(()); }
        let implicit = usize::from(!state.implicit_free);
        let expected = (state.capacity - 1 + state.debt).saturating_sub(state.held - implicit.min(state.held));
        let Some(mut previous) = state.channel.take() else { return Ok(()) };
        let mut returned = 0;
        while returned <= expected && previous.try_acquire().unwrap_or(false) { returned += 1; }
        if returned != expected {
            let name = format!("{}{:012x}", protocol("fifoReplacementPrefix").as_str().expect("replacement"), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos()) & 0xffff_ffff_ffff);
            if let Ok(replacement) = Channel::open(&self.directory, &name, expected) {
                previous.close();
                state.channel = Some(replacement);
                return Ok(());
            }
        }
        let restored = previous.add(returned);
        state.channel = Some(previous);
        restored
    }

    /// 🛑️ Closes the pool and removes its directory without ever failing: every problem becomes a returned warning, so a finished build keeps its own exit status.
    pub fn retire(&self) -> Vec<(String, String)> {
        let mut warnings = Vec::new();
        let channel = {
            let mut state = self.locked();
            state.closed = true;
            state.channel.take()
        };
        if let Some(channel) = channel { channel.close(); }
        let mut last = None;
        for delay in [0u64, 10, 40, 160] {
            if delay > 0 { std::thread::sleep(Duration::from_millis(delay)); }
            match std::fs::remove_dir_all(&self.directory) {
                Ok(()) => { last = None; break; }
                Err(error) if error.kind() == io::ErrorKind::NotFound => { last = None; break; }
                Err(error) => last = Some(error),
            }
        }
        if let Some(error) = last { warnings.push((self.directory.to_string_lossy().into_owned(), error.to_string())); }
        warnings
    }
}

impl Drop for Jobserver {
    fn drop(&mut self) { let _ = self.retire(); }
}

/// 🛑️ Applies an explicit positive Cargo job limit to the local pool size.
pub fn local_tokens(tokens: usize, configured: Option<&str>) -> usize {
    match configured.filter(|text| text.strip_prefix('+').unwrap_or(text).bytes().all(|byte| byte.is_ascii_digit()) && !text.is_empty() && *text != "+") {
        Some(text) => text.trim_start_matches('+').parse::<usize>().ok().filter(|limit| *limit > 0).map_or(tokens, |limit| tokens.min(limit)),
        None => tokens,
    }
}

/// 🧮️ The job count a Cargo process gets: the local grant plus the light slots the environment names (the units that run on a worker).
pub fn cargo_jobs(local: usize, light: Option<&str>) -> usize {
    local.max(1) + light.and_then(|text| text.parse::<usize>().ok()).unwrap_or(0)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
