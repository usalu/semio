use semio_framework_hash::{hex_lower, sha256_hex, Sha256};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, thread};

const TEXTS: &str = include_str!("📖️texts/🔣️.json");

/// 🚧️ The exit code of a process that macOS keeps from its checkout (schema `Policy.exit`).
pub const EXIT: i32 = 4;
/// ⏱️ The seconds a probe waits for an answer before it names a waiting consent dialog (schema `NativeProbePolicy.timeoutSeconds`).
pub const TIMEOUT_SECONDS: u64 = 3;
const PROTECTED: [&str; 3] = ["Documents", "Desktop", "Downloads"];

/// 🪪️ Whether the launcher that asks is the one the consent was given to: its bytes are those the marker of the checkout names (`Same`), another build (`Changed`), or never proved here (`Unknown`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Identity { Same, Changed, Unknown }

/// 🔬️ What the probe of a checkout answered: it passed, macOS refused it (`EPERM`), or nothing answered in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Passed, Denied, Timeout }

/// 📍️ The probe of a checkout: the step it reached (`start`, `read` or `write`), its outcome and the place it stopped at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe { pub step: &'static str, pub outcome: Outcome, pub place: String }

/// 🚧️ The typed fault `consent-blocked` of a door (schema `Fault`), in English and German.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub door: String, pub cause: &'static str, pub step: &'static str, pub folder: String, pub root: String, pub place: String,
    pub binary: String, pub identity: Identity, pub at_ms: u64, pub en: String, pub de: String, pub user_step_en: String, pub user_step_de: String,
}

impl Fault {
    /// 🗣️ The one line the door prints: English and German, the way every line of the build speaks.
    pub fn line(&self) -> String { format!("{} / {}", self.en, self.de) }
}

/// 🧭️ The root a door guards: the one the caller selected, else the one `discover` finds from the working directory.
pub fn gate_root(root: Option<PathBuf>, discover: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> { root.or_else(discover) }

/// 📁️ The protected folder a root lies below (`Documents`, `Desktop`, `Downloads`), `None` off macOS, for relative or foreign roots and for the home folder itself.
pub fn protected_folder(root: &Path, home: &Path, macos: bool) -> Option<&'static str> {
    if !macos || !root.is_absolute() { return None; }
    let first = root.strip_prefix(home).ok()?.components().next()?.as_os_str().to_str()?;
    PROTECTED.into_iter().find(|name| *name == first)
}

