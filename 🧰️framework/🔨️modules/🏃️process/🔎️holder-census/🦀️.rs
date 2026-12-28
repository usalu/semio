//! 🔎️ The one holder census: every caller that would remove, detach or reclaim asks here who holds a file, a mount or a tree, and gets `Held`, `Free` or `Unknown`. Only a successful run that reads the asked paths and warns about nothing of theirs answers `Free`.
//! @see ./🧬️schema/🔣️.json
//! @see ./🟦️.ts

use semio_framework_io_ordered_json::Json;
use std::{collections::BTreeMap, fs, io::Read, path::{Path, PathBuf}, process::{Command, Stdio}, sync::LazyLock, thread, time::{Duration, Instant}};

static SCHEMA: LazyLock<Json> = LazyLock::new(|| Json::parse(include_str!("🧬️schema/🔣️.json")).expect("authored census schema"));
const POLL: Duration = Duration::from_millis(5);

fn constant(definition: &str, path: &[&str]) -> &'static Json {
    ["definitions", definition, "const"].iter().chain(path).try_fold(&*SCHEMA, |at, key| at.get(key)).expect("declared census value")
}

fn text(definition: &str, path: &[&str]) -> &'static str { constant(definition, path).as_str().unwrap_or_default() }

fn number(path: &[&str]) -> u64 { constant("Policy", path).as_f64().unwrap_or_default() as u64 }

/// 👤️ One process that holds what was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder { pub pid: u32, pub command: String }

/// ❓️ Why the holders are unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { NoCensus, NoProgram, Timeout, Failed, Unreadable }

impl Reason {
    /// 🔑️ The name of the reason in the schema.
    pub fn key(self) -> &'static str {
        match self { Reason::NoCensus => "no-census", Reason::NoProgram => "no-program", Reason::Timeout => "timeout", Reason::Failed => "failed", Reason::Unreadable => "unreadable" }
    }
}

/// ⚖️ The answer of the census. There is no number for "unknown": a caller has to match it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum Answer { Held(Vec<Holder>), Free, Unknown { reason: Reason, detail: String } }

/// 🎯️ What is asked: several files, one mounted filesystem, or one directory tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of { Paths, Mount, Tree }

impl Of {
    fn key(self) -> &'static str { match self { Of::Paths => "paths", Of::Mount => "mount", Of::Tree => "tree" } }
}

/// 🙋️ One question of the census.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question { pub of: Of, pub paths: Vec<String> }

impl Question {
    pub fn paths(paths: impl IntoIterator<Item = String>) -> Self { Question { of: Of::Paths, paths: paths.into_iter().collect() } }
    pub fn mount(path: impl Into<String>) -> Self { Question { of: Of::Mount, paths: vec![path.into()] } }
    pub fn tree(path: impl Into<String>) -> Self { Question { of: Of::Tree, paths: vec![path.into()] } }
}

/// 🧪️ A finished census command: exit status (`None` when it never ran or was killed) and its two streams.
#[derive(Clone, Debug, Default)]
pub struct Run { pub status: Option<i32>, pub stdout: String, pub stderr: String, pub timed_out: bool, pub missing: bool }

/// 🧾️ The one command of a question with its time and output limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation { pub program: String, pub args: Vec<String>, pub limit: Duration, pub maximum_bytes: u64 }

/// 🧾️ The command that answers a question on this platform, `None` where nothing can ask.
pub fn invocation(question: &Question, platform: &str) -> Option<Invocation> {
    if platform == "windows" { return None; }
    let program = text("Policy", &[if platform == "macos" { "darwinProgram" } else { "program" }]);
    let args = constant("Policy", &["arguments", question.of.key()]).as_array().iter().filter_map(Json::as_str).map(str::to_owned).chain(question.paths.iter().cloned()).collect();
    Some(Invocation { program: program.to_owned(), args, limit: Duration::from_millis(number(&["milliseconds", question.of.key()])), maximum_bytes: number(&["maximumBytes"]) })
}

