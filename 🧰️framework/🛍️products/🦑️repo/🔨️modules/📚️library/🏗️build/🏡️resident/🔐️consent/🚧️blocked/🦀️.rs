//! 🚧️ The consent door of the native entry: a bounded read of one file of the protected checkout plus a write below `.cache`, run by a throwaway shell that has the access of the door, ends within a bound with `ok`, `denied` (EPERM) or `timeout` (a consent dialog parks the call and nothing ends it); a blocked door ends with the typed fault `consent-blocked` in English and German that names the binary to give the consent to and the one step to take. The same vectors as the TypeScript door (`../🧪️tests/🚧️consent-blocked/🔣️.json`) pin both.
//! @see ./🧬️schema/🔣️.json the policy, the verdict and the fault
//! @see ./📖️texts/🔣️.json the six messages of the fault (the TypeScript suite pins them equal to the shared catalog)
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const CATALOG: &str = include_str!("📖️texts/🔣️.json");
const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

fn policy() -> Value { serde_json::from_str::<Value>(SCHEMA).expect("consent door schema")["definitions"]["Policy"]["const"].clone() }

/// 🧭️ What the probe found, in the words of the listing probes: nothing to ask (`Unprotected`), access (`Ok`), a refusal (`Denied`) or a call that never returned (`Waiting`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Unprotected, Ok, Denied, Waiting }

/// 🧭️ Why a door is blocked: the system answered EPERM, or the call did not return within the bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause { Denied, Timeout }

/// 🔎️ What the probe found: the state, the protected folder, and for a blocked door the cause, the part that was refused or hung and its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict { pub state: State, pub folder: String, pub cause: Option<Cause>, pub step: Option<&'static str>, pub place: Option<String> }

/// 🙋️ The typed fault `consent-blocked`: the data of the refusal and its texts in both languages (exit status 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault { pub door: String, pub cause: Cause, pub step: &'static str, pub folder: String, pub root: PathBuf, pub place: String, pub binary: PathBuf, pub identity: String, pub en: String, pub de: String, pub user_step_en: String, pub user_step_de: String }

fn verdict(state: State, folder: &str) -> Verdict { Verdict { state, folder: folder.into(), cause: None, step: None, place: None } }

fn blocked(cause: Cause, step: &'static str, root: &Path, folder: &str) -> Verdict {
    let policy = policy();
    let place = match step {
        "read" => root.join(policy["readFile"].as_str().unwrap()),
        "write" => root.join(policy["writeDirectory"].as_str().unwrap()),
        _ => root.to_path_buf(),
    };
    Verdict { state: if cause == Cause::Denied { State::Denied } else { State::Waiting }, folder: folder.into(), cause: Some(cause), step: Some(step), place: Some(place.to_string_lossy().into_owned()) }
}

/// 🧭️ The protected folder a checkout lies below on macOS (`Documents`, `Desktop`, `Downloads`), nothing everywhere else.
pub fn protected_folder(root: &Path, home: &Path, macos: bool) -> Option<&'static str> {
    if !macos || !root.is_absolute() { return None; }
    let first = root.strip_prefix(home).ok()?.components().next()?.as_os_str().to_str()?.to_owned();
    ["Documents", "Desktop", "Downloads"].into_iter().find(|folder| *folder == first)
}

/// 🔬️ Judges what the probe reported: an EPERM of the read or of the write is `Denied` (the answer of the consent), everything else is no access problem.
pub fn judge(read: &str, write: &str, root: &Path, folder: &str) -> Verdict {
    for (step, code) in [("read", read), ("write", write)] {
        if code == "EPERM" { return blocked(Cause::Denied, step, root, folder); }
    }
    verdict(State::Ok, folder)
}

