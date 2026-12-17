//! 🚪 Refuses a raw compiler ingress before it creates anything: the `rustc` ingress script of `.cargo/config.toml` (a Cargo run without the repository launcher) and a `repo` compiler wrapper without the grant marker of `repo cargo` (`RUSTC` overridden by hand). The refusal names the exact `repo cargo` command of the Cargo run that is its parent, in English and German, so an agent never starts a Cargo process the host-capacity warden cancels.
//! @see ./🔣️policy.json
//! @see ./🧪️tests/🚫️raw-cargo/🔣️.json

use serde_json::Value;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️policy.json")).expect("compiler ingress policy"));

fn text(key: &str) -> &'static str { POLICY[key].as_str().expect("compiler ingress policy text") }

/// 🛂 Whether the first operand is a compiler program the grant marker admits (`rustc`, `clippy-driver`, with any directory or `.exe`).
fn compiler(program: &str) -> bool {
    let name = Path::new(program).file_stem().and_then(OsStr::to_str);
    POLICY["compilers"].as_array().is_some_and(|names| names.iter().any(|candidate| name == candidate.as_str()))
}

/// 🛂 The decision: the authored ingress script is always refused, a compiler program only without the grant `repo cargo` exports.
pub fn refuses(program: &OsStr, granted: bool) -> bool {
    let raw = program.to_string_lossy();
    let normalized;
    let program = if raw.contains('\\') {
        normalized = raw.replace('\\', "/");
        normalized.as_str()
    } else {
        raw.as_ref()
    };
    program.ends_with(text("program")) || (!granted && compiler(program))
}

/// 🔤 One argument of the hint as the shell of the platform reads it back as a single word.
pub fn quote(argument: &str, windows: bool) -> String {
    if !argument.is_empty() && argument.chars().all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c)) { return argument.to_string(); }
    if windows { format!("\"{}\"", argument.replace('"', "\\\"")) } else { format!("'{}'", argument.replace('\'', "'\\''")) }
}

/// 🧭 The `repo cargo` command that replaces the Cargo run `parent` (its argv): the same arguments behind `--`, a leading `+toolchain` dropped; a parent that is not Cargo, or unreadable, leaves the placeholder.
pub fn command(parent: Option<&[String]>, windows: bool) -> String {
    let arguments: Vec<&String> = parent
        .filter(|argv| argv.first().is_some_and(|program| Path::new(&program.replace('\\', "/")).file_stem().is_some_and(|name| name == "cargo")))
        .map(|argv| argv[1..].iter().skip_while(|argument| argument.starts_with('+')).collect())
        .unwrap_or_default();
    let rest = if arguments.is_empty() { text("unknownArguments").to_string() } else { arguments.iter().map(|argument| quote(argument, windows)).collect::<Vec<_>>().join(" ") };
    format!("{} --store={} --configuration={} -- {}", text("launcher"), text("store"), text("configuration"), rest)
}

/// 🗣 The refusal, English then German, each followed by its hint.
pub fn message(parent: Option<&[String]>, windows: bool) -> String {
    let command = command(parent, windows);
    format!("error: {}.\n{}\nFehler: {}.\n{}", text("refusal"), text("hint").replace("{command}", &command), text("refusalDe"), text("hintDe").replace("{command}", &command))
}

/// 👪 The argv of the process that started this one, when the platform tells it cheaply.
fn parent_arguments() -> Option<Vec<String>> {
    #[cfg(unix)]
    {
        unsafe extern "C" { fn getppid() -> i32; }
        let parent = unsafe { getppid() };
        #[cfg(target_os = "linux")]
        return split_nul(&std::fs::read(format!("/proc/{parent}/cmdline")).ok()?);
        #[cfg(target_os = "macos")]
        return procargs(&process_arguments(parent)?);
        #[allow(unreachable_code)]
        { let _ = parent; None }
    }
    #[cfg(not(unix))]
    None
}

/// 🧱 The NUL-separated argv of `/proc/<pid>/cmdline`.
pub fn split_nul(bytes: &[u8]) -> Option<Vec<String>> {
    let arguments: Vec<String> = bytes.split(|byte| *byte == 0).map(|part| String::from_utf8_lossy(part).into_owned()).collect();
    let arguments = if arguments.last().is_some_and(String::is_empty) { arguments[..arguments.len() - 1].to_vec() } else { arguments };
    (!arguments.is_empty()).then_some(arguments)
}