/// 📍️ A path with its links resolved, `None` while it cannot be read.
pub fn resolved(path: &str) -> Option<String> { fs::canonicalize(path).ok().map(|found| found.to_string_lossy().into_owned()) }

fn present(path: &str) -> bool { !matches!(fs::symlink_metadata(path), Err(error) if error.kind() == std::io::ErrorKind::NotFound) }

/// 🗺️ The question as it is put to the system: a path that does not exist has no holder and is left out; with none left, the nearest existing directory above the first one is asked, so `Free` still needs a successful run. An unreachable path stays.
pub fn asked(question: &Question, exists: &dyn Fn(&str) -> bool) -> Question {
    if question.of != Of::Paths || question.paths.is_empty() { return question.clone(); }
    let kept: Vec<String> = question.paths.iter().filter(|path| exists(path)).cloned().collect();
    if !kept.is_empty() { return Question::paths(kept); }
    let first = Path::new(&question.paths[0]);
    let above = first.ancestors().skip(1).find(|up| exists(&up.to_string_lossy())).map_or_else(|| PathBuf::from("/"), Path::to_path_buf);
    Question::paths([above.to_string_lossy().into_owned()])
}

/// 🔇️ The stderr of a census without the warnings about mounts that hold none of the asked paths. A warning about a mount above an asked path stays, and so does every warning while an asked path cannot be resolved: what is unread is unknown, never free.
pub fn stderr_kept(stderr: &str, paths: &[String], real: &dyn Fn(&str) -> Option<String>) -> String {
    let lines: Vec<&str> = stderr.split('\n').filter(|line| !line.is_empty()).collect();
    if lines.is_empty() { return String::new(); }
    let Some(found) = paths.iter().map(|path| real(path)).collect::<Option<Vec<_>>>() else { return lines.join("\n") };
    let head = text("Policy", &["foreignMountWarningHead"]);
    let marker = text("Policy", &["foreignMountWarningMount"]);
    let mut foreign = false;
    lines.into_iter().filter(|line| {
        match line.strip_prefix(head).filter(|_| !head.is_empty()).and_then(|rest| rest.split_once(marker)) {
            Some((_, escaped)) => { let mount = &listed_name(escaped); let below = format!("{}/", mount.trim_end_matches('/')); foreign = !paths.iter().chain(&found).any(|path| path == mount || path.starts_with(&below)); }
            None if !line.starts_with(char::is_whitespace) => foreign = false,
            None => {}
        }
        !foreign
    }).collect::<Vec<_>>().join("\n")
}

/// 📋️ The holders of `-F pc` output (`p<pid>` starts a process, `c<command>` names it), each pid once, ascending.
pub fn holder_rows(stdout: &str) -> Vec<Holder> {
    let mut rows = BTreeMap::new();
    let mut current = None;
    for line in stdout.split('\n') {
        if let Some(pid) = line.strip_prefix('p').filter(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())).and_then(|rest| rest.parse::<u32>().ok()) {
            current = Some(pid);
            rows.entry(pid).or_insert_with(String::new);
        } else if let (Some(command), Some(pid)) = (line.strip_prefix('c'), current) {
            rows.insert(pid, command.to_owned());
        }
    }
    rows.into_iter().map(|(pid, command)| Holder { pid, command }).collect()
}

/// ⚖️ The answer of one finished run. Pure when `real` is.
pub fn judge(run: &Run, question: &Question, ignore: &dyn Fn(&Holder) -> bool, real: &dyn Fn(&str) -> Option<String>) -> Answer {
    let unknown = |reason, detail: String| Answer::Unknown { reason, detail };
    if run.missing { return unknown(Reason::NoProgram, String::new()); }
    if run.timed_out { return unknown(Reason::Timeout, String::new()); }
    let answered = run.status.is_some_and(|status| constant("Policy", &["answeredStatuses"]).as_array().iter().any(|row| row.as_f64() == Some(f64::from(status))));
    if !answered { return unknown(Reason::Failed, run.stderr.trim().to_owned()); }
    let holders: Vec<Holder> = holder_rows(&run.stdout).into_iter().filter(|holder| !ignore(holder)).collect();
    if !holders.is_empty() { return Answer::Held(holders); }
    let warned = stderr_kept(&run.stderr, &question.paths, real);
    if !warned.is_empty() { return unknown(Reason::Unreadable, warned); }
    if question.paths.iter().any(|path| real(path).is_none()) { return unknown(Reason::Unreadable, question.paths.join(" ")); }
    Answer::Free
}