/// ⏳️ The verdict of a probe that did not finish within the bound, naming the last part it announced.
pub fn timeout_verdict(announced: &[&str], root: &Path, folder: &str) -> Verdict {
    let step = match announced.last() { Some(&"read") => "read", Some(&"write") => "write", _ => "start" };
    blocked(Cause::Timeout, step, root, folder)
}

/// 🪪️ The binary macOS judges the consent for: a generation directory (`.../semio/repo/g/<hash>/repo`) changes with every install and the consent of an ad-hoc signed binary is bound to its code directory hash, so the stable public entry is named instead; every other path is its own binary.
pub fn responsible_binary(executable: &Path, home: &Path) -> PathBuf {
    let parts: Vec<&str> = executable.components().filter_map(|part| part.as_os_str().to_str()).collect();
    let [.., semio, repo, generation, hash, file] = parts.as_slice() else { return executable.to_path_buf(); };
    let hashed = hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    let named = matches!(*file, "repo" | "repo.exe");
    if *semio == "semio" && *repo == "repo" && *generation == "g" && hashed && named {
        policy()["publicEntry"].as_array().unwrap().iter().fold(home.to_path_buf(), |path, part| path.join(part.as_str().unwrap()))
    } else { executable.to_path_buf() }
}

fn say(key: &str, language: &str, fields: &[(&str, String)]) -> String {
    let catalog: Value = serde_json::from_str(CATALOG).expect("build text catalog");
    let mut text = catalog["messages"][key][language].as_str().unwrap_or_default().to_owned();
    for (name, value) in fields { text = text.replace(&format!("{{{name}}}"), value); }
    text
}

/// 🙋️ The typed fault of a blocked verdict, with the text and the one user step in English and German; `None` for a verdict that is not blocked.
pub fn fault(verdict: &Verdict, root: &Path, binary: &Path, door: &str, identity: &str, timeout_milliseconds: u64) -> Option<Fault> {
    let (cause, step) = (verdict.cause?, verdict.step.unwrap_or("start"));
    let key = if cause == Cause::Denied { "resident.consent-blocked-denied" } else { "resident.consent-blocked-timeout" };
    let place = verdict.place.clone().unwrap_or_else(|| root.to_string_lossy().into_owned());
    let text = |name: &str, language: &str| {
        let part = say(&format!("resident.consent-blocked-part-{step}"), language, &[]);
        say(name, language, &[("binary", binary.to_string_lossy().into_owned()), ("folder", verdict.folder.clone()), ("root", root.to_string_lossy().into_owned()), ("place", place.clone()), ("door", door.into()), ("seconds", timeout_milliseconds.div_ceil(1000).to_string()), ("step", part)])
    };
    Some(Fault { door: door.into(), cause, step, folder: verdict.folder.clone(), root: root.to_path_buf(), place: place.clone(), binary: binary.to_path_buf(), identity: identity.into(), en: text(key, "en"), de: text(key, "de"), user_step_en: text("resident.consent-blocked-step", "en"), user_step_de: text("resident.consent-blocked-step", "de") })
}

impl Fault {
    /// 🗣️ The refusal as one line in both languages, the way the entry prints it (no language is assumed).
    pub fn line(&self) -> String { format!("{} / {}", self.en, self.de) }
}

fn script() -> String {
    let policy = policy();
    let (file, bytes, directory, name) = (policy["readFile"].as_str().unwrap(), policy["readBytes"].as_u64().unwrap(), policy["writeDirectory"].as_str().unwrap(), policy["writeName"].as_str().unwrap());
    format!(
        "r=\"$1/{file}\"; d=\"$1/{directory}\"; f=\"$d/{name}-$$\"; echo at:read\n\
         e=$(head -c {bytes} -- \"$r\" 2>&1 >/dev/null); s=$?\n\
         if [ $s -eq 0 ]; then rs=ok; else case \"$e\" in *\"Operation not permitted\"*) rs=EPERM;; *\"No such file\"*) rs=ENOENT;; *\"ermission denied\"*) rs=EACCES;; *) rs=EUNKNOWN;; esac; fi\n\
         echo at:write\n\
         e=$(mkdir -p -- \"$d\" 2>&1 && {{ : > \"$f\"; }} 2>&1); s=$?\n\
         rm -f -- \"$f\" 2>/dev/null\n\
         if [ $s -eq 0 ]; then ws=ok; else case \"$e\" in *\"Operation not permitted\"*) ws=EPERM;; *\"No such file\"*) ws=ENOENT;; *\"ermission denied\"*) ws=EACCES;; *) ws=EUNKNOWN;; esac; fi\n\
         echo done:$rs:$ws\n"
    )
}

