use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, thread};

const TEXTS: &str = include_str!("📖️texts/🔣️.json");

/// 🚧️ The exit code of a process that macOS keeps from its checkout (schema `Policy.exit`).
pub const EXIT: i32 = 4;
/// ⏱️ The seconds a probe waits for an answer before it names a waiting consent dialog (schema `Policy.timeoutSeconds`).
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
    let identity = identity();
    let folder = protected_folder(root, home, macos)?;
    let (cause, seconds) = match probe.outcome { Outcome::Passed => return None, Outcome::Denied => ("denied", ""), Outcome::Timeout => ("timeout", "3") };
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

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut state: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut padded = data.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 { padded.push(0); }
    padded.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in padded.chunks(64) {
        let mut w = [0u32; 64];
        for (index, word) in block.chunks(4).enumerate() { w[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]); }
        for index in 16..64 {
            let (a, b) = (w[index - 15], w[index - 2]);
            w[index] = w[index - 16].wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3)).wrapping_add(w[index - 7]).wrapping_add(b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10));
        }
        let mut v = state;
        for index in 0..64 {
            let t1 = v[7].wrapping_add(v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25)).wrapping_add((v[4] & v[5]) ^ (!v[4] & v[6])).wrapping_add(K[index]).wrapping_add(w[index]);
            let t2 = (v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22)).wrapping_add((v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]));
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (slot, value) in state.iter_mut().zip(v) { *slot = slot.wrapping_add(value); }
    }
    state.iter().map(|word| format!("{word:08x}")).collect()
}

/// 🪪️ What the launcher marker of a checkout says about the launcher file as it is now (the same reading as `launcherStateV1` of the consent module): the marker lies in `<home>/Library/Application Support/semio/access/<first 12 hex of sha-256 of the root>/launcher.json`.
pub fn launcher_identity(root: &Path, home: &Path, data_home: Option<&Path>) -> Identity {
    let access = home.join("Library/Application Support/semio/access").join(&sha256_hex(root.to_string_lossy().as_bytes())[..12]);
    let launcher = data_home.map_or_else(|| home.join(".local/share"), Path::to_path_buf).join("semio/launcher/bin/repo");
    let (Ok(marker), Ok(bytes)) = (fs::read_to_string(access.join("launcher.json")), fs::read(launcher)) else { return Identity::Unknown };
    let field = |name: &str| marker.split(&format!("\"{name}\":\"")).nth(1).and_then(|rest| rest.split('"').next()).map(str::to_owned);
    match (field("sha256"), field("root")) {
        (Some(digest), Some(owner)) if owner == root.to_string_lossy() => if digest == sha256_hex(&bytes) { Identity::Same } else { Identity::Changed },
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
        let policy = &schema["definitions"]["Policy"]["const"];
        assert_eq!(policy["exit"].as_i64(), Some(i64::from(EXIT)));
        assert_eq!(policy["timeoutSeconds"].as_u64(), Some(TIMEOUT_SECONDS));
        assert_eq!(policy["protectedFolders"], serde_json::json!(PROTECTED));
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
