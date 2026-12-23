//! 🎟️ `semio-build-scheduler`: the `RUSTC_WRAPPER` of the release build driver.
//!
//! Every rustc invocation that compiles a crate asks the driver's broker for memory admission with its
//! unit identity, keeps the jobserver token Cargo gave its job while it waits (handing it back would let Cargo's
//! helper thread spend it on another unit while this one can never reacquire it), runs rustc, streams the
//! child's resident memory and pressure charge every second or sends liveness when a sample is unavailable. It
//! reports peak RSS, CPU time and rmeta time at completion. Version and print probes and unmanaged
//! builds run rustc directly.
//! The wire definitions in `🎟️admission/🧬️schema/🔣️.json` include `AdmitRequestV1`, `VerdictV1`, `RefusalV1`,
//! `HeartbeatV1`, `RssReportV1` and `DoneReportV1`.
//! @see ../../📓️2026-10-13-scalable-build-architecture.md §6.2 (ticket BUILD-SEMIO-TECH-PLAY-FOR-CDN-DEPLOYMENT)


#[allow(dead_code)]
#[path = "../../../🪓️termination/🎟️admitted/🦀️.rs"]
mod admitted;
#[path = "🔖️owned-growth/🦀️.rs"]
mod owned_growth;
pub(crate) use owned_growth::Capability as VerifiedOwnedCompilerInput;

/// 🧬️ Session ownership inside the rustc wrapper: rustc inherits the owner token Cargo's owning `repo` session tagged, and that session's sentinel and sweep already cover it.
/// @see ../../../🪓️termination/🧹️session/🦀️.rs
mod session {
    pub fn tag(_command: &mut std::process::Command) {}
    pub fn sweep_before(_command: &std::process::Command) {}
    pub struct Sentinel;
    impl Sentinel { pub fn arm(_group: i32) -> Self { Self } }
}
#[cfg(windows)]
#[path = "../../../../⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"]
pub(crate) mod windows_child;

use admitted::{Observed, Stop};
use std::env;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// 🧾️ The identity and graph facts of one rustc unit, read from its arguments and Cargo's environment.
#[derive(Debug, Clone, PartialEq)]
struct Unit {
    crate_name: String,
    package: String,
    version: String,
    target: String,
    crate_types: Vec<String>,
    out_dir: String,
    extra_filename: String,
    codegen_units: Option<u32>,
    lto: Option<String>,
    source: String,
    manifest_dir: String,
    primary: bool,
    emits_link: bool,
    build_script_out_dir: Option<String>,
    externs: Vec<String>,
}

/// 🧷️ Options whose value is the next argument, so it is never mistaken for the crate root source.
const VALUED: [&str; 16] = ["--crate-name", "--crate-type", "--edition", "--emit", "--out-dir", "--target", "--extern", "-C", "-L", "-l", "--cfg", "--check-cfg", "--cap-lints", "--error-format", "--json", "-Z"];

/// 📥️ Reads one level of rustc response files for the same admission facts as direct arguments.
fn expand_admission_arguments(args: &[OsString]) -> Result<Vec<String>, String> {
    let mut expanded = Vec::new();
    for arg in args {
        let text = arg.to_str().ok_or_else(|| "compiler argument is not UTF-8".to_string())?;
        if let Some(path) = text.strip_prefix('@').filter(|path| !path.is_empty()) {
            let content = std::fs::read_to_string(path).map_err(|error| format!("cannot read compiler response file: {error}"))?;
            expanded.extend(content.lines().map(str::to_string));
        } else { expanded.push(text.to_string()); }
    }
    Ok(expanded)
}

/// 🔎️ Reads the unit a compile invocation builds, returning `None` for probes (`-vV`, `--print`).
fn parse_unit(args: &[String], var: &dyn Fn(&str) -> Option<String>) -> Option<Unit> {
    let mut crate_name = None;
    let mut emits_link = false;
    let mut has_emit = false;
    let mut codegen_units = None;
    let mut lto = None;
    let (mut crate_types, mut externs) = (Vec::new(), Vec::new());
    let (mut target, mut out_dir, mut extra, mut source) = (None, None, String::new(), None);
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        let (key, inline) = match arg.split_once('=') {
            Some((key, value)) if key.starts_with("--") => (key, Some(value.to_string())),
            _ => (arg, None),
        };
        if arg == "-vV" || arg == "-V" || key == "--print" || arg == "-" { return None; }
        let joined_codegen = arg.strip_prefix("-C").filter(|rest| !rest.is_empty()).map(str::to_string);
        let value = if inline.is_some() || joined_codegen.is_some() { inline.clone().or(joined_codegen.clone()) } else if VALUED.contains(&key) { index += 1; args.get(index).cloned() } else { None };
        match (key, value) {
            ("--crate-name", Some(value)) => crate_name = Some(value),
            ("--crate-type", Some(value)) => crate_types.extend(value.split(',').map(str::to_string)),
            ("--target", Some(value)) => target = Some(value),
            ("--emit", Some(value)) => { has_emit = true; emits_link |= value.split(',').any(|part| part.split('=').next() == Some("link")); }
            ("--out-dir", Some(value)) => out_dir = Some(value),
            ("--extern", Some(value)) => { if let Some((_, path)) = value.split_once('=') { externs.push(path.to_string()); } }
            (flag, Some(value)) if flag.starts_with("-C") => { if let Some(name) = value.strip_prefix("extra-filename=") { extra = name.to_string(); } if let Some(units) = value.strip_prefix("codegen-units=") { codegen_units = Some(units.parse::<u32>().ok().filter(|value| *value > 0).unwrap_or(0)); } if value == "lto" || value.starts_with("lto=") { lto = Some(match value.as_str() { "lto=off" => "off", "lto=thin" => "thin", _ => "other" }.to_string()); } }
            (other, None) if !other.starts_with('-') && other.ends_with(".rs") => source = Some(other.to_string()),
            _ => {}
        }
        index += 1;
    }
    let crate_name = crate_name?;
    if crate_types.is_empty() { crate_types.push("lib".to_string()); }
    Some(Unit {
        crate_name,
        package: var("CARGO_PKG_NAME").unwrap_or_default(),
        version: var("CARGO_PKG_VERSION").unwrap_or_default(),
        target: target.unwrap_or_else(|| "host".to_string()),
        crate_types,
        out_dir: out_dir.unwrap_or_default(),
        extra_filename: extra,
        codegen_units,
        lto,
        source: source.unwrap_or_default(),
        manifest_dir: var("CARGO_MANIFEST_DIR").unwrap_or_default(),
        primary: var("CARGO_PRIMARY_PACKAGE").is_some(),
        emits_link: !has_emit || emits_link,
        build_script_out_dir: var("OUT_DIR"),
        externs,
    })
}

const POST_LINK_TARGET: &str = "post-link";
const POST_LINK_TOOLS: [(&str, &str); 3] = [("wasm-bindgen", "wasm_bindgen"), ("wasm-opt", "wasm_opt"), ("wasm-tools", "wasm_tools")];
const POST_LINK_PROBES: [&str; 5] = ["--version", "-V", "--help", "-h", "help"];

/// 🛠️ Names the post-link wasm tool a program file stands for (`wasm-bindgen`, `wasm-opt`, `wasm-tools`, with or without `.exe`).
fn post_link_tool(program: &std::ffi::OsStr) -> Option<(&'static str, &'static str)> {
    let name = std::path::Path::new(program).file_stem()?.to_str()?.to_ascii_lowercase();
    POST_LINK_TOOLS.iter().copied().find(|(tool, _)| *tool == name)
}

/// 🛠️ Reads the admission unit of one post-link tool run: the tool as the crate, `post-link` as the target and the input wasm as the source; `None` for probes and runs without an input wasm.
fn parse_tool_unit(tool: (&str, &str), args: &[String]) -> Option<Unit> {
    if args.iter().any(|arg| POST_LINK_PROBES.contains(&arg.as_str())) { return None; }
    let input = args.iter().find(|arg| !arg.starts_with('-') && arg.to_ascii_lowercase().ends_with(".wasm"))?;
    let source = absolute(input);
    let path = std::path::Path::new(&source);
    let stem: String = path.file_stem()?.to_string_lossy().chars().map(|character| if character.is_ascii_alphanumeric() { character } else { '_' }).collect();
    Some(Unit {
        crate_name: tool.1.to_string(),
        package: tool.0.to_string(),
        version: String::new(),
        target: POST_LINK_TARGET.to_string(),
        crate_types: vec!["bin".to_string()],
        out_dir: path.parent().map(|parent| parent.to_string_lossy().into_owned()).unwrap_or_default(),
        extra_filename: format!("-{stem}"),
        codegen_units: None,
        lto: None,
        source,
        manifest_dir: String::new(),
        primary: false,
        emits_link: false,
        build_script_out_dir: None,
        externs: Vec::new(),
    })
}

/// 🛠️ Finds a post-link tool run among the process arguments: the real program and the arguments that belong to it. A copy of this executable named like the tool (`SEMIO_POST_LINK_<TOOL>` holds the real executable) or `<scheduler> <tool> <arguments>` both stand in front of the tool.
fn post_link_run(arguments: &[OsString]) -> Option<(OsString, Vec<OsString>)> {
    if let Some((tool, _)) = arguments.first().and_then(|own| post_link_tool(own)) {
        let real = env::var_os(format!("SEMIO_POST_LINK_{}", tool.to_ascii_uppercase().replace('-', "_")))?;
        return Some((real, arguments[1..].to_vec()));
    }
    let program = arguments.get(1).filter(|program| post_link_tool(program).is_some())?;
    Some((program.clone(), arguments[2..].to_vec()))
}

/// 📍️ Resolves a path rustc received relative to its working directory, so the broker sees the same file.
fn path_at(path: &str, cwd: Option<&Path>) -> String {
    if path.is_empty() || Path::new(path).is_absolute() { return path.to_string(); }
    cwd.map_or_else(|| path.to_owned(), |directory| directory.join(path).to_string_lossy().into_owned())
}

fn absolute(path: &str) -> String { path_at(path, env::current_dir().ok().as_deref()) }

fn unit_at(args: &[String], vars: &dyn Fn(&str) -> Option<String>, cwd: Option<&Path>) -> Option<Unit> {
    parse_unit(args, vars).map(|unit| Unit {
        source: path_at(&unit.source, cwd), out_dir: path_at(&unit.out_dir, cwd),
        externs: unit.externs.iter().map(|path| path_at(path, cwd)).collect(), ..unit
    })
}

/// 🔤️ Encodes one JSON string literal.
fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// 📨️ The canonical `AdmitRequestV1` line of a unit, `alone` when its requester already offered it to the fleet and `SEMIO_RUSTC_UNIT_ALONE` says it compiles here alone.
fn admit_request(unit: &Unit, pass: &str, pid: u32) -> String {
    admit_line(unit, pass, pid, env::var("SEMIO_RUSTC_UNIT_ALONE").is_ok_and(|value| value == "1"))
}

/// 📨️ The `AdmitRequestV1` line of a unit with the explicit `alone` flag (`AdmitRequestV1.alone` of the schema).
fn admit_line(unit: &Unit, pass: &str, pid: u32, alone: bool) -> String {
    let local_input = env::var("SEMIO_RUSTC_UNIT_LOCAL_INPUT_KEY").ok()
        .filter(|key| key.len() == 64 && key.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
    admit_line_with_input(unit, pass, pid, alone, local_input.as_deref())
}

fn admit_line_with_input(unit: &Unit, pass: &str, pid: u32, alone: bool, input: Option<&str>) -> String {
    let list = |values: &[String]| values.iter().map(|value| json_string(value)).collect::<Vec<_>>().join(",");
    let local_input = input.map(|key| format!(",\"localInputKey\":{}", json_string(key))).unwrap_or_default();
    let codegen = unit.codegen_units.map(|count| format!(",\"codegenUnits\":{count}")).unwrap_or_default();
    let lto = unit.lto.as_deref().map(|value| format!(",\"lto\":{}", json_string(value))).unwrap_or_default();
    let alone = if alone { ",\"alone\":true" } else { "" };
    format!(
        "{{\"v\":1,\"op\":\"admit\",\"pass\":{},\"pid\":{},\"crate\":{},\"package\":{},\"version\":{},\"target\":{},\"crateTypes\":[{}],\"outDir\":{},\"extraFilename\":{},\"source\":{},\"manifestDir\":{},\"primary\":{},\"emitsLink\":{},\"buildScriptOutDir\":{},\"externs\":[{}]{}{}{}{}}}\n",
        json_string(pass), pid, json_string(&unit.crate_name), json_string(&unit.package), json_string(&unit.version), json_string(&unit.target), list(&unit.crate_types),
        json_string(&unit.out_dir), json_string(&unit.extra_filename), json_string(&unit.source), json_string(&unit.manifest_dir), unit.primary, unit.emits_link,
        unit.build_script_out_dir.as_deref().map(json_string).unwrap_or_else(|| "null".to_string()), list(&unit.externs), local_input, codegen, lto, alone
    )
}

/// 📋 The exact ordinary admission that the native compiler owner expects from its wrapper.
pub(crate) struct OwnedCompilerAdmission {
    pub(crate) wrapper_pid: u32,
    pub(crate) local_input_key: String,
    pub(crate) frame: String,
}

/// 🔏 Projects an already verified compiler plan and actual wrapper PID for broker issuance.
pub(crate) fn expected_owned_compiler_admission(
    expanded: &[String], cwd: &Path, vars: &dyn Fn(&str) -> Option<String>,
    pass: &str, wrapper_pid: u32, full_input_key: &str, alone: bool,
) -> Option<OwnedCompilerAdmission> {
    if wrapper_pid == 0 || !cwd.is_absolute() || pass.is_empty() || !owned_growth::input_digest_is_exact(full_input_key) { return None; }
    let unit = unit_at(expanded, vars, Some(cwd))?;
    if unit.source.is_empty() || unit.out_dir.is_empty() { return None; }
    let frame = admit_line_with_input(&unit, pass, wrapper_pid, alone, Some(full_input_key));
    Some(OwnedCompilerAdmission { wrapper_pid, local_input_key: full_input_key.to_owned(), frame })
}

/// ⏱️ Milliseconds since the Unix epoch, the time base every driver process shares.
fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|elapsed| elapsed.as_millis() as u64).unwrap_or(0)
}