fn run(shell: &str, text: &str, root: &Path, folder: &str, timeout: Duration) -> Verdict {
    let Ok(mut child) = Command::new(shell).args(["-c", text, "sh"]).arg(root).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return verdict(State::Ok, folder); };
    let Some(output) = child.stdout.take() else { return verdict(State::Ok, folder); };
    let (sender, receiver) = mpsc::channel::<String>();
    std::thread::spawn(move || { for line in BufReader::new(output).lines().map_while(Result::ok) { if sender.send(line).is_err() { break; } } });
    let (deadline, mut announced) = (Instant::now() + timeout, Vec::<String>::new());
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match receiver.recv_timeout(remaining) {
            Ok(line) => {
                if let Some(step) = line.strip_prefix("at:") { announced.push(step.to_owned()); }
                else if let Some(rest) = line.strip_prefix("done:") {
                    let _ = child.wait();
                    let (read, write) = rest.split_once(':').unwrap_or(("ok", "ok"));
                    return judge(read, write, root, folder);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = child.kill();
                drop(child);
                let steps: Vec<&str> = announced.iter().map(String::as_str).collect();
                return timeout_verdict(&steps, root, folder);
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => { let _ = child.wait(); return verdict(State::Ok, folder); }
        }
    }
}

/// 🚪️ Probes the checkout the way the work reads and writes it and never blocks: a throwaway shell reads the first bytes of one file and writes below `.cache`; an EPERM is `Denied`, a shell that has not answered within the bound is `Timeout` (it is killed and never awaited, it may stay parked until the dialog is answered), a shell that cannot start proves nothing and is `Ok`; a checkout that needs no consent is not touched.
pub fn probe(root: &Path, home: &Path, macos: bool, timeout: Duration) -> Verdict {
    match protected_folder(root, home, macos) {
        None => verdict(State::Unprotected, ""),
        Some(folder) => run("/bin/sh", &script(), root, folder, timeout),
    }
}

/// 🕰️ The bound of the probe: the environment value when it is a whole number of at least 50 ms, else the schema's.
pub fn window(environment: Option<&str>) -> Duration {
    let policy = policy();
    let value = environment.and_then(|text| text.parse::<u64>().ok()).filter(|value| *value >= 50).unwrap_or_else(|| policy["timeoutMilliseconds"].as_u64().unwrap());
    Duration::from_millis(value)
}