fn drain(stream: Option<impl Read + Send + 'static>, maximum: u64) -> thread::JoinHandle<(String, bool)> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let Some(mut stream) = stream else { return (String::new(), false) };
        let complete = stream.by_ref().take(maximum + 1).read_to_end(&mut bytes).is_ok() && bytes.len() as u64 <= maximum;
        let _ = std::io::copy(&mut stream, &mut std::io::sink());
        (String::from_utf8_lossy(&bytes).into_owned(), !complete)
    })
}

/// 🏃️ Runs one census command within its own time and output limits; a command that exceeds either, or is cancelled, is killed and has no status.
pub fn execute(invocation: &Invocation, cancelled: &dyn Fn() -> bool) -> Run {
    let spawned = Command::new(&invocation.program).args(&invocation.args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => return Run { stderr: error.to_string(), missing: error.kind() == std::io::ErrorKind::NotFound, ..Run::default() },
    };
    let out = drain(child.stdout.take(), invocation.maximum_bytes);
    let err = drain(child.stderr.take(), invocation.maximum_bytes);
    let began = Instant::now();
    let (status, timed_out) = loop {
        match child.try_wait() {
            Ok(Some(status)) => break (status.code(), false),
            Ok(None) if began.elapsed() < invocation.limit && !cancelled() => thread::sleep(POLL),
            outcome => { let _ = child.kill(); let _ = child.wait(); break (None, outcome.is_ok() && !cancelled()); }
        }
    };
    let (stdout, out_cut) = out.join().unwrap_or_default();
    let (stderr, err_cut) = err.join().unwrap_or_default();
    Run { status: status.filter(|_| !out_cut && !err_cut), stdout, stderr, timed_out, missing: false }
}

/// 🔭️ Asks the system, within the census' own time limit.
pub fn ask(question: &Question, ignore: &dyn Fn(&Holder) -> bool, cancelled: &dyn Fn() -> bool) -> Answer {
    let question = asked(question, &present);
    match invocation(&question, std::env::consts::OS) {
        Some(invocation) => judge(&execute(&invocation, cancelled), &question, ignore, &resolved),
        None => Answer::Unknown { reason: Reason::NoCensus, detail: String::new() },
    }
}

/// 💬️ Why the holders are unknown, in both languages (`English / Deutsch`).
pub fn unknown_text(reason: Reason, detail: &str, question: &Question) -> String {
    let path = question.paths.join(" ");
    let seconds = (number(&["milliseconds", question.of.key()]) + 500) / 1000;
    ["en", "de"].iter().map(|language| text("Texts", &[reason.key(), language]).replace("<path>", &path).replace("<seconds>", &seconds.to_string()).replace("<detail>", detail)).collect::<Vec<_>>().join(" / ")
}