/// 📏️ Peak resident bytes and CPU milliseconds of a reaped child.
struct Usage {
    exit: i32,
    peak_rss: u64,
    user_ms: u64,
    sys_ms: u64,
}

#[cfg(unix)]
mod unix {
    /// ⏲️ `struct timeval` of the 64-bit Unix ABIs.
    #[repr(C)]
    #[derive(Default)]
    pub struct Timeval {
        pub sec: i64,
        #[cfg(target_os = "macos")]
        pub usec: i32,
        #[cfg(target_os = "macos")]
        pub pad: i32,
        #[cfg(not(target_os = "macos"))]
        pub usec: i64,
    }

    /// 📊️ `struct rusage` of the 64-bit Unix ABIs.
    #[repr(C)]
    #[derive(Default)]
    pub struct Rusage {
        pub utime: Timeval,
        pub stime: Timeval,
        pub maxrss: i64,
        pub rest: [i64; 13],
    }

    /// 🍎️ `struct rusage_info_v2` (`<libproc.h>`), read for live resident and charged bytes on macOS.
    #[cfg(target_os = "macos")]
    #[repr(C)]
    pub struct RusageInfoV2 {
        pub uuid: [u8; 16],
        pub head: [u64; 6],
        pub resident_size: u64,
        pub phys_footprint: u64,
        pub tail: [u64; 10],
    }

    unsafe extern "C" {
        pub fn wait4(pid: i32, status: *mut i32, options: i32, rusage: *mut Rusage) -> i32;
        #[cfg(target_os = "macos")]
        pub fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut RusageInfoV2) -> i32;
        #[cfg(not(target_os = "macos"))]
        pub fn sysconf(name: i32) -> i64;
    }
}

#[cfg(windows)]
mod windows {
    /// 🪟️ `PROCESS_MEMORY_COUNTERS` (`<psapi.h>`).
    #[repr(C)]
    #[derive(Default)]
    pub struct MemoryCounters {
        pub cb: u32,
        pub page_fault_count: u32,
        pub peak_working_set_size: usize,
        pub working_set_size: usize,
        pub rest: [usize; 6],
    }

    /// 🕰️ `FILETIME`, 100 ns ticks.
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct FileTime {
        pub low: u32,
        pub high: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn K32GetProcessMemoryInfo(process: isize, counters: *mut MemoryCounters, cb: u32) -> i32;
        pub fn GetProcessTimes(process: isize, creation: *mut FileTime, exit: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
        pub fn CancelSynchronousIo(thread: isize) -> i32;
        pub fn PeekNamedPipe(pipe: isize, buffer: *mut u8, size: u32, read: *mut u32, available: *mut u32, remaining: *mut u32) -> i32;
    }
}

struct ProcessMemorySample {
    resident_bytes: u64,
    charged_bytes: u64,
}

impl ProcessMemorySample {
    #[cfg(not(target_os = "macos"))]
    fn resident(bytes: u64) -> Self {
        Self { resident_bytes: bytes, charged_bytes: bytes }
    }
}

/// 💗️ Encodes one admitted compiler's running progress on the broker socket.
fn running_progress(sample: Option<ProcessMemorySample>) -> std::borrow::Cow<'static, str> {
    match sample {
        Some(sample) => std::borrow::Cow::Owned(format!(
            "{{\"v\":1,\"op\":\"rss\",\"bytes\":{},\"chargedBytes\":{}}}\n",
            sample.resident_bytes, sample.charged_bytes,
        )),
        None => std::borrow::Cow::Borrowed("{\"v\":1,\"op\":\"heartbeat\"}\n"),
    }
}

/// 🧮️ A copyable handle that reads a running child's live memory from another thread.
#[derive(Clone, Copy)]
struct ProcessProbe {
    #[cfg(unix)]
    pid: u32,
    #[cfg(windows)]
    handle: isize,
}

impl ProcessProbe {
    /// 🪝️ Captures the probe of a spawned child.
    fn of(child: &std::process::Child) -> ProcessProbe {
        #[cfg(unix)]
        {
            ProcessProbe { pid: child.id() }
        }
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            ProcessProbe { handle: child.as_raw_handle() as isize }
        }
    }

    /// 💻️ The live resident and pressure-accounted bytes, `None` when the platform refuses the query.
    fn memory(&self) -> Option<ProcessMemorySample> {
        #[cfg(target_os = "macos")]
        {
            let mut info = std::mem::MaybeUninit::<unix::RusageInfoV2>::zeroed();
            (unsafe { unix::proc_pid_rusage(self.pid as i32, 2, info.as_mut_ptr()) } == 0).then(|| {
                let info = unsafe { info.assume_init() };
                ProcessMemorySample { resident_bytes: info.resident_size, charged_bytes: info.phys_footprint }
            })
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let statm = std::fs::read_to_string(format!("/proc/{}/statm", self.pid)).ok()?;
            let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
            Some(ProcessMemorySample::resident(pages * unsafe { unix::sysconf(30) }.max(1) as u64))
        }
        #[cfg(windows)]
        {
            let mut counters = windows::MemoryCounters { cb: std::mem::size_of::<windows::MemoryCounters>() as u32, ..Default::default() };
            (unsafe { windows::K32GetProcessMemoryInfo(self.handle, &mut counters, counters.cb) } != 0).then_some(ProcessMemorySample::resident(counters.working_set_size as u64))
        }
    }
}

/// ⚰️ Reaps a child and reads its exit status, peak resident bytes and CPU time.
fn reap(child: &mut std::process::Child) -> Usage {
    #[cfg(unix)]
    {
        let (mut status, mut usage) = (0i32, unix::Rusage::default());
        while unsafe { unix::wait4(child.id() as i32, &mut status, 0, &mut usage) } < 0 {
            if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted { return Usage { exit: 1, peak_rss: 0, user_ms: 0, sys_ms: 0 }; }
        }
        let signal = status & 0x7f;
        let exit = if signal == 0 { (status >> 8) & 0xff } else { 128 + signal };
        let scale = if cfg!(target_os = "macos") { 1 } else { 1024 };
        let millis = |time: &unix::Timeval| (time.sec as u64) * 1000 + (time.usec as u64) / 1000;
        Usage { exit, peak_rss: usage.maxrss.max(0) as u64 * scale, user_ms: millis(&usage.utime), sys_ms: millis(&usage.stime) }
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        let exit = child.wait().ok().and_then(|status| status.code()).unwrap_or(1);
        let handle = child.as_raw_handle() as isize;
        let mut counters = windows::MemoryCounters { cb: std::mem::size_of::<windows::MemoryCounters>() as u32, ..Default::default() };
        unsafe { windows::K32GetProcessMemoryInfo(handle, &mut counters, counters.cb) };
        let (mut creation, mut ended, mut kernel, mut user) = Default::default();
        unsafe { windows::GetProcessTimes(handle, &mut creation, &mut ended, &mut kernel, &mut user) };
        let millis = |time: windows::FileTime| (((time.high as u64) << 32) | time.low as u64) / 10_000;
        Usage { exit, peak_rss: counters.peak_working_set_size as u64, user_ms: millis(user), sys_ms: millis(kernel) }
    }
}

/// 🚦️ Windows reports every server pipe instance as taken between two accepts as ERROR_PIPE_BUSY (231).
#[cfg(any(windows, test))]
fn pipe_busy(error: &std::io::Error) -> bool {
    error.raw_os_error() == Some(231)
}

#[cfg(windows)]
const PIPE_BUSY_ATTEMPTS: u32 = 600;
#[cfg(windows)]
const PIPE_BUSY_DELAY: Duration = Duration::from_millis(50);

/// 🔁️ Runs `open` again after `delay` while `retryable` holds, at most `attempts` times.
#[cfg(any(windows, test))]
fn retry_while<T>(mut open: impl FnMut() -> std::io::Result<T>, retryable: impl Fn(&std::io::Error) -> bool, attempts: u32, delay: Duration) -> std::io::Result<T> {
    let mut left = attempts;
    loop {
        match open() {
            Err(error) if left > 1 && retryable(&error) => {
                left -= 1;
                std::thread::sleep(delay);
            }
            other => return other,
        }
    }
}

/// 🛑️ How often and how long a dropped connection tries to cancel its reader thread (`cancel_reader`).
#[cfg(any(windows, test))]
const READER_CANCEL_ATTEMPTS: u32 = 50;
#[cfg(any(windows, test))]
const READER_CANCEL_PAUSE: Duration = Duration::from_millis(20);

/// 🛑️ Ends a thread that sits in a blocking read: closing a named pipe does not wake a synchronous read on Windows, so `cancel` (`CancelSynchronousIo`) is asked again and again until the thread has finished, because a cancel that arrives before the thread entered the read finds nothing to cancel. `true` when the thread finished within the attempts; the thread has to look at its own stop flag between reads.
/// @see ./🧪️tests/⌛️deadlines/🟦️.ts
#[cfg(any(windows, test))]
fn cancel_reader(finished: impl Fn() -> bool, mut cancel: impl FnMut(), attempts: u32, pause: Duration) -> bool {
    for _ in 0..attempts {
        if finished() { return true; }
        cancel();
        std::thread::sleep(pause);
    }
    finished()
}

#[cfg(unix)]
type BrokerStream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type BrokerStream = std::fs::File;

/// 🔗️ A line-oriented connection to the driver's broker: a Unix socket, or a named pipe on Windows.
struct Broker {
    writer: Mutex<BrokerStream>,
    lines: Mutex<std::sync::mpsc::Receiver<std::io::Result<String>>>,
    closing: Arc<AtomicBool>,
    lost: Arc<AtomicBool>,
    #[cfg(unix)]
    closer: std::os::unix::net::UnixStream,
    #[cfg(windows)]
    reader: std::thread::JoinHandle<()>,
}

/// 🔇️ How long the broker may stay silent (no verdict and no queue heartbeat) before the request is dropped and sent again; equals `Policy.bounds.silenceMilliseconds` of the admission schema.
const ADMISSION_SILENCE: Duration = Duration::from_millis(180_000);
/// 🔁️ How many times one admission request is sent in total (a broker that restarted answers the second one); equals `Policy.bounds.attempts`.
const ADMISSION_ATTEMPTS: u32 = 5;
/// ⏱️ How long a wrapper waits in the broker queue while another build can wait for the unit locks of its Cargo before it exits `EX_TEMPFAIL`; equals `Policy.bounds.tempfailMilliseconds`.
/// @see ./🧬️schema/🔣️.json
const ADMISSION_TEMPFAIL: Duration = Duration::from_millis(120_000);
/// 🏷️ The mark of such an exit on standard error; equals `Policy.bounds.tempfailTag`, `repo cargo` runs the invocation again when it sees it.
const TEMPFAIL_TAG: &str = "[admission-tempfail] ";
const BROKER_ENVIRONMENT: &str = "SEMIO_BUILD_BROKER";
const PASS_ENVIRONMENT: &str = "SEMIO_BUILD_PASS";
const NATIVE_WRAPPER_ENVIRONMENT: &str = "SEMIO_CARGO_WRAPPER";
const INCOMPLETE_BINDING: u8 = 2;

impl Broker {
    /// 🔌️ Sends the admission request. Unix keeps an EOF reader after admission, while Windows releases its synchronous reader before reporting RSS.
    fn connect(endpoint: &Path, request: &str) -> std::io::Result<Broker> {
        Self::connect_with_replies(endpoint, request, Vec::new())
    }

    fn connect_with_replies(endpoint: &Path, request: &str, owned_replies: Vec<String>) -> std::io::Result<Broker> {
        #[cfg(unix)]
        let mut stream = std::os::unix::net::UnixStream::connect(endpoint)?;
        #[cfg(windows)]
        let mut stream = retry_while(|| std::fs::OpenOptions::new().read(true).write(true).open(endpoint), pipe_busy, PIPE_BUSY_ATTEMPTS, PIPE_BUSY_DELAY)?;
        stream.write_all(request.as_bytes())?;
        stream.flush()?;
        let reader = stream.try_clone()?;
        #[cfg(unix)]
        let closer = stream.try_clone()?;
        let (sender, lines) = std::sync::mpsc::channel();
        let closing = Arc::new(AtomicBool::new(false));
        let lost = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&closing);
        #[cfg(unix)]
        let observed_loss = Arc::clone(&lost);
        let thread = std::thread::spawn(move || {
            let mut reader = BufReader::new(reader);
            loop {
                if stop.load(Ordering::Acquire) { break; }
                let mut line = String::new();
                let read = if owned_replies.is_empty() {
                    reader.read_line(&mut line)
                } else {
                    use std::io::Read;
                    (&mut reader).take(513).read_line(&mut line)
                };
                let item = match read {
                    Ok(0) => Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "broker closed")),
                    Ok(_) if !owned_replies.is_empty() && (line.len() > 512 || !line.ends_with('\n')) => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid owned broker frame")),
                    Ok(_) => Ok(line),
                    Err(error) => Err(error),
                };
                let control = item.as_ref().is_ok_and(|line| owned_replies.iter().any(|reply| line.trim_end() == reply));
                let verdict = item.as_ref().ok().and_then(|line| decode_verdict(line.trim_end()).ok());
                if sender.send(item).is_err() { break; }
                if control || verdict == Some(false) { continue; }
                #[cfg(unix)]
                if verdict == Some(true) {
                    use std::io::Read;
                    let _ = reader.read_exact(&mut [0u8]);
                    if !stop.load(Ordering::Acquire) { observed_loss.store(true, Ordering::Release); }
                }
                break;
            }
        });
        #[cfg(unix)]
        drop(thread);
        Ok(Broker { writer: Mutex::new(stream), lines: Mutex::new(lines), closing, lost, #[cfg(unix)] closer, #[cfg(windows)] reader: thread })
    }

    /// 📤️ Sends one protocol line.
    fn send(&self, line: &str) -> std::io::Result<()> {
        let mut writer = self.writer.lock().map_err(|_| std::io::Error::other("broker writer poisoned"))?;
        let result = writer.write_all(line.as_bytes()).and_then(|()| writer.flush());
        if result.is_err() { self.lost.store(true, Ordering::Release); }
        result
    }

    /// 🔍️ Checks the admitted pipe in the same writer lane after its verdict reader has returned.
    #[cfg(windows)]
    fn observe_pipe(&self) {
        use std::{os::windows::io::AsRawHandle, ptr::null_mut};
        let Ok(writer) = self.writer.lock() else {
            self.lost.store(true, Ordering::Release);
            return;
        };
        let open = unsafe { windows::PeekNamedPipe(writer.as_raw_handle() as isize, null_mut(), 0, null_mut(), null_mut(), null_mut()) };
        if open == 0 { self.lost.store(true, Ordering::Release); }
    }

    /// 📥️ Waits for the next verdict; `true` once admitted. A broker that sends no line for `silence` is reported as `TimedOut`.
    fn verdict(&self, silence: Duration) -> std::io::Result<bool> {
        decode_verdict(self.next_line(silence)?.trim_end())
    }

    fn next_line(&self, silence: Duration) -> std::io::Result<String> {
        let lines = self.lines.lock().map_err(|_| std::io::Error::other("broker reader poisoned"))?;
        match lines.recv_timeout(silence) {
            Ok(line) => line,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(std::io::Error::new(std::io::ErrorKind::TimedOut, format!("broker silent for {silence:?}"))),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "broker closed")),
        }
    }
}