fn message(key: &str, language: &str, values: &[(&str, &str)]) -> String {
    let head = TEXTS.find(&format!("\"resident.consent-blocked-{key}\"")).expect("catalog key");
    let from = head + TEXTS[head..].find(&format!("\"{language}\": \"")).expect("catalog language") + language.len() + 5;
    let (mut text, mut escaped) = (String::new(), false);
    for character in TEXTS[from..].chars() {
        match (escaped, character) {
            (true, 'n') => { text.push('\n'); escaped = false; }
            (true, other) => { text.push(other); escaped = false; }
            (false, '\\') => escaped = true,
            (false, '"') => break,
            (false, other) => text.push(other),
        }
    }
    values.iter().fold(text, |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

/// 🚪️ The fault of a door that macOS keeps from `root`, or `None` when nothing blocks it: pure, the probe is given.
/// @see ./🧬️schema/🔣️.json
pub fn decide(root: &Path, home: &Path, macos: bool, door: &str, binary: &str, identity: Identity, at_ms: u64, probe: &Probe) -> Option<Fault> {
    decide_with_identity(root, home, macos, door, binary, || identity, at_ms, probe)
}

fn decide_with_identity(root: &Path, home: &Path, macos: bool, door: &str, binary: &str, identity: impl FnOnce() -> Identity, at_ms: u64, probe: &Probe) -> Option<Fault> {
    let folder = protected_folder(root, home, macos)?;
    let (cause, seconds) = match probe.outcome { Outcome::Passed => return None, Outcome::Denied => ("denied", ""), Outcome::Timeout => ("timeout", "3") };
    let identity = identity();
    let root_text = root.to_string_lossy();
    let say = |language: &str| {
        let part = message(&format!("part-{}", probe.step), language, &[]);
        message(cause, language, &[("binary", binary), ("folder", folder), ("place", probe.place.as_str()), ("root", root_text.as_ref()), ("door", door), ("seconds", seconds), ("step", part.as_str())])
    };
    let user = |language: &str| message("step", language, &[("folder", folder), ("binary", binary)]);
    let (en, de) = (say("en"), say("de"));
    Some(Fault { door: door.into(), cause, step: probe.step, folder: folder.into(), root: root_text.into_owned(), place: probe.place.clone(), binary: binary.into(), identity, at_ms, en, de, user_step_en: user("en"), user_step_de: user("de") })
}

/// 🔬️ Probes a root with the identity of this process: the metadata of the root, then one entry of its listing; `EPERM` is denied, no answer within `TIMEOUT_SECONDS` is a timeout, every other error passes.
pub fn probe(root: &Path) -> Probe {
    let (sender, receiver) = mpsc::channel();
    let reached = Arc::new(AtomicU8::new(0));
    let (path, mark) = (root.to_path_buf(), Arc::clone(&reached));
    thread::spawn(move || {
        let answer = fs::metadata(&path).and_then(|_| { mark.store(1, Ordering::SeqCst); fs::read_dir(&path).map(|mut entries| { entries.next(); }) });
        let _ = sender.send(answer.err().and_then(|error| error.raw_os_error()) == Some(1));
    });
    let step = |reached: &AtomicU8| if reached.load(Ordering::SeqCst) == 0 { "start" } else { "read" };
    let outcome = match receiver.recv_timeout(Duration::from_secs(TIMEOUT_SECONDS)) { Ok(true) => Outcome::Denied, Ok(false) => Outcome::Passed, Err(_) => Outcome::Timeout };
    Probe { step: step(&reached), outcome, place: root.to_string_lossy().into_owned() }
}

fn launcher_digest(path: &Path) -> std::io::Result<String> {
    let mut input = BufReader::with_capacity(64 * 1024, fs::File::open(path)?);
    let mut hash = Sha256::new();
    loop {
        let bytes = input.fill_buf()?;
        if bytes.is_empty() { break; }
        hash.update(bytes);
        let count = bytes.len();
        input.consume(count);
    }
    Ok(hex_lower(&hash.finalize()))
}

/// 🪪️ What the launcher marker of a checkout says about the launcher file as it is now (the same reading as `launcherStateV1` of the consent module): the marker lies in `<home>/Library/Application Support/semio/access/<first 12 hex of sha-256 of the root>/launcher.json`.
pub fn launcher_identity(root: &Path, home: &Path, data_home: Option<&Path>) -> Identity {
    let access = home.join("Library/Application Support/semio/access").join(&sha256_hex(root.to_string_lossy().as_bytes())[..12]);
    let launcher = data_home.map_or_else(|| home.join(".local/share"), Path::to_path_buf).join("semio/launcher/bin/repo");
    const MARKER_LIMIT: u64 = 64 * 1024;
    let Ok(source) = fs::File::open(access.join("launcher.json")) else { return Identity::Unknown };
    let mut marker = String::new();
    if source.take(MARKER_LIMIT + 1).read_to_string(&mut marker).is_err() || marker.len() as u64 > MARKER_LIMIT {
        return Identity::Unknown;
    }
    let field = |name: &str| marker.split(&format!("\"{name}\":\"")).nth(1).and_then(|rest| rest.split('"').next()).map(str::to_owned);
    match (field("sha256"), field("root")) {
        (Some(digest), Some(owner)) if owner == root.to_string_lossy() => match launcher_digest(&launcher) {
            Ok(actual) if actual == digest => Identity::Same,
            Ok(_) => Identity::Changed,
            Err(_) => Identity::Unknown,
        },
        _ => Identity::Unknown,
    }
}

/// 🚪️ The consent door of a process: on macOS and only for a root below a protected folder of the home folder it probes the root and answers the fault, else `None` at no cost.
pub fn gate(root: &Path, door: &str) -> Option<Fault> {
    let home = PathBuf::from(env::var_os("HOME")?);
    protected_folder(root, &home, cfg!(target_os = "macos"))?;
    let outcome = probe(root);
    let binary = env::current_exe().ok().and_then(|path| path.file_name().map(|name| name.to_string_lossy().into_owned())).unwrap_or_else(|| "repo".into());
    let at_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
    decide_with_identity(root, &home, true, door, &binary, || launcher_identity(root, &home, env::var_os("XDG_DATA_HOME").map(PathBuf::from).as_deref()), at_ms, &outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn corpus() -> Vec<Value> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../🧪️tests/🚧️consent-blocked/🔣️.json");
        serde_json::from_str(&fs::read_to_string(path).expect("shared vectors")).expect("vectors are json")
    }

    fn text<'a>(value: &'a Value, name: &str) -> &'a str { value[name].as_str().expect("string") }

    #[test]
    fn launcher_identity_matches_the_shared_file_across_multiple_reads() {
        struct Scratch(PathBuf);
        impl Drop for Scratch {
            fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
        }
        let values: Value = serde_json::from_str(include_str!("../../🧪️tests/🚧️consent-blocked/identity-collection.json")).unwrap();
        let data = &values["launcherFile"];
        let home = Scratch(env::temp_dir().join(format!("repo-consent-file-{}", std::process::id())));
        let root = Path::new("/fixture/work");
        let text = root.to_str().unwrap();
        let access = home.0.join("Library/Application Support/semio/access").join(&sha256_hex(text.as_bytes())[..12]);
        let launcher = home.0.join(".local/share/semio/launcher/bin/repo");
        fs::create_dir_all(&access).unwrap();
        fs::create_dir_all(launcher.parent().unwrap()).unwrap();
        let payload = vec![data["byte"].as_u64().unwrap() as u8; data["repeat"].as_u64().unwrap() as usize];
        fs::write(&launcher, &payload).unwrap();
        fs::write(access.join("launcher.json"), serde_json::json!({"root":text,"sha256":data["sha256"]}).to_string()).unwrap();
        assert_eq!(launcher_identity(root, &home.0, None), Identity::Same);
        fs::write(&launcher, &payload[1..]).unwrap();
        assert_eq!(launcher_identity(root, &home.0, None), Identity::Changed);
    }

    #[test]
    fn launcher_identity_is_observed_only_for_a_blocked_protected_door() {
        let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🚧️consent-blocked/identity-collection.json")).unwrap();
        let data = corpus();
        for row in cases["cases"].as_array().unwrap() {
            let case = &data[row["case"].as_u64().unwrap() as usize];
            assert_eq!(row["outcome"], case["probe"]["outcome"]);
            assert_eq!(row["identity"], case["identity"]);
            let probe = Probe {
                step: ["start", "read", "write"].into_iter().find(|step| *step == text(&case["probe"], "step")).unwrap(),
                outcome: match text(row, "outcome") { "ok" => Outcome::Passed, "denied" => Outcome::Denied, _ => Outcome::Timeout },
                place: text(&case["probe"], "place").into(),
            };
            let identity = match text(row, "identity") { "same" => Identity::Same, "changed" => Identity::Changed, _ => Identity::Unknown };
            let reads = std::cell::Cell::new(0);
            let root = Path::new(text(case, "root"));
            let home = Path::new(text(case, "home"));
            let macos = case["platform"] == "darwin";
            let door = text(case, "door");
            let binary = text(case, "binary");
            let at = case["atMs"].as_u64().unwrap();
            let found = decide_with_identity(root, home, macos, door, binary, || { reads.set(reads.get() + 1); identity }, at, &probe);
            assert_eq!(reads.get(), row["identityReads"].as_u64().unwrap(), "{row}");
            assert_eq!(found, decide(root, home, macos, door, binary, identity, at, &probe));
        }
    }

    #[test]
    fn every_shared_vector_decides_as_stored() {
        for case in corpus() {
            let probe = Probe {
                step: ["start", "read", "write"].into_iter().find(|step| *step == text(&case["probe"], "step")).expect("step"),
                outcome: match text(&case["probe"], "outcome") { "denied" => Outcome::Denied, "timeout" => Outcome::Timeout, _ => Outcome::Passed },
                place: text(&case["probe"], "place").into(),
            };
            let identity = match text(&case, "identity") { "same" => Identity::Same, "changed" => Identity::Changed, _ => Identity::Unknown };
            let found = decide(Path::new(text(&case, "root")), Path::new(text(&case, "home")), text(&case, "platform") == "darwin", text(&case, "door"), text(&case, "binary"), identity, case["atMs"].as_u64().unwrap(), &probe);
            let name = text(&case, "name");
            match (&case["expect"], found) {
                (Value::Null, None) => {}
                (expected, Some(fault)) if !expected.is_null() => {
                    assert_eq!(fault.cause, text(expected, "cause"), "{name}");
                    assert_eq!(fault.folder, text(expected, "folder"), "{name}");
                    assert_eq!(fault.place, text(expected, "place"), "{name}");
                    assert_eq!(fault.en, text(expected, "en"), "{name}");
                    assert_eq!(fault.de, text(expected, "de"), "{name}");
                    assert_eq!(fault.user_step_en, text(&expected["userStep"], "en"), "{name}");
                    assert_eq!(fault.user_step_de, text(&expected["userStep"], "de"), "{name}");
                    assert_eq!(fault.at_ms, expected["atMs"].as_u64().unwrap(), "{name}");
                }
                (expected, found) => panic!("{name}: expected {expected}, found {found:?}"),
            }
        }
    }

    #[test]
    fn the_numbers_are_those_of_the_schema() {
        let schema: Value = serde_json::from_str(&fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧬️schema/🔣️.json")).unwrap()).unwrap();
        let definitions = &schema["definitions"];
        let native = &definitions["NativeProbePolicy"]["const"];
        assert_eq!(definitions["Policy"]["const"]["exit"].as_i64(), Some(i64::from(EXIT)));
        assert_eq!(native["timeoutSeconds"].as_u64(), Some(TIMEOUT_SECONDS));
        assert_eq!(native["protectedFolders"], serde_json::json!(PROTECTED));
    }

    #[test]
    fn sha256_matches_the_published_vectors() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn the_line_speaks_both_languages_and_a_missing_root_passes_the_probe() {
        let probe = probe(Path::new("/nonexistent-consent-door-root"));
        assert_eq!(probe.outcome, Outcome::Passed);
        let fault = decide(Path::new("/Users/dev/Documents/x"), Path::new("/Users/dev"), true, "cli", "repo", Identity::Same, 1, &Probe { step: "read", outcome: Outcome::Denied, place: "/Users/dev/Documents/x".into() }).unwrap();
        assert!(fault.line().contains(" / ") && fault.line().starts_with("macOS blocks"));
        assert_eq!(gate_root(None, || Some("/r".into())), Some(PathBuf::from("/r")));
        assert_eq!(gate_root(Some("/a".into()), || Some("/b".into())), Some(PathBuf::from("/a")));
    }
}