/// 🧭️ The checkout the gate probes: the root a prefix argument selected, else the one discovered from the working directory (found only when none was selected, so a prefixed command never walks); `None` when the command runs outside any checkout.
pub fn gate_root(selected: Option<PathBuf>, discover: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> { selected.or_else(discover) }

/// 🚪️ The gate of the native entry: probes the checkout once per command tree (the environment marker `SEMIO_CONSENT_BLOCKED_PROBED` names the checkout that passed) and answers the fault of a blocked door; the binary named is the stable public entry, never the generation directory.
pub fn gate(root: &Path, door: &str) -> Option<Fault> {
    let marker = "SEMIO_CONSENT_BLOCKED_PROBED";
    if std::env::var_os(marker).is_some_and(|value| value == root.as_os_str()) { return None; }
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let timeout = window(std::env::var("SEMIO_CONSENT_BLOCKED_MS").ok().as_deref());
    let found = probe(root, &home, cfg!(target_os = "macos"), timeout);
    match found.state {
        State::Unprotected => None,
        State::Ok => { std::env::set_var(marker, root); None }
        State::Denied | State::Waiting => {
            let binary = responsible_binary(&std::env::current_exe().ok()?, &home);
            fault(&found, root, &binary, door, "unknown", timeout.as_millis() as u64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corpus() -> Value {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../🧪️tests/🚧️consent-blocked/🔣️.json");
        serde_json::from_str(&std::fs::read_to_string(file).expect("shared consent vectors")).unwrap()
    }
    fn text<'a>(value: &'a Value, key: &str) -> &'a str { value[key].as_str().unwrap() }

    fn shown(verdict: &Verdict) -> Value {
        let mut row = serde_json::json!({"state": match verdict.state { State::Unprotected => "unprotected", State::Ok => "ok", State::Denied => "denied", State::Waiting => "waiting" }, "folder": verdict.folder});
        if let Some(cause) = verdict.cause { row["cause"] = Value::from(if cause == Cause::Denied { "denied" } else { "timeout" }); }
        if let Some(step) = verdict.step { row["step"] = Value::from(step); }
        if let Some(place) = &verdict.place { row["place"] = Value::from(place.as_str()); }
        if matches!(verdict.state, State::Denied | State::Waiting) { row["error"] = Value::from(if verdict.cause == Some(Cause::Denied) { "EPERM" } else { "no answer" }); }
        row
    }

    #[test]
    fn the_children_answers_are_judged_like_the_typescript_door() {
        let corpus = corpus();
        let root = PathBuf::from(text(&corpus, "root"));
        for row in corpus["judge"].as_array().unwrap() {
            let message = &row["message"];
            assert_eq!(shown(&judge(text(message, "read"), text(message, "write"), &root, "Documents")), row["expect"], "{}", text(row, "name"));
        }
    }

    #[test]
    fn a_call_that_never_returns_is_a_timeout_naming_its_step() {
        let corpus = corpus();
        let root = PathBuf::from(text(&corpus, "root"));
        for row in corpus["hang"].as_array().unwrap() {
            let announced: Vec<&str> = row["announced"].as_array().unwrap().iter().map(|step| step.as_str().unwrap()).collect();
            assert_eq!(shown(&timeout_verdict(&announced, &root, "Documents")), row["expect"], "{}", text(row, "name"));
        }
    }

    #[test]
    fn a_checkout_that_needs_no_consent_is_unprotected() {
        let corpus = corpus();
        let home = PathBuf::from(text(&corpus, "home"));
        for row in corpus["unprotected"].as_array().unwrap() {
            let macos = text(row, "platform") == "darwin";
            assert_eq!(protected_folder(Path::new(text(row, "root")), &home, macos), None, "{}", text(row, "name"));
        }
        assert_eq!(protected_folder(Path::new(text(&corpus, "root")), &home, true), Some("Documents"));
    }

    #[test]
    fn a_generation_directory_never_names_the_binary_the_stable_entry_does() {
        let corpus = corpus();
        let home = PathBuf::from(text(&corpus, "home"));
        for row in corpus["binary"].as_array().unwrap() {
            assert_eq!(responsible_binary(Path::new(text(row, "executable")), &home), PathBuf::from(text(row, "expect")), "{}", text(row, "name"));
        }
    }

    #[test]
    fn the_fault_names_the_binary_the_cause_and_the_one_step_in_both_languages() {
        let corpus = corpus();
        let root = PathBuf::from(text(&corpus, "root"));
        for row in corpus["fault"].as_array().unwrap() {
            let given = &row["verdict"];
            let found = if given["cause"] == "denied" { blocked(Cause::Denied, if given["step"] == "read" { "read" } else { "write" }, &root, "Documents") } else { blocked(Cause::Timeout, if given["step"] == "read" { "read" } else if given["step"] == "write" { "write" } else { "start" }, &root, "Documents") };
            assert_eq!(found.place.as_deref(), Some(text(given, "place")), "{}", text(row, "name"));
            let made = fault(&found, &root, Path::new(text(row, "binary")), text(row, "door"), text(row, "identity"), row["timeoutMilliseconds"].as_u64().unwrap()).unwrap();
            let expect = &row["expect"];
            assert_eq!(made.en, text(expect, "en"), "{}", text(row, "name"));
            assert_eq!(made.de, text(expect, "de"), "{}", text(row, "name"));
            assert_eq!(made.user_step_en, text(expect, "userStepEn"));
            assert_eq!(made.user_step_de, text(expect, "userStepDe"));
            assert!(made.line().contains(" / "));
        }
        assert!(fault(&verdict(State::Ok, "Documents"), &root, Path::new("/b"), "cli", "unknown", 8000).is_none());
    }

    #[test]
    fn a_command_without_a_prefix_gates_the_discovered_root_and_a_prefixed_one_never_discovers() {
        let found = PathBuf::from("/Users/worker/Documents/semio");
        assert_eq!(gate_root(None, || Some(found.clone())), Some(found.clone()));
        assert_eq!(gate_root(None, || None), None);
        let chosen = PathBuf::from("/Users/worker/Desktop/other");
        assert_eq!(gate_root(Some(chosen.clone()), || panic!("discovered although a root was selected")), Some(chosen));
    }

    #[test]
    fn the_bound_is_the_schemas_and_an_environment_value_of_at_least_50_ms_replaces_it() {
        assert_eq!(window(None), Duration::from_millis(8000));
        assert_eq!(window(Some("250")), Duration::from_millis(250));
        for bad in ["10", "soon", ""] { assert_eq!(window(Some(bad)), Duration::from_millis(8000), "{bad}"); }
    }

    #[test]
    fn a_shell_that_reports_eperm_is_denied_at_once_and_one_that_hangs_is_a_timeout() {
        let root = PathBuf::from("/Users/worker/Documents/semio");
        let began = Instant::now();
        let denied = run("/bin/sh", "echo at:read; echo done:EPERM:ok", &root, "Documents", Duration::from_secs(20));
        assert_eq!((denied.cause, denied.step), (Some(Cause::Denied), Some("read")));
        assert!(began.elapsed() < Duration::from_secs(10));
        let hung = run("/bin/sh", "echo at:read; echo at:write; sleep 30", &root, "Documents", Duration::from_millis(300));
        assert_eq!((hung.cause, hung.step), (Some(Cause::Timeout), Some("write")));
        let silent = run("/bin/sh", "sleep 30", &root, "Documents", Duration::from_millis(300));
        assert_eq!((silent.cause, silent.step), (Some(Cause::Timeout), Some("start")));
        let gone = run("/bin/sh", "exit 1", &root, "Documents", Duration::from_secs(20));
        assert_eq!(gone.state, State::Ok);
        assert_eq!(run("/nonexistent/shell", "true", &root, "Documents", Duration::from_secs(1)).state, State::Ok);
    }

    #[test]
    fn the_real_probe_reads_and_writes_a_readable_checkout_and_leaves_nothing_behind() {
        let home = std::env::temp_dir().join(format!("consent-door-{}", std::process::id()));
        let checkout = home.join("Documents").join("semio");
        std::fs::create_dir_all(&checkout).unwrap();
        std::fs::write(checkout.join("package.json"), "{}").unwrap();
        let found = probe(&checkout, &home, true, Duration::from_secs(20));
        assert_eq!(found.state, State::Ok);
        assert_eq!(std::fs::read_dir(checkout.join(".cache")).unwrap().count(), 0);
        assert_eq!(probe(&checkout, &home, false, Duration::from_secs(1)).state, State::Unprotected);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