impl Drop for Broker {
    /// 🔌️ Closes the socket so the broker forgets this request and the reader thread ends; on Windows the reader is cancelled out of its blocking read first, because the pipe handle stays open while a thread reads it.
    fn drop(&mut self) {
        self.closing.store(true, Ordering::Release);
        #[cfg(unix)]
        let _ = self.closer.shutdown(std::net::Shutdown::Both);
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            let handle = self.reader.as_raw_handle() as isize;
            cancel_reader(|| self.reader.is_finished(), || { unsafe { windows::CancelSynchronousIo(handle) }; }, READER_CANCEL_ATTEMPTS, READER_CANCEL_PAUSE);
        }
    }
}

/// 🔁️ The exit status of a unit the broker refused beyond its parent memory grant (`EX_TEMPFAIL`): the caller offloads the unit to the fleet or queues it again until the grant has grown, it never fails the build.
/// @see ../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts
const PARENT_MEMORY_EXIT: u8 = 75;
const PARENT_MEMORY_TAG: &str = "[parent-memory] ";

/// 🛑️ The exit status of a unit whose parent memory grant is smaller than the unit and cannot grow (`EX_CONFIG`): no retry, fleet offload or queue round can admit it, so the caller reports it as final and never waits for the queue budget.
/// @see ./🧬️schema/🔣️.json (`RefusalV1.retryable`)
const PARENT_MEMORY_FINAL_EXIT: u8 = 78;
const PARENT_MEMORY_FINAL_TAG: &str = "[parent-memory-final] ";

/// 🚦️ The exit status of a failed admission message: the final parent-memory refusal first, then the retryable one, else a plain failure.
fn exit_status(message: &str) -> u8 {
    if message.contains(PARENT_MEMORY_FINAL_TAG) { PARENT_MEMORY_FINAL_EXIT } else if message.contains(PARENT_MEMORY_TAG) || message.contains(TEMPFAIL_TAG) { PARENT_MEMORY_EXIT } else { 1 }
}

/// 🧾️ Interprets a queue reply or a terminal refusal from the owning compiler broker.
fn decode_verdict(line: &str) -> std::io::Result<bool> {
    match line {
        r#"{"v":1,"op":"verdict","admitted":true}"# => return Ok(true),
        r#"{"v":1,"op":"verdict","admitted":false}"# => return Ok(false),
        _ => {}
    }
    if let Some((reason, value)) = line.strip_prefix(r#"{"v":1,"op":"refused","reason":""#).and_then(|wire| wire.strip_suffix('}')).and_then(|wire| wire.split_once(r#"","predictedBytes":"#)) {
        let (value, retryable) = value.strip_suffix(r#","retryable":false"#).map_or((value, true), |rest| (rest, false));
        if let Some((predicted, allowance)) = value.split_once(r#","allowanceBytes":"#).and_then(|(peak, limit)| Some((peak.parse::<u64>().ok()?, limit.parse::<u64>().ok()?))) {
            let mib = 1 << 20;
            let message = match reason {
                "physical-memory" => Some(format!("compiler needs an estimated {} MiB but measured physical headroom is {} MiB or the host is under pressure; retry when memory pressure subsides / Der Compiler benötigt geschätzt {} MiB, der gemessene physische Spielraum beträgt {} MiB oder der Host steht unter Druck; bei geringerem Speicherdruck erneut versuchen", predicted.div_ceil(mib), allowance / mib, predicted.div_ceil(mib), allowance / mib)),
                "parent-memory" if !retryable => Some(format!("{PARENT_MEMORY_FINAL_TAG}NOT RETRYABLE: compiler needs an estimated {} MiB but its parent memory grant allows {} MiB and cannot grow; no retry can admit it, start the build with a grant of at least {} MiB, use a fleet worker, or carve the unit smaller / NICHT WIEDERHOLBAR: Der Compiler benötigt geschätzt {} MiB, die übergeordnete Speicherzuteilung erlaubt {} MiB und kann nicht wachsen; keine Wiederholung kann ihn zulassen, den Build mit mindestens {} MiB Zuteilung starten, einen Flotten-Worker verwenden oder die Einheit kleiner schneiden", predicted.div_ceil(mib), allowance / mib, predicted.div_ceil(mib), predicted.div_ceil(mib), allowance / mib, predicted.div_ceil(mib))),
                "parent-memory" => Some(format!("{PARENT_MEMORY_TAG}compiler needs an estimated {} MiB but its parent memory grant allows {} MiB; retry with a larger active grant, a fleet worker, or a smaller compiler unit / Der Compiler benötigt geschätzt {} MiB, die übergeordnete Speicherzuteilung erlaubt {} MiB; mit größerer aktiver Zuteilung, einem Flotten-Worker oder einer kleineren Compiler-Einheit erneut versuchen", predicted.div_ceil(mib), allowance / mib, predicted.div_ceil(mib), allowance / mib)),
                "beyond-host" => Some(format!("compiler needs an estimated {} MiB but this host can hold at most {} MiB beside its reserves; the unit belongs to a larger machine of the fleet and is queued there, never compiled here / Der Compiler benötigt geschätzt {} MiB, dieser Host kann neben seinen Reserven höchstens {} MiB halten; die Einheit gehört auf eine größere Maschine der Flotte, wird dort eingereiht und hier nie kompiliert", predicted.div_ceil(mib), allowance / mib, predicted.div_ceil(mib), allowance / mib)),
                "no-host-fits" => Some(format!("compiler needs an estimated {} MiB but the largest host of the fleet can hold at most {} MiB; no machine can run this unit / Der Compiler benötigt geschätzt {} MiB, der größte Host der Flotte kann höchstens {} MiB halten; keine Maschine kann diese Einheit ausführen", predicted.div_ceil(mib), allowance / mib, predicted.div_ceil(mib), allowance / mib)),
                "fleet-placement" => Some("fleet-only pass refused local compilation; use a fleet worker or requeue under an eligible local grant / Der Flottenlauf verweigert lokale Kompilierung; Flotten-Worker verwenden oder mit passender lokaler Zuteilung erneut einreihen".to_string()),
                _ => None,
            };
            if let Some(message) = message { return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, message)); }
        }
    }
    Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("unexpected broker line: {line}")))
}

/// 🧵️ Bounds rustc's parallel front end to the cores the run was admitted: Cargo's `-Z threads=0` means every core of the host whatever the admission granted, and each extra front-end thread keeps its own arenas (measured on one 2.7 MB crate: 1 thread 2.9 GB peak, 4 threads 5.4 GB, 10 threads 5.2 GB). `tokens` is the admitted parallelism; a thread count of 0 becomes `tokens`, a larger one is capped to it, a smaller one stays. The rewrite happens only here, at the process that starts rustc, so Cargo's fingerprints and the unit cache keys still see the authored flag.
/// @see ./🧪️tests/🧵️frontend-threads/🟦️.ts
fn bounded_threads(args: &[OsString], tokens: Option<usize>) -> Vec<OsString> {
    let Some(tokens) = tokens.filter(|count| *count >= 1) else { return args.to_vec() };
    let bound = |value: &str| -> Option<String> {
        let count: usize = value.parse().ok()?;
        (count == 0 || count > tokens).then(|| tokens.to_string())
    };
    let mut result = Vec::with_capacity(args.len());
    let mut index = 0;
    while index < args.len() {
        let text = args[index].to_str();
        if text == Some("-Z") {
            if let Some(value) = args.get(index + 1).and_then(|value| value.to_str()).and_then(|value| value.strip_prefix("threads=")) {
                result.push(args[index].clone());
                result.push(OsString::from(bound(value).map_or_else(|| format!("threads={value}"), |bounded| format!("threads={bounded}"))));
                index += 2;
                continue;
            }
        } else if let Some(value) = text.and_then(|text| text.strip_prefix("-Zthreads=")) {
            result.push(OsString::from(bound(value).map_or_else(|| format!("-Zthreads={value}"), |bounded| format!("-Zthreads={bounded}"))));
            index += 1;
            continue;
        }
        result.push(args[index].clone());
        index += 1;
    }
    result
}

/// 🗂️ Creates a fresh bounded response file, skipping names a reused process id or a killed run left behind.
/// @see ./🧪️tests/🧵️frontend-threads/🟦️.ts
fn bounded_response_file() -> Result<(std::path::PathBuf, std::fs::File), String> {
    static NEXT_COPY: AtomicUsize = AtomicUsize::new(0);
    for _ in 0..BOUNDED_RESPONSE_ATTEMPTS {
        let copy = std::env::temp_dir().join(format!("semio-threads-{}-{}.rsp", std::process::id(), NEXT_COPY.fetch_add(1, Ordering::Relaxed)));
        if copy.as_os_str().to_string_lossy().encode_utf16().count() > 256 { return Err("bounded response path exceeds 256 characters".to_string()) }
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&copy) {
            Ok(file) => return Ok((copy, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("cannot create bounded response file: {error}")),
        }
    }
    Err(format!("cannot create bounded response file: {BOUNDED_RESPONSE_ATTEMPTS} names already exist"))
}

/// 🔢️ How many successive response file names one copy tries before it refuses.
const BOUNDED_RESPONSE_ATTEMPTS: usize = 1024;