/// 🔤️ A name as the file system holds it: the census program writes every byte outside printable ASCII as `\xHH`.
pub fn listed_name(text: &str) -> String {
    let (given, mut bytes, mut at) = (text.as_bytes(), Vec::with_capacity(text.len()), 0);
    while at < given.len() {
        let escaped = given.get(at..at + 4).filter(|four| four.starts_with(b"\\x") && four[2..].iter().all(u8::is_ascii_hexdigit));
        match escaped.and_then(|four| u8::from_str_radix(std::str::from_utf8(&four[2..]).ok()?, 16).ok()) {
            Some(byte) => { bytes.push(byte); at += 4; }
            None => { bytes.push(given[at]); at += 1; }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// 📚️ A listing of open files that was read, or why it was not.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum Listing { Listed { stdout: String, stderr: String }, Unknown { reason: Reason, detail: String } }

impl Listing {
    /// 🔍️ Whether the listing read the asked paths: `false` when a warning about their mounts leaves them unread; with any warning an unresolvable path counts as unread.
    pub fn covers(&self, paths: &[String], real: &dyn Fn(&str) -> Option<String>) -> bool {
        matches!(self, Listing::Listed { stderr, .. } if stderr_kept(stderr, paths, real).is_empty())
    }
}

/// 🧾️ The command of the named listing on this platform, `None` where nothing can list.
pub fn listing_invocation(name: &str, values: &[(&str, &str)], platform: &str) -> Option<Invocation> {
    if platform == "windows" { return None; }
    let program = text("Policy", &[if platform == "macos" { "darwinProgram" } else { "program" }]);
    let args = constant("Policy", &["listings", name]).as_array().iter().filter_map(Json::as_str).map(|part| values.iter().fold(part.to_owned(), |text, (key, value)| text.replace(&format!("<{key}>"), value))).collect();
    Some(Invocation { program: program.to_owned(), args, limit: Duration::from_millis(number(&["listingMilliseconds"])), maximum_bytes: number(&["listingMaximumBytes"]) })
}

/// ⚖️ One finished listing: unknown unless it ran to an answered status, and for a listing of the whole machine also when it is empty.
pub fn judge_listing(name: &str, run: Run) -> Listing {
    let unknown = |reason, detail: &str| Listing::Unknown { reason, detail: detail.trim().to_owned() };
    if run.missing { return unknown(Reason::NoProgram, ""); }
    if run.timed_out { return unknown(Reason::Timeout, ""); }
    let answered = run.status.is_some_and(|status| constant("Policy", &["answeredStatuses"]).as_array().iter().any(|row| row.as_f64() == Some(f64::from(status))));
    if !answered { return unknown(Reason::Failed, &run.stderr); }
    if run.stdout.is_empty() && constant("Policy", &["wholeListings"]).as_array().iter().any(|row| row.as_str() == Some(name)) { return unknown(Reason::Failed, &run.stderr); }
    Listing::Listed { stdout: run.stdout, stderr: run.stderr }
}

/// 🔭️ Lists within the listing's own time limit.
pub fn list(name: &str, values: &[(&str, &str)], cancelled: &dyn Fn() -> bool) -> Listing {
    match listing_invocation(name, values, std::env::consts::OS) {
        Some(invocation) => judge_listing(name, execute(&invocation, cancelled)),
        None => Listing::Unknown { reason: Reason::NoCensus, detail: String::new() },
    }
}

/// 🐧️ Every path the processes of this machine stand in, have open or have mapped, from a `/proc` table. A process that ended holds nothing; one of this user that cannot be read makes the answer unknown (`Err` with the reason); one of another user that cannot be read is left out.
#[cfg(unix)]
pub fn proc_paths(table: &Path, uid: u32) -> Result<Vec<PathBuf>, (Reason, String)> {
    use std::os::unix::fs::MetadataExt;
    let entries = fs::read_dir(table).map_err(|error| (Reason::NoCensus, error.to_string()))?;
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| (Reason::Unreadable, error.to_string()))?;
        if !entry.file_name().to_string_lossy().bytes().all(|byte| byte.is_ascii_digit()) { continue; }
        let process = entry.path();
        let read = (|| -> std::io::Result<Vec<PathBuf>> {
            let mut paths = vec![fs::read_link(process.join("cwd"))?];
            for descriptor in fs::read_dir(process.join("fd"))? {
                match fs::read_link(descriptor?.path()) {
                    Ok(path) => paths.push(path),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error),
                }
            }
            paths.extend(fs::read_to_string(process.join("maps"))?.lines().filter_map(|line| line.find('/').map(|at| PathBuf::from(&line[at..]))));
            Ok(paths)
        })();
        match read {
            Ok(paths) => found.extend(paths),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                let left_out = match fs::metadata(&process) { Ok(facts) => facts.uid() != uid, Err(gone) => gone.kind() == std::io::ErrorKind::NotFound };
                if !left_out { return Err((Reason::Unreadable, format!("{}: {error}", process.display()))); }
            }
        }
    }
    Ok(found)
}