/// 🧱 The argv inside a macOS `KERN_PROCARGS2` buffer: the `argc` word, the executable path, its NUL padding, then `argc` NUL-terminated arguments.
pub fn procargs(buffer: &[u8]) -> Option<Vec<String>> {
    let count = u32::from_ne_bytes(buffer.get(..4)?.try_into().ok()?) as usize;
    let rest = &buffer[4..];
    let start = rest.iter().position(|byte| *byte == 0)?;
    let rest = &rest[start..];
    let rest = &rest[rest.iter().position(|byte| *byte != 0)?..];
    let arguments: Vec<String> = rest.split(|byte| *byte == 0).take(count).map(|part| String::from_utf8_lossy(part).into_owned()).collect();
    (arguments.len() == count && count > 0).then_some(arguments)
}

#[cfg(target_os = "macos")]
fn process_arguments(pid: i32) -> Option<Vec<u8>> {
    unsafe extern "C" { fn sysctl(name: *const i32, length: u32, old: *mut u8, old_length: *mut usize, new: *const u8, new_length: usize) -> i32; }
    let name = [1, 49, pid];
    let mut size = 0usize;
    if unsafe { sysctl(name.as_ptr(), 3, std::ptr::null_mut(), &mut size, std::ptr::null(), 0) } != 0 || size == 0 { return None; }
    let mut buffer = vec![0u8; size];
    if unsafe { sysctl(name.as_ptr(), 3, buffer.as_mut_ptr(), &mut size, std::ptr::null(), 0) } != 0 { return None; }
    buffer.truncate(size);
    Some(buffer)
}

/// 🚪 Serves a raw compiler ingress refusal from the first operand before CLI routing.
pub fn try_run(program: Option<&OsStr>) -> Option<i32> {
    let program = program?;
    let granted = std::env::var_os(text("grantVariable")).is_some_and(|value| value == "1");
    if !refuses(program, granted) { return None; }
    eprintln!("{}", message(parent_arguments().as_deref(), cfg!(windows)));
    Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    static VECTORS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧪️tests/🚫️raw-cargo/🔣️.json")).expect("raw cargo vectors"));

    fn strings(value: &Value) -> Vec<String> { value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_string()).collect() }

    #[test]
    fn decides_admit_or_refuse() {
        for row in VECTORS["decisions"].as_array().unwrap() {
            let program = row["program"].as_str().unwrap().replace("{ingress}", text("program"));
            let args: Vec<String> = std::iter::once(program).chain(strings(&row["rest"])).collect();
            assert_eq!(refuses(OsStr::new(&args[0]), row["granted"].as_bool().unwrap()), row["refused"].as_bool().unwrap(), "{}", row["name"]);
        }
        assert_eq!(try_run(None), None);
    }

    #[test]
    fn names_the_exact_repo_cargo_command() {
        for row in VECTORS["commands"].as_array().unwrap() {
            let parent = row["parent"].is_array().then(|| strings(&row["parent"]));
            assert_eq!(command(parent.as_deref(), row["windows"].as_bool().unwrap()), row["command"].as_str().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn speaks_english_and_german() {
        let parent = strings(&VECTORS["message"]["parent"]);
        let message = message(Some(&parent), false);
        for needle in strings(&VECTORS["message"]["contains"]) { assert!(message.contains(&needle), "{needle}"); }
    }

    #[test]
    fn reads_parent_arguments() {
        for row in VECTORS["procargs"].as_array().unwrap() {
            let mut buffer = (row["count"].as_u64().unwrap() as u32).to_ne_bytes().to_vec();
            buffer.extend(row["body"].as_str().unwrap().replace("\\0", "\0").bytes());
            let expected = row["argv"].is_array().then(|| strings(&row["argv"]));
            assert_eq!(procargs(&buffer), expected, "{}", row["name"]);
        }
        for row in VECTORS["cmdline"].as_array().unwrap() {
            let expected = row["argv"].is_array().then(|| strings(&row["argv"]));
            assert_eq!(split_nul(row["body"].as_str().unwrap().replace("\\0", "\0").as_bytes()), expected, "{}", row["name"]);
        }
    }

    #[test]
    fn quotes_like_the_shell() {
        for row in VECTORS["quotes"].as_array().unwrap() {
            assert_eq!(quote(row["argument"].as_str().unwrap(), row["windows"].as_bool().unwrap()), row["quoted"].as_str().unwrap(), "{}", row["argument"]);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_the_real_parent() {
        assert!(parent_arguments().is_some_and(|argv| !argv.is_empty()));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn reads_the_real_parent() {
        assert!(parent_arguments().is_some_and(|argv| !argv.is_empty()));
    }
}