/// 📎️ Applies the front-end bound across direct and response-file arguments and retains owned copies until rustc ends.
/// @see ./🧪️tests/🧵️frontend-threads/🟦️.ts
fn bounded_argfiles(args: &[OsString], tokens: Option<usize>) -> Result<(Vec<OsString>, Vec<std::path::PathBuf>), String> {
    let mut copies = Vec::new();
    if tokens.filter(|count| *count >= 1).is_none() { return Ok((args.to_vec(), copies)) }
    let mut previous_z = false;
    let mut bound = |arg: &OsString| {
        let pair = if previous_z { vec![OsString::from("-Z"), arg.clone()] } else { vec![arg.clone()] };
        previous_z = arg == "-Z";
        bounded_threads(&pair, tokens).pop().unwrap()
    };
    let result = args.iter().map(|arg| {
        let Some(path) = arg.to_str().and_then(|text| text.strip_prefix('@')) else { return Ok(bound(arg)) };
        let text = std::fs::read_to_string(path).map_err(|error| format!("cannot read compiler response file: {error}"))?;
        let lines: Vec<OsString> = text.lines().map(OsString::from).collect();
        let bounded: Vec<OsString> = lines.iter().map(&mut bound).collect();
        if bounded == lines { return Ok(arg.clone()) }
        let body = bounded.iter().map(|line| line.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n");
        let (copy, mut file) = bounded_response_file()?;
        copies.push(copy.clone());
        file.write_all(body.as_bytes()).map_err(|error| format!("cannot write bounded response file: {error}"))?;
        let mut argument = OsString::from("@"); argument.push(copy.as_os_str()); Ok(argument)
    }).collect::<Result<Vec<_>, String>>();
    match result { Ok(result) => Ok((result, copies)), Err(error) => { for copy in copies { let _ = std::fs::remove_file(copy); } Err(error) } }
}

/// 🧵️ Reads the compiler mode from direct arguments and response files before spending the run's parallelism. The third value tells that the link of a wasm final must run on one `wasm-ld` thread: lld threads every section pass by default, and a final that links its whole dependency closure measured 4.8 GiB at 6.6 CPUs against 2.0-3.0 GiB at one.
/// 🧵️ The crates compiled with one front-end thread and no parallel back end on every target: the actor input decoder and wire, and the three Energy model crates whose derive-heavy enum and `DocumentStoreOwners` instantiation keep every front-end thread's arenas (peaks of 8 to 10 GiB wide on a 16 GB host).
/// @see ./🧪️tests/🧵️frontend-threads/🟦️.ts
const SERIAL_CRATES: [&str; 5] = ["semio_plugin_actor_input_decoder", "semio_plugin_actor_input_wire", "semio_s_artifact_energy_model_snapshot", "semio_s_artifact_energy_model_mutations", "semio_s_artifact_energy_model_initialization"];

/// The actor input decoder and wire crates are compiled serially on every target (one front-end thread, no parallel back end): the WASI decoder measured 1,173 MiB serial against 2,280 MiB wide, and the host decoder and wire peaked at 1,836 and 1,749 MiB under the admitted parallelism (warden alarms of 2026-11-27, which the front-end thread count alone does not change: shared units already run one front-end thread).
fn compiler_parallelism(args: &[OsString], tokens: Option<usize>) -> Result<(usize, bool, bool), String> {
    let mut expects_type = false;
    let mut expects_crate = false;
    let mut expects_target = false;
    let mut final_component = false;
    let mut actor_input = false;
    let mut wasm = false;
    let mut nightly = false;
    let mut inspect = |argument: &str| {
        let types = argument.strip_prefix("--crate-type=").or_else(|| expects_type.then_some(argument));
        let name = argument.strip_prefix("--crate-name=").or_else(|| expects_crate.then_some(argument));
        let target = argument.strip_prefix("--target=").or_else(|| expects_target.then_some(argument));
        final_component |= types.is_some_and(|types| types.split(',').any(|kind| kind == "cdylib"));
        actor_input |= name.is_some_and(|name| SERIAL_CRATES.contains(&name));
        wasm |= target.is_some_and(|target| target.starts_with("wasm32-"));
        expects_type = argument == "--crate-type";
        expects_crate = argument == "--crate-name";
        expects_target = argument == "--target";
        nightly |= argument.starts_with("-Z");
    };
    for argument in args {
        let Some(text) = argument.to_str() else { inspect(""); continue };
        if let Some(path) = text.strip_prefix('@') {
            let file = std::fs::File::open(path).map_err(|error| format!("cannot read compiler response file: {error}"))?;
            for line in BufReader::new(file).lines() {
                inspect(&line.map_err(|error| format!("cannot read compiler response file: {error}"))?);
            }
        } else {
            inspect(text);
        }
    }
    let grant = tokens.filter(|count| *count > 0);
    let serial_unit = final_component || actor_input;
    let workers = if serial_unit { 1 } else { grant.unwrap_or(1) };
    Ok((workers, grant == Some(1) || (serial_unit && (nightly || grant.is_some())), final_component && wasm))
}

/// 🎟️ The admitted parallelism of this run, from the variable the launcher sets for every child of its jobserver.
fn admitted_tokens() -> Option<usize> {
    env::var("SEMIO_COMPILER_PARALLELISM").ok().and_then(|value| value.parse().ok())
}

/// 🏁️ Converts a rustc exit status into this process's exit code.
fn exit_code(code: i32) -> ExitCode {
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

/// 🚪️ Runs rustc unchanged and waits for it, so the caller can remove what it created for the run.
fn waited(rustc: &OsString, args: &[OsString]) -> ExitCode {
    match Command::new(rustc).args(args).status() {
        Ok(status) => exit_code(status.code().unwrap_or(1)),
        Err(error) => { eprintln!("semio-build-scheduler: cannot run {}: {error}", rustc.to_string_lossy()); ExitCode::from(127) }
    }
}

/// 🚪️ Runs rustc unchanged, replacing this process where the platform allows it and nothing was created for the run (`waits`).
fn passthrough(rustc: &OsString, args: &[OsString], waits: bool) -> ExitCode {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        if waits { return waited(rustc, args) }
        let error = Command::new(rustc).args(args).exec();
        eprintln!("semio-build-scheduler: cannot run {}: {error}", rustc.to_string_lossy());
        ExitCode::from(127)
    }
    #[cfg(windows)]
    {
        let _ = waits;
        waited(rustc, args)
    }
}

/// 🔁️ Whether an admission fault means the broker is gone, restarting or silent (the request is sent again) rather than answering with a refusal.
fn transient_admission(error: &std::io::Error) -> bool {
    #[cfg(windows)]
    if pipe_busy(error) { return true; }
    use std::io::ErrorKind::*;
    matches!(error.kind(), TimedOut | UnexpectedEof | ConnectionReset | ConnectionRefused | ConnectionAborted | BrokenPipe | NotFound)
}

/// 🔁️ Runs one admission attempt after another while the broker is unreachable or silent, at most `attempts` times; a refusal or a malformed line ends at once.
/// @see ./🧪️tests/⌛️deadlines/🟦️.ts
fn admit_with_retries<T>(mut attempt: impl FnMut() -> std::io::Result<T>, attempts: u32, pause: impl Fn(u32) -> Duration) -> std::io::Result<T> {
    let mut number = 1;
    loop {
        match attempt() {
            Err(error) if number < attempts && transient_admission(&error) => {
                std::thread::sleep(pause(number));
                number += 1;
            }
            other => return other,
        }
    }
}

/// ⏳️ Waits for the broker's admission while KEEPING the jobserver token Cargo gave this job. The token is never written back: Cargo's helper
/// thread reads every freed token to start or park for another unit, so a unit that handed its token back could not reacquire it while the
/// units that took it wait for admission in turn (no rustc running, fifo empty). Holding it cannot starve admission: a broker with nothing
/// running can admit a waiter within its parent grant, or refuse the job without starting rustc.
fn await_admission(mut verdict: impl FnMut() -> std::io::Result<bool>, bound: Duration, shared: bool, mut elapsed: impl FnMut() -> Duration, mut notice: impl FnMut(&str)) -> std::io::Result<()> {
    let mut due = bound;
    while !verdict()? {
        let waited = elapsed();
        if waited < due { continue; }
        if shared { return Err(queue_tempfail(bound, None)); }
        notice(&kept_waiting(waited.as_secs()));
        due = waited + bound;
    }
    Ok(())
}

fn kept_waiting(seconds: u64) -> String {
    format!("waited {seconds} s in the compiler queue; this build is alone in its lane and no other build waits for its unit locks, so it keeps waiting / {seconds} s in der Compiler-Warteschlange gewartet; dieser Build ist allein in seiner Lane und kein anderer wartet auf seine Einheiten-Sperren, er wartet weiter")
}

/// 🔐️ Whether another build can wait for the unit locks of this one: every build but one whose build directory is the pooled lane it claimed; equals `Policy.unitLocks`.
/// @see ./🧪️tests/🔐️unit-locks/🔣️.json
fn unit_locks_shared(variable: impl Fn(&str) -> Option<std::ffi::OsString>) -> bool {
    let set = |name: &str| variable(name).filter(|value| !value.is_empty());
    let (Some(root), Some(lane), Some(build)) = (set("SEMIO_UNIT_CACHE_ROOT"), set("SEMIO_UNIT_CACHE_LANE"), set("CARGO_BUILD_BUILD_DIR")) else { return true };
    Path::new(&build) != Path::new(&root).join("l").join(lane)
}

fn queue_tempfail(bound: Duration, owned: Option<&str>) -> std::io::Error {
    let owned = owned.map_or(String::new(), |proof| format!("{proof} "));
    std::io::Error::new(std::io::ErrorKind::PermissionDenied, format!("{TEMPFAIL_TAG}{owned}waited {} s in the compiler queue while Cargo holds its unit locks; Cargo ends to free them and `repo cargo` runs the build again, finished units are kept / {} s in der Compiler-Warteschlange gewartet, während Cargo seine Einheiten-Sperren hält; Cargo endet, um sie freizugeben, und `repo cargo` startet den Build erneut, fertige Einheiten bleiben erhalten", bound.as_secs(), bound.as_secs()))
}

fn owned_line(
    broker: &Broker, deadline: Instant, cancelled: &impl Fn() -> bool,
) -> std::io::Result<Option<String>> {
    loop {
        if cancelled() { return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "owned broker admission cancelled")); }
        let wait = deadline.saturating_duration_since(Instant::now());
        if wait.is_zero() { return Ok(None); }
        match broker.next_line(wait.min(Duration::from_millis(25))) {
            Ok(line) => return Ok(Some(line)),
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {}
            Err(error) => return Err(error),
        }
    }
}

#[derive(Clone, Copy)]
struct OwnedDeadlines {
    attach: Duration,
    admission: Duration,
    detach: Duration,
}

const OWNED_DEADLINES: OwnedDeadlines = OwnedDeadlines {
    attach: Duration::from_secs(5), admission: ADMISSION_TEMPFAIL, detach: Duration::from_secs(1),
};

fn admit_owned(
    endpoint: &Path, request: &str, capacity: &owned_growth::Capability, cancelled: impl Fn() -> bool,
    deadlines: OwnedDeadlines,
) -> std::io::Result<Broker> {
    let mut client = owned_growth::Client::new(capacity);
    if cancelled() { return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "owned broker admission cancelled")); }
    let broker = Broker::connect_with_replies(endpoint, &(capacity.frame("growth-attach") + "\n"),
        ["growth-attached", "growth-pending", "growth-detached"].map(|op| capacity.frame(op)).into())?;
    let attached = owned_line(&broker, Instant::now()+deadlines.attach, &cancelled)?;
    if let Some(refusal) = attached.as_deref().and_then(|line| owned_growth::refusal(line.trim_end())) { return Err(refusal); }
    if !attached.is_some_and(|line| client.attached(line.trim_end())) {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "owned broker attach was not acknowledged"));
    }
    if cancelled() { return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "owned broker admission cancelled")); }
    broker.send(request)?;
    let deadline = Instant::now() + deadlines.admission;
    let mut observed_queue = false;
    while let Some(line) = owned_line(&broker, deadline, &cancelled)? {
        let line = line.trim_end();
        if cancelled() { return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "owned broker admission cancelled")); }
        observed_queue = true;
        if client.growth_pending(line) { continue; }
        if let Some(refusal) = owned_growth::refusal(line) { return Err(refusal); }
        if decode_verdict(line)? { return Ok(broker); }
        client.ordinary_queue();
    }
    if cancelled() { return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "owned broker admission cancelled")); }
    if let Some(frame) = client.detach_at_capacity_timeout(true, false) {
        let acknowledged = if broker.send(&(frame + "\n")).is_ok() {
            match owned_line(&broker, Instant::now()+deadlines.detach, &cancelled) {
                Ok(Some(line)) => {
                    let line = line.trim_end();
                    if let Some(refusal) = owned_growth::refusal(line) { return Err(refusal); }
                    client.detached(line)
                },
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => return Err(error),
                _ => false,
            }
        } else { false };
        if cancelled() { return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "owned broker admission cancelled")); }
        let proof = acknowledged.then(|| capacity.proof());
        return Err(queue_tempfail(deadlines.admission, proof.as_deref()));
    }
    if observed_queue { return Err(queue_tempfail(deadlines.admission, None)); }
    Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "owned broker returned no admission verdict"))
}

/// 🔌️ The typed notice (English, then German) of a scheduler that could not reach its broker in `ADMISSION_ATTEMPTS` tries; a refusal (`PermissionDenied`) is no unreachable broker and is reported as the broker's own bilingual answer, never as a number of attempts. A refused or missing endpoint is a broker that ended or stopped accepting: the broker replaces its listener within its check interval (`Policy.bounds.listenerCheckMilliseconds`), which the pauses of `admit_with_retries` outlast, so a refusal that persists means the build that owned the endpoint is gone.
/// @see ./🧬️schema/🔣️.json (`Policy.bounds`)
fn unreachable_broker(crate_name: &str, target: &str, endpoint: &Path, error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::PermissionDenied { return format!("{crate_name} ({target}): compiler broker refused admission: {error}"); }
    let endpoint = endpoint.display();
    let gone = matches!(error.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound);
    let (en, de) = if gone { ("the broker does not accept connections (its build may have ended; rerun the build)", "der Broker nimmt keine Verbindungen an (sein Build ist womöglich beendet; den Build erneut starten)") } else { ("the broker did not answer", "der Broker antwortete nicht") };
    format!("{crate_name} ({target}): compiler broker admission failed at {endpoint} after up to {ADMISSION_ATTEMPTS} attempts: {error}; {en} / Zulassung beim Compiler-Broker unter {endpoint} nach bis zu {ADMISSION_ATTEMPTS} Versuchen gescheitert: {error}; {de}")
}

#[cfg(unix)]
mod terminal {
    use super::{Stop, AtomicUsize, Ordering};
    use std::io;

    const SIGNALS: [i32; 2] = [2, 15];
    static STOP: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" { fn signal(number: i32, handler: usize) -> usize; }

    extern "C" fn interrupt(number: i32) {
        let _ = STOP.compare_exchange(0, number as usize, Ordering::Relaxed, Ordering::Relaxed);
    }

    pub struct Guard([usize; 2]);

    impl Guard {
        pub fn new() -> io::Result<Self> {
            STOP.store(0, Ordering::Relaxed);
            let mut guard = Self([usize::MAX; 2]);
            for (index, number) in SIGNALS.into_iter().enumerate() {
                let previous = unsafe { signal(number, interrupt as *const () as usize) };
                if previous == usize::MAX { return Err(io::Error::last_os_error()); }
                guard.0[index] = previous;
            }
            Ok(guard)
        }

        pub fn stop(&self) -> Option<Stop> {
            match STOP.load(Ordering::Relaxed) {
                2 => Some(Stop::Interrupt),
                15 => Some(Stop::Terminate),
                _ => None,
            }
        }
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            for (number, old) in SIGNALS.into_iter().zip(self.0) {
                if old != usize::MAX { unsafe { signal(number, old); } }
            }
        }
    }
}

#[cfg(windows)]
mod terminal {
    use super::{Stop, windows_child::ConsoleInterruptGuard};
    use std::io;

    pub struct Guard(ConsoleInterruptGuard);

    impl Guard {
        pub fn new() -> io::Result<Self> {
            ConsoleInterruptGuard::new().map(Self).ok_or_else(io::Error::last_os_error)
        }

        pub fn stop(&self) -> Option<Stop> {
            self.0.interrupted().then_some(Stop::Interrupt)
        }
    }
}

/// 🗂️ Owns the retirement of a single compiler attempt's objects and responses.
struct CompilerIntermediates(std::path::PathBuf);

impl Drop for CompilerIntermediates {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

impl CompilerIntermediates {
    fn create(out: &Path, stem: &str) -> Result<Self, String> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        for _ in 0..BOUNDED_RESPONSE_ATTEMPTS {
            let directory = out.join(format!("sl-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            if directory.join(format!("{stem}.rlink")).to_string_lossy().encode_utf16().count() > 256 {
                return Err("split compiler path exceeds 256 characters".to_owned());
            }
            match std::fs::create_dir(&directory) {
                Ok(()) => return Ok(Self(directory)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(format!("cannot own split compiler output: {error}")),
            }
        }
        Err("cannot allocate split compiler output".to_owned())
    }

    fn arguments(&self, phase: &str, arguments: Vec<String>, response: bool) -> Result<Vec<OsString>, String> {
        if !response { return Ok(arguments.into_iter().map(OsString::from).collect()); }
        let path = self.0.join(phase);
        std::fs::write(&path, arguments.join("\n")).map_err(|error| format!("cannot write split compiler arguments: {error}"))?;
        Ok(vec![OsString::from(format!("@{}", path.display()))])
    }
}

/// 🧩️ Compiles and links the high-memory Remodel WASI final as two separately reaped children.
struct SplitWasiLink {
    _intermediates: CompilerIntermediates,
    codegen: Vec<OsString>,
    link: Vec<OsString>,
    rlink: std::path::PathBuf,
}

impl SplitWasiLink {
    fn positions(unit: &Unit, text: &[String]) -> Option<(usize, usize, usize)> {
        let (mut source, mut out_dir, mut emit) = (None, None, None);
        let mut index = 0;
        while let Some(argument) = text.get(index) {
            let (flag, inline) = argument.split_once('=').filter(|(flag, _)| flag.starts_with("--")).map_or((argument.as_str(), None), |(flag, value)| (flag, Some(value)));
            let separate = inline.is_none() && VALUED.contains(&flag);
            let value = inline.or_else(|| separate.then(|| text.get(index + 1).map(String::as_str)).flatten());
            match (flag, value) {
                ("--out-dir", Some(_)) if out_dir.is_none() => out_dir = Some(index),
                ("--emit", Some("dep-info,link")) if emit.is_none() => emit = Some(index),
                ("--emit" | "--out-dir" | "--", _) => return None,
                ("-Z", Some(value)) if ["no-link", "link-only", "temps-dir"].contains(&value.split('=').next().unwrap_or("")) => return None,
                _ if ["-o", "@", "-Zno-link", "-Zlink-only", "-Ztemps-dir"].iter().any(|prefix| flag.starts_with(prefix)) => return None,
                (_, None) if !flag.starts_with('-') && flag.ends_with(".rs") => {
                    if absolute(flag) != unit.source || source.replace(index).is_some() { return None; }
                }
                _ => {}
            }
            index += 1 + usize::from(separate);
        }
        Some((source?, out_dir?, emit?))
    }

    fn prepare(unit: &Unit, args: &[OsString]) -> Result<Option<Self>, String> {
        if unit.crate_name != "semio_hub_remodel_component" || unit.package != "semio-hub-remodel-component"
            || unit.target != "wasm32-wasip2" || unit.crate_types != ["cdylib"] || unit.lto.as_deref() != Some("thin")
            || !unit.emits_link
        { return Ok(None); }
        let text = expand_admission_arguments(args)?;
        let Some((source, out_dir, emit)) = Self::positions(unit, &text) else { return Ok(None) };
        if unit.out_dir.contains([',', '\r', '\n']) || !unit.extra_filename.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')) {
            return Ok(None);
        }
        let stem = format!("{}{}", unit.crate_name, unit.extra_filename);
        let out = Path::new(&unit.out_dir);
        let intermediates = CompilerIntermediates::create(out, &stem)?;
        let rlink = intermediates.0.join(format!("{stem}.rlink"));
        let mut codegen = text.clone();
        let mut link = text;
        let mut replace = |offset: usize, flag: &str, value: &str| {
            if codegen[offset] == flag { codegen[offset + 1] = value.to_owned(); }
            else { codegen[offset] = format!("{flag}={value}"); }
        };
        replace(out_dir, "--out-dir", &intermediates.0.to_string_lossy());
        replace(emit, "--emit", &format!("dep-info={},link={}", out.join(format!("{stem}.d")).display(), out.join(format!("{stem}.wasm")).display()));
        link[source] = rlink.to_string_lossy().into_owned();
        codegen.push("-Zno-link".to_owned());
        link.push("-Zlink-only".to_owned());
        let response = args.iter().any(|arg| arg.to_string_lossy().starts_with('@'));
        let codegen = intermediates.arguments("c.rsp", codegen, response)?;
        let link = intermediates.arguments("l.rsp", link, response)?;
        Ok(Some(Self { _intermediates: intermediates, codegen, link, rlink }))
    }

    fn require_rlink(&self) -> Result<(), String> {
        let facts = self.rlink.symlink_metadata().map_err(|error| format!("cannot open split compiler input: {error}"))?;
        if facts.is_file() && facts.len() != 0 { Ok(()) } else { Err("split compiler input is missing or empty".to_owned()) }
    }
}

/// 👀️ Observes one compiler child and retires its sampler before another phase can start.
fn observe_compiler(rustc: &OsString, args: &[OsString], broker: &Arc<Broker>, stop: &impl Fn() -> Option<Stop>, rmeta_ms: &Arc<Mutex<Option<u64>>>) -> std::io::Result<Observed<Usage>> {
    let mut command = Command::new(rustc);
    command.args(args).env_remove("SEMIO_RUSTC_UNIT_LOCAL_INPUT_KEY").env_remove("SEMIO_RUSTC_UNIT_ALONE").stdin(Stdio::inherit()).stdout(Stdio::inherit()).stderr(Stdio::piped());
    let finished = Arc::new(AtomicBool::new(false));
    let mut forwarder = None;
    let sampler = std::cell::RefCell::new(None);
    let mut start = |child: &mut std::process::Child| {
        let stderr = child.stderr.take().expect("piped compiler stderr");
        let observed_rmeta = Arc::clone(rmeta_ms);
        forwarder = Some(std::thread::spawn(move || {
            let mut reader = BufReader::new(stderr);
            let mut line = Vec::new();
            let mut out = std::io::stderr();
            while reader.read_until(b'\n', &mut line).map(|count| count > 0).unwrap_or(false) {
                if line.starts_with(b"{\"$message_type\":\"artifact\"") && line.windows(17).any(|window| window == b"\"emit\":\"metadata\"") {
                    if let Ok(mut slot) = observed_rmeta.lock() { slot.get_or_insert_with(now_ms); }
                }
                let _ = out.write_all(&line);
                line.clear();
            }
        }));
        let (broker, finished, probe) = (Arc::clone(broker), Arc::clone(&finished), ProcessProbe::of(child));
        *sampler.borrow_mut() = Some(std::thread::spawn(move || {
            while !finished.load(Ordering::Acquire) {
                if broker.send(&running_progress(probe.memory())).is_err() { return; }
                for _ in 0..10 {
                    if finished.load(Ordering::Acquire) { return; }
                    #[cfg(windows)]
                    broker.observe_pipe();
                    if broker.lost.load(Ordering::Acquire) { return; }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }));
    };
    let stop_sampling = || {
        finished.store(true, Ordering::Release);
        if let Some(sampler) = sampler.take() { let _ = sampler.join(); }
    };
    let outcome = admitted::run_observed(command, stop, &mut start, |child| {
        stop_sampling();
        Ok(reap(child))
    });
    stop_sampling();
    if let Some(forwarder) = forwarder { let _ = forwarder.join(); }
    outcome
}

/// 🔏️ Admits, runs and reports one rustc unit through the broker.
fn scheduled(rustc: &OsString, args: &[OsString], unit: &Unit, endpoint: &Path, pass: &str, owned: Option<&owned_growth::Capability>) -> Result<ExitCode, String> {
    let owned_terminal = owned.map(|_| terminal::Guard::new()).transpose().map_err(|error| error.to_string())?;
    let broker = if let Some((capacity, terminal)) = owned.zip(owned_terminal.as_ref()) {
        if env::var("SEMIO_RUSTC_UNIT_LOCAL_INPUT_KEY").ok().as_deref() != Some(capacity.input_digest()) {
            return Err("owned growth requires the exact verified compiler input digest".to_owned());
        }
        let alone = env::var("SEMIO_RUSTC_UNIT_ALONE").is_ok_and(|value| value == "1");
        let request = admit_line_with_input(unit, pass, std::process::id(), alone, Some(capacity.input_digest()));
        admit_owned(endpoint, &request, capacity, || terminal.stop().is_some(), OWNED_DEADLINES).map(Arc::new)
    } else {
        admit_with_retries(|| {
            let broker = Arc::new(Broker::connect(endpoint, &admit_request(unit, pass, std::process::id()))?);
            let began = Instant::now();
            await_admission(|| broker.verdict(ADMISSION_SILENCE), ADMISSION_TEMPFAIL, unit_locks_shared(|name| env::var_os(name)), || began.elapsed(), |line| eprintln!("semio-build-scheduler: {} ({}): {line}", unit.crate_name, unit.target))?;
            Ok(broker)
        }, ADMISSION_ATTEMPTS, |attempt| Duration::from_secs((1u64 << attempt).min(15)))
    }.map_err(|error| unreachable_broker(&unit.crate_name, &unit.target, endpoint, &error))?;
    let terminal = match owned_terminal {
        Some(terminal) => terminal,
        None => terminal::Guard::new().map_err(|error| error.to_string())?,
    };
    let stop = || terminal.stop().or_else(|| broker.lost.load(Ordering::Acquire).then_some(Stop::Preempted));
    let start_ms = now_ms();
    let rmeta_ms = Arc::new(Mutex::new(None::<u64>));
    let split = SplitWasiLink::prepare(unit, args)?;
    let codegen = split.as_ref().map_or(args, |split| split.codegen.as_slice());
    let outcome = observe_compiler(rustc, codegen, &broker, &stop, &rmeta_ms);
    let lost = || format!("{} ({}): compiler broker connection lost; owned compiler processes retired / Verbindung zum Compiler-Broker verloren; eigene Compiler-Prozesse beendet", unit.crate_name, unit.target);
    let status = |stop| match stop {
        Stop::Interrupt => Ok(130),
        Stop::Terminate => Ok(143),
        Stop::Preempted => Err(lost()),
    };
    let (mut reason, mut usage) = match outcome.map_err(|error| format!("cannot run {}: {error}", rustc.to_string_lossy()))? {
        Observed::BeforeStart(reason) => return status(reason).map(exit_code),
        Observed::Reaped { reason, observation } => (reason, observation),
    };
    let mut link_error = None;
    if let Some(split) = split.as_ref().filter(|_| reason.is_none() && usage.exit == 0) {
        let link = split.require_rlink().and_then(|()|
            observe_compiler(rustc, &split.link, &broker, &stop, &rmeta_ms).map_err(|error| format!("cannot link split compiler unit: {error}"))
        );
        match link {
            Ok(Observed::BeforeStart(stop)) => reason = Some(stop),
            Ok(Observed::Reaped { reason: stop, observation }) => {
                reason = stop;
                usage.exit = observation.exit;
                usage.peak_rss = usage.peak_rss.max(observation.peak_rss);
                usage.user_ms = usage.user_ms.saturating_add(observation.user_ms);
                usage.sys_ms = usage.sys_ms.saturating_add(observation.sys_ms);
            }
            Err(error) => { usage.exit = 1; link_error = Some(error); }
        }
    }
    if let Some(reason) = reason { usage.exit = status(reason)?; }
    if broker.lost.load(Ordering::Acquire) && reason.is_none() { return Err(lost()); }
    let end_ms = now_ms();
    let rmeta = rmeta_ms.lock().ok().and_then(|slot| *slot).map(|at| at.to_string()).unwrap_or_else(|| "null".to_string());
    let report = broker.send(&format!("{{\"v\":1,\"op\":\"done\",\"exit\":{},\"peakRssBytes\":{},\"userMs\":{},\"sysMs\":{},\"startMs\":{},\"endMs\":{},\"rmetaMs\":{}}}\n", usage.exit, usage.peak_rss, usage.user_ms, usage.sys_ms, start_ms, end_ms, rmeta));
    if reason.is_none() { report.map_err(|error| format!("broker report failed: {error}"))?; }
    if let Some(error) = link_error { return Err(error); }
    Ok(exit_code(usage.exit))
}

fn run_unit(program: &OsString, args: &[OsString], unit: Option<Unit>, waits: bool, owned: Option<&VerifiedOwnedCompilerInput>) -> ExitCode {
    let Some(unit) = unit else {
        return if owned.is_some() { owned_binding_refusal() } else { passthrough(program, args, waits) };
    };
    let endpoint = env::var_os(BROKER_ENVIRONMENT);
    let pass = env::var_os(PASS_ENVIRONMENT);
    if owned.is_none() && endpoint.is_none() && pass.is_none() && !env::var_os(NATIVE_WRAPPER_ENVIRONMENT).is_some_and(|value| value == "1") {
        return passthrough(program, args, waits);
    }
    let endpoint = endpoint.filter(|value| !value.is_empty());
    let pass = pass.and_then(|value| value.into_string().ok()).filter(|value| !value.is_empty());
    let (Some(endpoint), Some(pass)) = (endpoint, pass) else {
        eprintln!("semio-build-scheduler: compiler broker binding is incomplete / Bindung an den Compiler-Broker ist unvollständig");
        return ExitCode::from(INCOMPLETE_BINDING);
    };
    scheduled(program, args, &unit, Path::new(&endpoint), &pass, owned).unwrap_or_else(|error| {
        eprintln!("semio-build-scheduler: {error}");
        ExitCode::from(exit_status(&error))
    })
}

/// 🔎 Recognizes the reserved compiler selector without granting its private authority.
pub fn is_owned_compiler_selector(argument: &std::ffi::OsStr) -> bool {
    owned_growth::reserved_argument().is_some_and(|value| argument == std::ffi::OsStr::new(value))
}

/// 🚀️ Entry: `semio-build-scheduler <rustc> <args…>`.
pub fn main() -> ExitCode {
    dispatch_cli(env::args_os().collect(), |process| selected_main(process, None))
}

fn dispatch_cli(process: Vec<OsString>, run: impl FnOnce(Vec<OsString>) -> ExitCode) -> ExitCode {
    let Some(argument) = owned_growth::reserved_argument() else { return owned_binding_refusal() };
    if process.get(1).is_some_and(|value| value == argument) { return owned_binding_refusal() }
    run(process)
}

/// 🔏 Runs only the native compiler unit selected by a verified owned launcher.
pub(crate) fn main_for_owned_attempt(capability: &VerifiedOwnedCompilerInput) -> ExitCode {
    selected_main(env::args_os().collect(), Some(capability))
}

fn owned_binding_refusal() -> ExitCode {
    eprintln!("semio-build-scheduler: owned growth requires an exact compiler unit / Wachstum der eigenen Zuteilung erfordert eine exakte Compiler-Einheit");
    ExitCode::from(INCOMPLETE_BINDING)
}

fn selected_main(process: Vec<OsString>, owned: Option<&VerifiedOwnedCompilerInput>) -> ExitCode {
    if let Some((program, args)) = post_link_run(&process) {
        if owned.is_some() { return owned_binding_refusal(); }
        let text: Vec<String> = args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
        let unit = post_link_tool(&program).and_then(|tool| parse_tool_unit(tool, &text));
        return run_unit(&program, &args, unit, false, None);
    }
    let mut arguments = process.into_iter().skip(1);
    let Some(rustc) = arguments.next() else {
        eprintln!("semio-build-scheduler: expected <rustc> <arguments…>");
        return ExitCode::from(2);
    };
    let args: Vec<OsString> = arguments.collect();
    let text = match expand_admission_arguments(&args) { Ok(text) => text, Err(error) => { eprintln!("semio-build-scheduler: {error}"); return ExitCode::from(1); } };
    let cwd = env::current_dir().ok();
    let unit = unit_at(&text, &|name| env::var(name).ok(), cwd.as_deref());
    let tokens = admitted_tokens();
    let (threads, serial, serial_link) = match compiler_parallelism(&args, tokens) {
        Ok(policy) => policy,
        Err(error) => { eprintln!("semio-build-scheduler: {error}"); return ExitCode::from(1); }
    };
    let (mut args, copies) = match bounded_argfiles(&args, Some(threads)) { Ok(result) => result, Err(error) => { eprintln!("semio-build-scheduler: {error}"); return ExitCode::from(1); } };
    if serial { args.extend([OsString::from("-Z"), OsString::from("no-parallel-backend")]); }
    if serial_link { args.extend([OsString::from("-C"), OsString::from("link-arg=--threads=1")]); }
    let code = run_unit(&rustc, &args, unit, !copies.is_empty(), owned);
    for copy in copies { let _ = std::fs::remove_file(copy); }
    code
}

#[cfg(test)]
mod tests {
    #[test]
    fn private_selector_matches_the_authored_delivery_protocol() {
        let selector = super::owned_growth::reserved_argument().expect("closed protocol");
        let schema = include_str!("🔖️owned-growth/🔌️delivery/🧬️schema/🔣️.json");
        assert!(schema.contains(&format!("\"argument\": \"{selector}\"")));
        assert!(super::is_owned_compiler_selector(std::ffi::OsStr::new(selector)));
        assert!(!super::is_owned_compiler_selector(std::ffi::OsStr::new("--semio-owned-compiler-v1x")));
        assert!(!super::is_owned_compiler_selector(std::ffi::OsStr::new("rustc")));
    }

    #[test]
    fn reserved_private_entry_never_reaches_compiler_dispatch() {
        use std::cell::Cell;
        let called = Cell::new(false);
        let args = vec!["scheduler".into(), "--semio-owned-compiler-v1".into(), "rustc".into()];
        let result = super::dispatch_cli(args, |_| { called.set(true); std::process::ExitCode::SUCCESS });
        assert_eq!(result, std::process::ExitCode::from(super::INCOMPLETE_BINDING));
        assert!(!called.get());
        let ordinary = vec!["scheduler".into(), "rustc".into()];
        assert_eq!(super::dispatch_cli(ordinary, |_| { called.set(true); std::process::ExitCode::SUCCESS }), std::process::ExitCode::SUCCESS);
        assert!(called.get());
    }
    use super::*;

    #[test]
    fn compiler_wrapper_binding_matches_the_admission_policy() {
        let schema = include_str!("🧬️schema/🔣️.json");
        for (field, value) in [("brokerEnvironment", BROKER_ENVIRONMENT), ("passEnvironment", PASS_ENVIRONMENT), ("nativeWrapperEnvironment", NATIVE_WRAPPER_ENVIRONMENT)] {
            assert!(schema.contains(&format!("\"{field}\": \"{value}\"")));
        }
        assert!(schema.contains(&format!("\"incompleteBrokerBindingExitStatus\": {INCOMPLETE_BINDING},")));
    }

    /// 💓️ Unavailable samples send only liveness; successful samples report both memory counters.
    #[test]
    fn running_progress_matches_the_watchdog_vectors() {
        let vectors: String = include_str!("🧪️tests/🐕️watchdog/🔣️compiler-heartbeat.json")
            .chars().filter(|character| !character.is_whitespace()).collect();
        for (sample, input) in [
            (None, "null"),
            (Some(ProcessMemorySample { resident_bytes: 52_428_800, charged_bytes: 73_400_320 }),
                r#"{"residentBytes":52428800,"chargedBytes":73400320}"#),
        ] {
            let frame = running_progress(sample);
            let wire = frame.strip_suffix('\n').expect("one line-delimited frame");
            assert!(vectors.contains(&format!(r#"{{"sample":{input},"frame":{wire}}}"#)), "{wire}");
        }
        assert_eq!(
            running_progress(Some(ProcessMemorySample { resident_bytes: 0, charged_bytes: 0 })),
            "{\"v\":1,\"op\":\"rss\",\"bytes\":0,\"chargedBytes\":0}\n",
        );
    }

    /// 🧪️ The post-link tool list is the one the admission schema declares, and a tool unit is the `post-link` binary of its input wasm.
    #[test]
    fn post_link_units_follow_the_schema() {
        let schema = include_str!("🛠️post-link/🧬️schema/🔣️.json");
        for (tool, crate_name) in POST_LINK_TOOLS {
            assert!(schema.contains(&format!("\"{tool}\": {{\"crate\": \"{crate_name}\"")), "{tool}");
            assert_eq!(post_link_tool(std::ffi::OsStr::new(&format!("/bin/{tool}.exe"))), Some((tool, crate_name)));
        }
        assert!(schema.contains(&format!("\"target\": \"{POST_LINK_TARGET}\"")));
        assert_eq!(post_link_tool(std::ffi::OsStr::new("rustc")), None);
        let args: Vec<String> = ["/in/app.wasm", "--out-dir", "/out", "--typescript"].map(String::from).to_vec();
        let unit = parse_tool_unit(("wasm-bindgen", "wasm_bindgen"), &args).expect("tool unit");
        assert_eq!((unit.crate_name.as_str(), unit.target.as_str(), unit.source.as_str(), unit.extra_filename.as_str()), ("wasm_bindgen", "post-link", "/in/app.wasm", "-app"));
        assert!(!unit.primary && unit.crate_types == ["bin"]);
        assert!(parse_tool_unit(("wasm-bindgen", "wasm_bindgen"), &["--version".to_string()]).is_none());
        assert!(parse_tool_unit(("wasm-opt", "wasm_opt"), &["-O3".to_string()]).is_none());
        let run = post_link_run(&["scheduler", "/x/wasm-opt", "in.wasm"].map(OsString::from));
        assert_eq!(run, Some((OsString::from("/x/wasm-opt"), vec![OsString::from("in.wasm")])));
        assert_eq!(post_link_run(&["scheduler", "rustc", "a.rs"].map(OsString::from)), None);
    }

    /// 🧪️ A busy pipe is retried until it opens, a hard failure or an exhausted budget is returned as is.
    #[test]
    fn retries_only_busy_pipes() {
        let mut calls = 0;
        let opened = retry_while(|| { calls += 1; if calls < 4 { Err(std::io::Error::from_raw_os_error(231)) } else { Ok(calls) } }, pipe_busy, 10, Duration::ZERO);
        assert_eq!(opened.expect("opens"), 4);
        let mut hard = 0;
        let failed: std::io::Result<u32> = retry_while(|| { hard += 1; Err(std::io::Error::from_raw_os_error(2)) }, pipe_busy, 10, Duration::ZERO);
        assert!(failed.is_err() && hard == 1);
        let mut spent = 0;
        let busy: std::io::Result<u32> = retry_while(|| { spent += 1; Err(std::io::Error::from_raw_os_error(231)) }, pipe_busy, 3, Duration::ZERO);
        assert!(busy.is_err() && spent == 3);
    }

    /// 🚦️ Pipe saturation is retried at the admission boundary and remains bounded.
    #[cfg(windows)]
    #[test]
    fn retries_saturated_pipe_admission_with_a_finite_budget() {
        let mut calls = 0;
        let granted = admit_with_retries(|| { calls += 1; if calls < 3 { Err(std::io::Error::from_raw_os_error(231)) } else { Ok(()) } }, 3, |_| Duration::ZERO);
        assert!(granted.is_ok());
        assert_eq!(calls, 3);
        let mut exhausted = 0;
        let error = admit_with_retries(|| { exhausted += 1; Err::<(), _>(std::io::Error::from_raw_os_error(231)) }, 3, |_| Duration::ZERO).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(231));
        assert_eq!(exhausted, 3);
        let mut refused = 0;
        let error = admit_with_retries(|| { refused += 1; Err::<(), _>(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "refused")) }, 3, |_| Duration::ZERO).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(refused, 1);
    }

    /// 🧪️ A response file name a reused process id or a killed run left behind is skipped instead of failing the compile.
    #[test]
    fn skips_leftover_response_files() {
        let stale: Vec<std::path::PathBuf> = (0..64).map(|index| std::env::temp_dir().join(format!("semio-threads-{}-{index}.rsp", std::process::id()))).filter(|path| std::fs::OpenOptions::new().write(true).create_new(true).open(path).is_ok()).collect();
        let created = bounded_response_file();
        for path in &stale { let _ = std::fs::remove_file(path); }
        let (copy, file) = created.expect("a fresh name");
        drop(file);
        assert!(!stale.contains(&copy));
        std::fs::remove_file(copy).expect("fresh copy");
    }

    /// 🧪️ The unit of a pipelined library compile, its externs and build-script output directory.
    #[test]
    fn reads_library_unit() {
        let args: Vec<String> = ["--crate-name", "beta", "--edition=2021", "src/lib.rs", "--error-format=json", "--json=artifacts", "--crate-type", "lib", "--emit=dep-info,metadata,link", "-C", "opt-level=s", "-C", "extra-filename=-0a1b", "--out-dir", "/b/deps", "--target", "wasm32-wasip2", "--extern", "alpha=/b/deps/libalpha-9f.rmeta", "--extern", "proc_macro"].iter().map(|value| value.to_string()).collect();
        let env = |name: &str| match name { "CARGO_PKG_NAME" => Some("beta".to_string()), "CARGO_PKG_VERSION" => Some("0.1.0".to_string()), "OUT_DIR" => Some("/b/build/beta-1/out".to_string()), _ => None };
        let unit = parse_unit(&args, &env).expect("unit");
        assert_eq!(unit.crate_name, "beta");
        assert_eq!(unit.extra_filename, "-0a1b");
        assert_eq!(unit.target, "wasm32-wasip2");
        assert_eq!(unit.source, "src/lib.rs");
        assert_eq!(unit.externs, vec!["/b/deps/libalpha-9f.rmeta".to_string()]);
        assert_eq!(unit.build_script_out_dir.as_deref(), Some("/b/build/beta-1/out"));
        assert!(!unit.primary);
    }

    /// 🔗️ The broker receives the actual link intent for split, inline and default emit arguments.
    #[test]
    fn reads_link_intent() {
        let env = |name: &str| if name == "CARGO_PRIMARY_PACKAGE" { Some(String::new()) } else { None };
        for (extra, expected) in [(vec!["--emit=dep-info,link"], true), (vec!["--emit", "metadata"], false), (vec!["--emit=link=out"], true), (vec![], true)] {
            let args = [vec!["--crate-name", "app", "--crate-type", "bin", "src/main.rs"], extra].concat().into_iter().map(str::to_string).collect::<Vec<_>>();
            let unit = parse_unit(&args, &env).unwrap();
            assert!(unit.primary);
            assert_eq!(unit.emits_link, expected);
            assert!(admit_request(&unit, "pass", 1).contains(&format!("\"emitsLink\":{expected}")));
        }
    }

    /// 🧮️ The effective codegen count follows the shared compiler-argument vectors.
    #[test]
    fn parses_codegen_units() {
        for row in include_str!("🧪️tests/🔣️codegen.tsv").lines() {
            let (arguments, expected) = row.split_once('\t').unwrap();
            let args = arguments.split_whitespace().map(str::to_string).collect::<Vec<_>>();
            let unit = parse_unit(&args, &|_| None).unwrap();
            let count = if expected == "-" { None } else if expected == "!" { Some(0) } else { Some(expected.parse::<u32>().unwrap()) };
            assert_eq!(unit.codegen_units, count, "{arguments}");
            let request = admit_request(&unit, "pass", 1);
            assert_eq!(request.contains("\"codegenUnits\""), count.is_some());
            if let Some(value) = count { assert!(request.contains(&format!("\"codegenUnits\":{value}"))); }
        }
    }

    /// 🎚️ The actual compiler LTO recipe follows the shared vectors.
    #[test]
    fn parses_lto() {
        for row in include_str!("🧪️tests/🔣️lto.tsv").lines() {
            let (arguments, expected) = row.split_once('\t').unwrap();
            let args = arguments.split_whitespace().map(str::to_string).collect::<Vec<_>>();
            let unit = parse_unit(&args, &|_| None).unwrap();
            assert_eq!(unit.lto.as_deref(), if expected == "-" { None } else { Some(expected) }, "{arguments}");
            let request = admit_request(&unit, "pass", 1);
            assert_eq!(request.contains("\"lto\""), expected != "-");
            if expected != "-" { assert!(request.contains(&format!("\"lto\":\"{expected}\""))); }
        }
    }

    /// 🧍️ A unit the unit cache already offered to the fleet and compiles locally says so in its admit request; any other unit never carries the field.
    #[test]
    fn announces_a_local_fallback_as_alone() {
        let args = "--crate-name a --crate-type lib --edition=2021 src/lib.rs".split_whitespace().map(str::to_string).collect::<Vec<_>>();
        let unit = parse_unit(&args, &|_| None).unwrap();
        assert!(admit_line(&unit, "pass", 1, true).contains(",\"alone\":true"));
        assert!(!admit_line(&unit, "pass", 1, false).contains("alone"));
        assert_eq!(admit_line(&unit, "pass", 1, false), admit_request(&unit, "pass", 1));
    }

    /// 📋️ Response-file units receive the same broker identity and dependencies as direct arguments.
    #[test]
    fn reads_response_file_unit() {
        let path = std::env::temp_dir().join(format!("semio-scheduler-unit-{}-{}.rsp", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::write(&path, "--crate-name\nbeta\nsrc/lib.rs\n--extern\nalpha=/b/a.rmeta\n").unwrap();
        let args = vec![OsString::from(format!("@{}", path.display())), OsString::from("--target=wasm32-wasip2")];
        let expanded = expand_admission_arguments(&args).unwrap();
        let direct = vec!["--crate-name", "beta", "src/lib.rs", "--extern", "alpha=/b/a.rmeta", "--target=wasm32-wasip2"].into_iter().map(str::to_string).collect::<Vec<_>>();
        assert_eq!(parse_unit(&expanded, &|_| None), parse_unit(&direct, &|_| None));
        std::fs::remove_file(path).unwrap();
        assert!(expand_admission_arguments(&args).is_err());
    }

    /// 🧵️ The front-end grant also applies across a response-file boundary.
    #[test]
    fn bounds_threads_across_response_boundaries() {
        let path = std::env::temp_dir().join(format!("semio-scheduler-boundary-{}-{}.rsp", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::write(&path, "-Z\n").unwrap();
        let args = vec![OsString::from(format!("@{}", path.display())), OsString::from("threads=0")];
        let (actual, copies) = bounded_argfiles(&args, Some(3)).unwrap();
        assert_eq!(actual[1], OsString::from("threads=3"));
        for copy in copies { std::fs::remove_file(copy).unwrap(); }
        std::fs::write(&path, "threads=0\n").unwrap();
        let args = vec![OsString::from("-Z"), OsString::from(format!("@{}", path.display()))];
        let (actual, copies) = bounded_argfiles(&args, Some(3)).unwrap();
        assert_eq!(std::fs::read_to_string(actual[1].to_str().unwrap().strip_prefix('@').unwrap()).unwrap(), "threads=3");
        for copy in copies { std::fs::remove_file(copy).unwrap(); }
        std::fs::remove_file(path).unwrap();
    }

    /// 📏️ Bounded copies use short owned paths without modifying the original response file.
    #[test]
    fn bounds_long_response_path_without_mutating_original() {
        let directory = std::env::temp_dir().join(format!("semio-path-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let remaining = 245usize.saturating_sub(directory.as_os_str().to_string_lossy().encode_utf16().count() + 5);
        let path = directory.join(format!("{}.rsp", "x".repeat(remaining)));
        std::fs::write(&path, "-Z\nthreads=0\n").unwrap();
        let (args, copies) = bounded_argfiles(&[OsString::from(format!("@{}", path.display()))], Some(3)).unwrap();
        assert_eq!(copies.len(), 1);
        assert!(copies[0].as_os_str().to_string_lossy().encode_utf16().count() <= 256);
        assert_ne!(copies[0], path);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "-Z\nthreads=0\n");
        assert_eq!(std::fs::read_to_string(args[0].to_str().unwrap().strip_prefix('@').unwrap()).unwrap(), "-Z\nthreads=3");
        for copy in copies { std::fs::remove_file(copy).unwrap(); }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }

    /// 🚫️ Version and print probes are never admitted.
    #[test]
    fn refuses_probes() {
        let env = |_: &str| None;
        for probe in [vec!["-vV"], vec!["-", "--crate-name", "___", "--print=file-names"]] {
            assert_eq!(parse_unit(&probe.iter().map(|value| value.to_string()).collect::<Vec<_>>(), &env), None);
        }
    }

    /// ⏱️ A wrapper that waited the bound exits `EX_TEMPFAIL` with the tag, a refusal-free wait inside the bound stays a wait, and the bound is the one of the schema.
    #[test]
    fn a_wait_past_the_bound_is_a_tempfail() {
        let schema = include_str!("🧬️schema/🔣️.json");
        assert!(schema.contains(&format!("\"tempfailMilliseconds\": {},", ADMISSION_TEMPFAIL.as_millis())));
        assert!(schema.contains(&format!("\"tempfailTag\": \"{TEMPFAIL_TAG}\"")));
        let clock = std::cell::Cell::new(0u64);
        let inside = await_admission(|| { clock.set(clock.get() + 30_000); Ok(clock.get() >= 90_000) }, ADMISSION_TEMPFAIL, true, || Duration::from_millis(clock.get()), |_| {});
        assert!(inside.is_ok());
        clock.set(0);
        let error = await_admission(|| { clock.set(clock.get() + 30_000); Ok(false) }, ADMISSION_TEMPFAIL, true, || Duration::from_millis(clock.get()), |_| {}).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
        assert!(error.to_string().starts_with(TEMPFAIL_TAG) && error.to_string().contains(" / "));
        assert_eq!(clock.get(), 120_000, "it stops at the first verdict past the bound");
        assert_eq!(exit_status(&unreachable_broker("c", "host", Path::new("e"), &error)), 75);
    }

    /// ⏸️ Admission waits through any number of refusals without asking for or giving back a token, and reports a broker fault.
    #[test]
    fn waits_through_refusals() {
        for refusals in [0usize, 1, 7] {
            let mut calls = 0;
            let result = await_admission(|| { calls += 1; Ok(calls > refusals) }, ADMISSION_TEMPFAIL, true, || Duration::ZERO, |_| {});
            assert!(result.is_ok());
            assert_eq!(calls, refusals + 1);
        }
        assert_eq!(await_admission(|| Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "broker closed")), ADMISSION_TEMPFAIL, true, || Duration::ZERO, |_| {}).unwrap_err().to_string(), "broker closed");
    }

    /// 🔇️ A broker that never answers is reported after the silence bound, and the request is sent again until it is answered or the attempts are used up; a refusal is never repeated.
    #[cfg(unix)]
    #[test]
    fn silent_broker_is_dropped_and_asked_again() {
        let directory = env::temp_dir().join(format!("semio-silent-broker-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("broker.sock");
        let _ = std::fs::remove_file(&path);
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let held = std::thread::spawn(move || {
            let mut kept = Vec::new();
            for index in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(stream.try_clone().unwrap()).read_line(&mut line).unwrap();
                if index == 1 { stream.write_all(b"{\"v\":1,\"op\":\"verdict\",\"admitted\":false}\n{\"v\":1,\"op\":\"verdict\",\"admitted\":true}\n").unwrap(); }
                kept.push(stream);
            }
            kept
        });
        let endpoint = path.to_str().unwrap().to_string();
        let mut attempts = 0;
        let result = admit_with_retries(|| {
            attempts += 1;
            let broker = Broker::connect(Path::new(&endpoint), "{\"v\":1,\"op\":\"admit\"}\n")?;
            await_admission(|| broker.verdict(Duration::from_millis(300)), ADMISSION_TEMPFAIL, true, || Duration::ZERO, |_| {})?;
            Ok(())
        }, 5, |_| Duration::ZERO);
        assert!(result.is_ok());
        assert_eq!(attempts, 2);
        drop(held.join().unwrap());
        let mut calls = 0;
        let refused = admit_with_retries(|| { calls += 1; Err::<(), _>(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "refused")) }, 5, |_| Duration::ZERO);
        assert_eq!(refused.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(calls, 1);
        let mut gone = 0;
        let exhausted = admit_with_retries(|| { gone += 1; Err::<(), _>(std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "restarting")) }, 3, |_| Duration::ZERO);
        assert_eq!(exhausted.unwrap_err().kind(), std::io::ErrorKind::ConnectionRefused);
        assert_eq!(gone, 3);
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// 🛑️ A reader blocked in a read that only the cancel interrupts ends once the cancel arrives (asked again until then); a reader that never ends is given up after the attempts.
    #[test]
    fn blocked_reader_is_cancelled_until_it_ends() {
        let interrupted = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&interrupted);
        let worker = std::thread::spawn(move || { while !flag.load(Ordering::Acquire) { std::thread::sleep(Duration::from_millis(2)); } });
        let mut cancels = 0;
        assert!(cancel_reader(|| worker.is_finished(), || { cancels += 1; if cancels == 3 { interrupted.store(true, Ordering::Release); } }, 50, Duration::from_millis(5)));
        assert_eq!(cancels, 3);
        assert!(READER_CANCEL_PAUSE * READER_CANCEL_ATTEMPTS <= Duration::from_secs(2));
        let mut asked = 0;
        assert!(!cancel_reader(|| false, || asked += 1, READER_CANCEL_ATTEMPTS.min(4), Duration::ZERO));
        assert_eq!(asked, 4);
        assert!(cancel_reader(|| true, || asked += 1, 5, Duration::ZERO));
        assert_eq!(asked, 4);
    }

    /// 🔌️ Dropping a connection stops its reader thread: the thread sees the stop flag instead of reading on.
    #[cfg(unix)]
    #[test]
    fn dropped_connection_ends_its_reader() {
        let directory = env::temp_dir().join(format!("semio-drop-broker-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("broker.sock");
        let _ = std::fs::remove_file(&path);
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let accepted = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream);
            let mut request = String::new();
            reader.read_line(&mut request).unwrap();
            let mut next = String::new();
            (request, reader.read_line(&mut next).unwrap())
        });
        let request = "{\"v\":1,\"op\":\"admit\"}\n";
        let broker = Broker::connect(&path, request).unwrap();
        drop(broker);
        assert_eq!(accepted.join().unwrap(), (request.to_owned(), 0));
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// 🚫️ A refusal is the broker's own bilingual answer, never reported as a number of connection attempts.
    #[test]
    fn reports_a_refusal_as_the_brokers_answer_not_as_attempts() {
        let refused = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "compiler needs an estimated 6144 MiB / Der Compiler benötigt geschätzt 6144 MiB");
        let endpoint = Path::new("/tmp/semio-broker-1.sock");
        let message = unreachable_broker("unit", "wasm32-wasip2", endpoint, &refused);
        assert!(message.contains("refused admission") && message.contains("6144 MiB") && !message.contains("attempts"), "{message}");
        let gone = std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "refused");
        assert!(unreachable_broker("unit", "host", endpoint, &gone).contains("after up to 5 attempts"));
    }

    /// 🧱️ Terminal parent and placement refusals prevent execution and keep actionable diagnostics.
    #[test]
    fn decodes_terminal_admission_refusals() {
        let physical = decode_verdict(r#"{"v":1,"op":"refused","reason":"physical-memory","predictedBytes":2147483648,"allowanceBytes":1073741824}"#).unwrap_err();
        assert!(physical.to_string().contains("physical headroom"));
        let parent = decode_verdict(r#"{"v":1,"op":"refused","reason":"parent-memory","predictedBytes":2469606196,"allowanceBytes":2147483648}"#).unwrap_err();
        assert_eq!(parent.kind(), std::io::ErrorKind::PermissionDenied);
        assert!(parent.to_string().contains("2356 MiB") && parent.to_string().contains("2048 MiB") && parent.to_string().starts_with(PARENT_MEMORY_TAG));
        let regression = decode_verdict(r#"{"v":1,"op":"refused","reason":"parent-memory","predictedBytes":2402287616,"allowanceBytes":2392850432}"#).unwrap_err();
        assert!(regression.to_string().contains("2291 MiB") && regression.to_string().contains("2282 MiB"));
        assert!(unreachable_broker("c", "host", Path::new("e"), &parent).contains(PARENT_MEMORY_TAG));
        let fixed = decode_verdict(r#"{"v":1,"op":"refused","reason":"parent-memory","predictedBytes":4294967296,"allowanceBytes":2147483648,"retryable":false}"#).unwrap_err();
        assert_eq!(fixed.kind(), std::io::ErrorKind::PermissionDenied);
        assert!(fixed.to_string().starts_with(PARENT_MEMORY_FINAL_TAG) && fixed.to_string().contains("NOT RETRYABLE") && fixed.to_string().contains("4096 MiB") && fixed.to_string().contains("2048 MiB"));
        assert_eq!((exit_status(&fixed.to_string()), exit_status(&parent.to_string()), exit_status("other")), (PARENT_MEMORY_FINAL_EXIT, PARENT_MEMORY_EXIT, 1));
        assert!(!parent.to_string().contains(PARENT_MEMORY_FINAL_TAG));
        let placement = decode_verdict(r#"{"v":1,"op":"refused","reason":"fleet-placement","predictedBytes":2469606196,"allowanceBytes":0}"#).unwrap_err();
        assert_eq!(placement.kind(), std::io::ErrorKind::PermissionDenied);
        assert!(placement.to_string().contains("fleet-only pass refused local compilation"));
        let beyond = decode_verdict(r#"{"v":1,"op":"refused","reason":"beyond-host","predictedBytes":5368709120,"allowanceBytes":4294967296}"#).unwrap_err();
        assert_eq!(beyond.kind(), std::io::ErrorKind::PermissionDenied);
        assert!(beyond.to_string().contains("5120 MiB") && beyond.to_string().contains("4096 MiB") && beyond.to_string().contains("never compiled here"));
        let none = decode_verdict(r#"{"v":1,"op":"refused","reason":"no-host-fits","predictedBytes":5368709120,"allowanceBytes":4294967296}"#).unwrap_err();
        assert_eq!(none.kind(), std::io::ErrorKind::PermissionDenied);
        assert!(none.to_string().contains("no machine can run this unit"));
        assert_eq!(decode_verdict(r#"{"v":1,"op":"refused","reason":"parent-memory","predictedBytes":0,"allowanceBytes":wrong}"#).unwrap_err().kind(), std::io::ErrorKind::InvalidData);
    }

    /// 🧵️ The front end follows the admitted parallelism: 0 and larger counts become the grant, smaller ones stay, both spellings, nothing without a grant.
    #[test]
    fn bounds_front_end_threads() {
        let os = |items: &[&str]| items.iter().map(OsString::from).collect::<Vec<_>>();
        let cases: [(&[&str], Option<usize>, &[&str]); 8] = [
            (&["-Z", "threads=0", "a.rs"], Some(3), &["-Z", "threads=3", "a.rs"]),
            (&["-Zthreads=0", "a.rs"], Some(3), &["-Zthreads=3", "a.rs"]),
            (&["-Z", "threads=8"], Some(3), &["-Z", "threads=3"]),
            (&["-Z", "threads=2"], Some(3), &["-Z", "threads=2"]),
            (&["-Z", "threads=0"], None, &["-Z", "threads=0"]),
            (&["-Z", "threads=0"], Some(0), &["-Z", "threads=0"]),
            (&["-C", "opt-level=0", "-Z", "macro-backtrace"], Some(1), &["-C", "opt-level=0", "-Z", "macro-backtrace"]),
            (&["-Z", "threads=x", "-Z", "threads=0"], Some(2), &["-Z", "threads=x", "-Z", "threads=2"]),
        ];
        for (args, tokens, expected) in cases {
            assert_eq!(bounded_threads(&os(args), tokens), os(expected), "{args:?} with {tokens:?}");
        }
    }

    /// 🧵️ The admitted token count bounds both compiler front-end and LLVM parallelism.
    #[test]
    fn compiler_workers_fit_their_admission() {
        for (args, grant, expected) in [
            (vec!["--crate-type", "cdylib", "a.rs"], Some(8), (1, true, false)),
            (vec!["--crate-type=cdylib"], Some(8), (1, true, false)),
            (vec!["--crate-type=cdylib", "-Zthreads=2"], None, (1, true, false)),
            (vec!["--crate-type=cdylib"], None, (1, false, false)),
            (vec!["--crate-type=cdylib", "--target", "wasm32-wasip2"], Some(8), (1, true, true)),
            (vec!["--crate-type=cdylib", "--target=wasm32-wasip2"], None, (1, false, true)),
            (vec!["--crate-type=lib", "--target", "wasm32-wasip2"], Some(8), (8, false, false)),
            (vec!["--crate-type=lib"], Some(1), (1, true, false)),
            (vec!["--crate-type=lib"], Some(8), (8, false, false)),
            (vec!["--crate-type=lib"], Some(0), (1, false, false)),
        ] {
            let args = args.into_iter().map(OsString::from).collect::<Vec<_>>();
            assert_eq!(compiler_parallelism(&args, grant).unwrap(), expected);
        }
    }

    /// 📎️ Changed response files use owned bounded copies and unreadable files fail closed.
    #[test]
    fn bounds_front_end_threads_in_argument_files() {
        let directory = std::env::temp_dir().join(format!("semio-argfile-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let unbounded = directory.join("unbounded.args");
        let calm = directory.join("calm.args");
        std::fs::write(&unbounded, "-C\nopt-level=0\n-Z\nthreads=0\na.rs").unwrap();
        std::fs::write(&calm, "-C\nopt-level=0\na.rs").unwrap();
        let args: Vec<OsString> = vec![OsString::from("--edition=2021"), OsString::from(format!("@{}", unbounded.display())), OsString::from(format!("@{}", calm.display()))];
        let (bounded, copies) = bounded_argfiles(&args, Some(3)).unwrap();
        assert_eq!(copies.len(), 1);
        assert_eq!(std::fs::read_to_string(&copies[0]).unwrap(), "-C\nopt-level=0\n-Z\nthreads=3\na.rs");
        assert_eq!(bounded[0], args[0]);
        assert_eq!(bounded[1].to_str().unwrap(), format!("@{}", copies[0].display()));
        assert_eq!(&bounded[2..], &args[2..]);
        assert_eq!(bounded_argfiles(&args, None).unwrap(), (args.clone(), Vec::new()));
        for copy in copies { std::fs::remove_file(copy).unwrap(); }
        assert!(bounded_argfiles(&[args[1].clone(), OsString::from("@/nonexistent/semio.args")], Some(3)).is_err());
        std::fs::remove_dir_all(&directory).unwrap();
    }

    /// 🔣️ Strings escape exactly the JSON control set.
    #[test]
    fn escapes_json() {
        assert_eq!(json_string("a\"b\\c\n🎟️"), "\"a\\\"b\\\\c\\n🎟️\"");
    }
    #[test]
    fn owned_growth_admit_projection_uses_only_the_exact_plan_and_observed_wrapper() {
        let cwd = std::env::current_dir().unwrap();
        let source_key = "a".repeat(64);
        let compiler = ["--crate-name", "fixture", "--crate-type=rlib", "--out-dir", "outputs", "--extern", "dep=libdep.rlib", "src/lib.rs"].map(str::to_owned);
        let env = |name: &str| match name {
            "CARGO_PKG_NAME" => Some("fixture-package".to_owned()),
            "CARGO_PKG_VERSION" => Some("1.0.0".to_owned()),
            "CARGO_MANIFEST_DIR" => Some(cwd.to_string_lossy().into_owned()),
            _ => None,
        };
        let projected = expected_owned_compiler_admission(&compiler, &cwd, &env, "cargo", 251, &source_key, false).unwrap();
        let wrapper = unit_at(&compiler, &env, Some(&cwd)).unwrap();
        assert_eq!(projected.wrapper_pid, 251);
        assert_eq!(projected.local_input_key, source_key);
        assert_eq!(projected.frame, admit_line_with_input(&wrapper, "cargo", 251, false, Some(&source_key)));
        assert!(projected.frame.contains(&json_string(&cwd.join("src/lib.rs").to_string_lossy())));
        assert!(projected.frame.contains(&json_string(&cwd.join("outputs").to_string_lossy())));
        assert!(expected_owned_compiler_admission(&["--print=cfg".into()], &cwd, &env, "cargo", 251, &source_key, false).is_none());
        assert!(expected_owned_compiler_admission(&compiler, Path::new("ambient"), &env, "cargo", 251, &source_key, false).is_none());
        assert!(expected_owned_compiler_admission(&compiler, &cwd, &env, "cargo", 0, &source_key, false).is_none());
    }

    #[test]
    fn owned_growth_missing_compiler_unit_does_not_run_passthrough() {
        let cap = VerifiedOwnedCompilerInput::verified(2, "a".repeat(64), "b".repeat(64)).unwrap();
        let executable = OsString::from("nonexistent-owned-compiler-fixture");
        let exit = run_unit(&executable, &[], None, false, Some(&cap));
        assert_eq!(exit, ExitCode::from(INCOMPLETE_BINDING));
    }

    #[test]
    #[cfg(unix)]
    fn owned_growth_socket_writes_detach_only_for_a_verified_pending_deadline() {
        use std::{io::BufReader, os::unix::net::UnixListener};
        const SOURCE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        const INPUT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let timeout = Duration::from_secs(2);
        for (index, scenario) in ["detached", "changed-ack", "ordinary", "cancelled", "eof", "unissued", "unqualified-growth"].into_iter().enumerate() {
            let path = std::path::PathBuf::from(format!("owned-growth-{}-{index}.sock", std::process::id()));
            let listener = UnixListener::bind(&path).unwrap();
            let stopped = Arc::new(AtomicBool::new(false));
            let stopped_by_server = stopped.clone();
            let owned = owned_growth::Capability::verified(2, SOURCE.into(), INPUT.into()).unwrap();
            let server_owned = owned_growth::Capability::verified(2, SOURCE.into(), INPUT.into()).unwrap();
            let expected_admit = format!("{{\"v\":1,\"op\":\"admit\",\"localInputKey\":\"{INPUT}\"}}\n");
            let server_admit = expected_admit.clone();
            let server = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(timeout)).unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                lines.read_line(&mut line).unwrap();
                assert_eq!(line.trim_end(), server_owned.frame("growth-attach"));
                if scenario == "unissued" {
                    writeln!(stream, r#"{{"v":1,"op":"growth-refused","reason":"unit-authority"}}"#).unwrap();
                    line.clear();
                    assert_eq!(lines.read_line(&mut line).unwrap(), 0, "ordinary admit must wait for attach");
                    return false;
                }
                writeln!(stream, "{}", server_owned.frame("growth-attached")).unwrap();
                line.clear();
                lines.read_line(&mut line).unwrap();
                assert_eq!(line, server_admit);
                if scenario == "unqualified-growth" {
                    writeln!(stream, r#"{{"v":1,"op":"growth-refused","reason":"unqualified-growth"}}"#).unwrap();
                    line.clear();
                    assert_eq!(lines.read_line(&mut line).unwrap(), 0);
                    return false;
                }
                if scenario == "ordinary" {
                    writeln!(stream, r#"{{"v":1,"op":"verdict","admitted":false}}"#).unwrap();
                } else {
                    writeln!(stream, "{}", server_owned.frame("growth-pending")).unwrap();
                }
                if scenario == "eof" { return false; }
                if scenario == "cancelled" { stopped_by_server.store(true, Ordering::Release); }
                line.clear();
                let bytes = lines.read_line(&mut line).unwrap();
                if matches!(scenario, "detached" | "changed-ack") {
                    assert_eq!(line.trim_end(), server_owned.frame("growth-detach"));
                    let ack = if scenario == "changed-ack" {
                        owned_growth::Capability::verified(3, SOURCE.into(), INPUT.into()).unwrap().frame("growth-detached")
                    } else { server_owned.frame("growth-detached") };
                    writeln!(stream, "{ack}").unwrap();
                    line.clear();
                    assert_eq!(lines.read_line(&mut line).unwrap(), 0);
                    true
                } else {
                    assert_eq!(bytes, 0);
                    false
                }
            });
            let deadlines = OwnedDeadlines {attach: timeout, admission: Duration::from_millis(75), detach: timeout};
            let error = match admit_owned(&path, &expected_admit, &owned, || stopped.load(Ordering::Acquire), deadlines) {
                Ok(_) => panic!("unexpected admission for {scenario}"),
                Err(error) => error,
            };
            assert_eq!(server.join().unwrap(), matches!(scenario, "detached" | "changed-ack"), "{scenario}");
            std::fs::remove_file(&path).unwrap();
            assert_eq!(error.to_string().contains(&owned.proof()), scenario == "detached", "{scenario}");
            if scenario == "unissued" { assert!(error.to_string().contains("owned broker authority")); }
            if scenario == "unqualified-growth" { assert!(error.to_string().contains("authenticated growth is unavailable")); }
            assert_eq!(error.kind(), match scenario {
                "cancelled" => std::io::ErrorKind::Interrupted,
                "eof" => std::io::ErrorKind::UnexpectedEof,
                _ => std::io::ErrorKind::PermissionDenied,
            }, "{scenario}");
        }
    }


    /// 🔐️ Alone in its lane a wrapper keeps waiting past the bound and says so once per bound; with a build that can wait for its unit locks it gives up at the bound.
    #[test]
    fn only_a_shared_build_directory_gives_up_the_queue_wait() {
        let vectors = include_str!("🧪️tests/🔐️unit-locks/🔣️.json");
        let field = |line: &str, name: &str| line.split_once(&format!("\"{name}\": ")).map(|(_, rest)| rest.trim_start_matches('"').split(['"', ',', ' ', '}']).next().unwrap_or_default().to_owned());
        let flag = |line: &str, name: &str| field(line, name).expect("authored flag") == "true";
        let rows = |key: &str| vectors.lines().filter(|line| line.contains(&format!("\"{key}\": "))).collect::<Vec<_>>();
        let (cases, waits, bounds) = (rows("environment"), rows("waitedSeconds"), rows("boundSeconds"));
        assert_eq!((cases.len(), waits.len(), bounds.len()), (4, 4, 1));
        for line in cases {
            assert_eq!(unit_locks_shared(|name| field(line, name).map(Into::into)), flag(line, "waiterPossible"), "{line}");
        }
        assert_eq!(field(bounds[0], "boundSeconds"), Some(ADMISSION_TEMPFAIL.as_secs().to_string()));
        for line in waits {
            let (mut polls, mut said) = (0, Vec::new());
            let waited = Duration::from_secs(field(line, "waitedSeconds").and_then(|seconds| seconds.parse().ok()).expect("authored wait"));
            let result = await_admission(|| { polls += 1; Ok(polls > 1) }, ADMISSION_TEMPFAIL, flag(line, "waiterPossible"), || waited, |notice| said.push(notice.to_owned()));
            assert_eq!(result.is_err(), flag(line, "givesUp"), "{line}");
            assert_eq!(said.len(), usize::from(result.is_ok() && waited >= ADMISSION_TEMPFAIL), "{line}");
        }
    }
}
