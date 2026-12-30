"""🧪️ Applies the Rust ports of the Go-only launcher cases: copies `files/` into the repository and replaces exact source texts.

usage: python3 -B apply.py [--check | --apply | --overlay DIR]; without a target nothing is written

Every old text must occur exactly once. Nothing is written unless every replacement and every new file can be applied.
"""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
REPOSITORY = next(path for path in HERE.parents if (path / "🧰️framework").is_dir())
FRAMEWORK = "🧰️framework"
MODULES = f"{FRAMEWORK}/🛍️products/🦑️repo/🔨️modules"
CLI = f"{MODULES}/⌨️cli/🧭️repo-cli"
VERSION = f"{CLI}/🔖️version/🦀️.rs"
RUNTIME = f"{CLI}/🏃️script-runtime/🦀️.rs"
ADOPTION = f"{CLI}/🏃️script-runtime/📥️adoption/🦀️.rs"
ARCHIVE = f"{CLI}/🏃️script-runtime/📥️adoption/🎒️fleet-archive/🦀️.rs"
WORKSPACES = f"{MODULES}/🚀️launcher/📦️workspaces/🦀️.rs"
CHILD = f"{FRAMEWORK}/🔨️modules/⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"
LANGUAGE_SCHEMA = f"{FRAMEWORK}/🔨️modules/⚙️runtime/🗣️language/🧬️schema/🔣️.json"
EDITS = []


def edit(path, old, new):
    """✂️ Registers one exact replacement."""
    EDITS.append((path, old, new))


edit(LANGUAGE_SCHEMA,
     '"Bilingual": { "type": "object", "additionalProperties": false, "required": ["en", "de"], "properties": { "en": { "type": "string", "minLength": 1 }, "de": { "type": "string", "minLength": 1 } } }\n',
     '"Bilingual": { "type": "object", "additionalProperties": false, "required": ["en", "de"], "properties": { "en": { "type": "string", "minLength": 1 }, "de": { "type": "string", "minLength": 1 } } },\n'
     '    "LanguageChoice": { "description": "The chosen language and the flag, variable or operating system (`os`) that chose it.", "type": "object", "additionalProperties": false, "required": ["language", "source"], "properties": { "language": { "type": "string", "minLength": 2 }, "source": { "type": "string", "minLength": 1 } } },\n'
     '    "LanguageRefusal": { "description": "Why no language was chosen: the source kind, its name and value (empty without any choice) and the text in every offered language.", "type": "object", "additionalProperties": false, "required": ["kind", "name", "value", "message"], "properties": { "kind": { "enum": ["none", "flag", "variable"] }, "name": { "type": "string" }, "value": { "type": "string" }, "message": { "type": "string", "minLength": 1 } } }\n')

edit(VERSION, '''pub fn language<'a>(protocol: &Value, offered: &'a [Value], args: &[String], env: Environment<'_>, system: impl FnOnce() -> Vec<String>) -> Result<&'a str, String> {
    let exact = |value: &str| offered.iter().map(text).find(|language| !language.is_empty() && *language == value);
    let subtag = |value: &str| exact(value.trim().to_ascii_lowercase().split(|character| text(&protocol["subtagSeparators"]).contains(character)).next().unwrap_or_default());
    let refuse = |kind, value, name| {
        let choice = offered.iter().map(text).collect::<Vec<_>>().join("|");
        offered.iter().map(|locale| {
            let row = &protocol["refusal"][kind];
            let template = row[text(locale)].as_str().unwrap_or_else(|| text(&row["en"]));
            expand(template, &[("choice", &choice), ("value", value), ("name", name)])
        }).collect::<Vec<_>>().join("\\n")
    };
''', '''/// 🗳️ The chosen language and the source that chose it; see [schema](../../../../../../🔨️modules/⚙️runtime/🗣️language/🧬️schema/🔣️.json).
#[derive(Debug)]
pub struct LanguageChoice<'a> {
    pub language: &'a str,
    pub source: String,
}

/// 🏷️ Which source named no offered language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageRefusalKind { None, Flag, Variable }

impl LanguageRefusalKind {
    /// 🔑️ The key of this kind in the language protocol.
    pub fn key(self) -> &'static str {
        match self { Self::None => "none", Self::Flag => "flag", Self::Variable => "variable" }
    }
}

/// 🛑️ Why no language was chosen, with the text in every offered language.
#[derive(Debug)]
pub struct LanguageRefusal {
    pub kind: LanguageRefusalKind,
    pub name: String,
    pub value: String,
    pub message: String,
}

impl std::fmt::Display for LanguageRefusal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str(&self.message) }
}

/// ✂️ The lowercased primary subtag of a locale value, none for a blank or neutral value.
pub fn language_subtag(protocol: &Value, value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    let tag = value.split(|character| text(&protocol["subtagSeparators"]).contains(character)).next().unwrap_or_default();
    (!tag.is_empty() && !array(&protocol["neutralTags"]).iter().any(|neutral| text(neutral) == tag)).then(|| tag.to_owned())
}

/// 🗣️ The language of [`choose_language`] with the refusal reduced to its text.
pub fn language<'a>(protocol: &Value, offered: &'a [Value], args: &[String], env: Environment<'_>, system: impl FnOnce() -> Vec<String>) -> Result<&'a str, String> {
    choose_language(protocol, offered, args, env, system).map(|choice| choice.language).map_err(|refusal| refusal.message)
}

/// 🧭️ Reads the flag, the explicit variable, the preference list, the locale variables and the operating system list in that order.
pub fn choose_language<'a>(protocol: &Value, offered: &'a [Value], args: &[String], env: Environment<'_>, system: impl FnOnce() -> Vec<String>) -> Result<LanguageChoice<'a>, LanguageRefusal> {
    let exact = |value: &str| offered.iter().map(text).find(|language| !language.is_empty() && *language == value);
    let subtag = |value: &str| language_subtag(protocol, value).and_then(|tag| exact(&tag));
    let chosen = |language, source: &str| LanguageChoice { language, source: source.to_owned() };
    let refuse = |kind: LanguageRefusalKind, value: &str, name: &str| {
        let choice = offered.iter().map(text).collect::<Vec<_>>().join("|");
        let message = offered.iter().map(|locale| {
            let row = &protocol["refusal"][kind.key()];
            let template = row[text(locale)].as_str().unwrap_or_else(|| text(&row["en"]));
            expand(template, &[("choice", &choice), ("value", value), ("name", name)])
        }).collect::<Vec<_>>().join("\\n");
        LanguageRefusal { kind, name: name.to_owned(), value: value.to_owned(), message }
    };
''')

edit(VERSION, '''    if let Some(value) = explicit {
        return exact(value).ok_or_else(|| refuse("flag", value, flag));
    }
    let variable = text(&protocol["explicitVariable"]);
    if let Some(value) = env(variable).filter(|value| !value.is_empty()) {
        return subtag(&value).ok_or_else(|| refuse("variable", &value, variable));
    }
    if let Some(selected) = env(text(&protocol["preferenceListVariable"]))
        .and_then(|value| value.split(text(&protocol["preferenceListSeparator"])).find_map(subtag)) {
        return Ok(selected);
    }
    if let Some(selected) = array(&protocol["environmentOrder"]).iter().map(text).filter_map(env)
        .find(|value| !value.is_empty()).and_then(|value| subtag(&value)) {
        return Ok(selected);
    }
    system().iter().find_map(|value| subtag(value)).ok_or_else(|| refuse("none", "", ""))
}
''', '''    if let Some(value) = explicit {
        return exact(value).map(|language| chosen(language, flag)).ok_or_else(|| refuse(LanguageRefusalKind::Flag, value, flag));
    }
    let variable = text(&protocol["explicitVariable"]);
    if let Some(value) = env(variable).filter(|value| !value.is_empty()) {
        return subtag(&value).map(|language| chosen(language, variable)).ok_or_else(|| refuse(LanguageRefusalKind::Variable, &value, variable));
    }
    let preference = text(&protocol["preferenceListVariable"]);
    if let Some(language) = env(preference)
        .and_then(|value| value.split(text(&protocol["preferenceListSeparator"])).find_map(subtag)) {
        return Ok(chosen(language, preference));
    }
    if let Some((name, value)) = array(&protocol["environmentOrder"]).iter().map(text)
        .find_map(|name| env(name).filter(|value| !value.is_empty()).map(|value| (name, value))) {
        if let Some(language) = subtag(&value) { return Ok(chosen(language, name)); }
    }
    system().iter().find_map(|value| subtag(value)).map(|language| chosen(language, "os"))
        .ok_or_else(|| refuse(LanguageRefusalKind::None, "", ""))
}
''')

edit(VERSION, '''    let distribution = array(&runtime["distributions"]).iter().find(|row| row["platform"] == platform && row["arch"] == arch && (row["libc"] == "any" || row["libc"] == libc))
        .ok_or''', '''    let distribution = distribution(runtime, platform, arch, libc)
        .ok_or''')

edit(VERSION, '''pub fn runtime_stores<'a>(''', '''/// 🎯️ The pinned distribution of one host.
pub fn distribution<'a>(runtime: &'a Value, platform: &str, arch: &str, libc: &str) -> Option<&'a Value> {
    array(&runtime["distributions"]).iter().find(|row| row["platform"] == platform && row["arch"] == arch && (row["libc"] == "any" || row["libc"] == libc))
}

pub fn runtime_stores<'a>(''')

edit(VERSION, '''#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod store_tests;
''', '''#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod store_tests;

#[cfg(test)]
#[path = "🧪️tests/🧭️root/🦀️.rs"]
mod root_cases;

#[cfg(test)]
#[path = "🧪️tests/🗣️language/🦀️.rs"]
mod language_cases;

#[cfg(test)]
#[path = "🧪️tests/🗂️registry/🦀️.rs"]
mod registry_cases;
''')

edit(WORKSPACES, '''#[cfg(windows)]
pub fn windows_spelling(path: &Path) -> Option<PathBuf> {''', '''pub fn windows_spelling(path: &Path) -> Option<PathBuf> {''')

edit(CHILD, '''    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let console = if unsafe { GetConsoleWindow() }.is_null() { CREATE_NO_WINDOW } else { 0 };
    command.creation_flags(BELOW_NORMAL_PRIORITY_CLASS | console);
}
''', '''    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    let console = !unsafe { GetConsoleWindow() }.is_null();
    command.creation_flags(BELOW_NORMAL_PRIORITY_CLASS | console_flags(console));
}

/// 🚩️ The creation flag of a child: none beside an existing console, otherwise the one that opens no window.
///
/// [Process creation flags](https://learn.microsoft.com/windows/win32/procthread/process-creation-flags)
pub fn console_flags(console: bool) -> u32 {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    if console { 0 } else { CREATE_NO_WINDOW }
}

/// 📐️ Size of the job limit block and the offsets of its limit flags, counters and process memory limit.
pub fn job_limit_layout() -> [usize; 4] {
    use std::mem::{offset_of, size_of};
    [size_of::<job::Extended>(), offset_of!(job::Extended, basic) + offset_of!(job::Basic, flags),
        offset_of!(job::Extended, io), offset_of!(job::Extended, process_memory_limit)]
}
''')

edit(ADOPTION, '''        match open.open(&path) {
            Ok(file) => {
                let mut lock = Lock { path, file };
                write!(lock.file, "{}", std::process::id())?;''', '''        match open.open(&path) {
            Ok(file) => {
                let mut lock = Lock { path, file };
                if let Ok(installed) = verify_peer(pin.directory, pin.executable, pin.digest, maximum, cancelled) {
                    return Ok(DownloadLease::Installed(installed));
                }
                write!(lock.file, "{}", std::process::id())?;''')

edit(ADOPTION, '''    let mut delay = 10;
    loop {
        cancellation(cancelled)?;
        match fs::rename(&staging.0, dest) {
            Ok(()) => return Ok(output),
            Err(error) => match verify_peer(dest, executable, archive, maximum, cancelled) {
                Ok(path) => return Ok(path),
                Err(peer) if peer.kind() == io::ErrorKind::Interrupted => return Err(peer),
                Err(_) if cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32))
                    && !dest.exists() && delay <= 1280 => {
                    let until = std::time::Instant::now() + std::time::Duration::from_millis(delay);
                    while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
                        cancellation(cancelled)?;
                        std::thread::sleep(left.min(std::time::Duration::from_millis(100)));
                    }
                    delay *= 2;
                }
                Err(_) => return Err(error),
            },
        }
    }
}
''', '''    let mut peer = None;
    rename_retrying(cancelled, |cancelled| {
        cancellation(cancelled)?;
        match fs::rename(&staging.0, dest) {
            Ok(()) => Ok(()),
            Err(error) => match verify_peer(dest, executable, archive, maximum, cancelled) {
                Ok(path) => { peer = Some(path); Ok(()) }
                Err(refusal) if refusal.kind() == io::ErrorKind::Interrupted => Err(refusal),
                Err(_) => Err(error),
            },
        }
    }, |error| rename_transient(cfg!(windows), error.raw_os_error()) && !dest.exists(), |cancelled, wait| {
        let until = std::time::Instant::now() + wait;
        while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
            cancellation(cancelled)?;
            std::thread::sleep(left.min(std::time::Duration::from_millis(100)));
        }
        Ok(())
    })?;
    Ok(peer.unwrap_or(output))
}

/// 🔒️ Whether the host refuses a rename only for the moment: a scanner's hold answers access denied or a sharing violation on Windows.
pub fn rename_transient(windows: bool, errno: Option<i32>) -> bool {
    windows && matches!(errno, Some(5 | 32))
}

/// ⏳️ Repeats a transiently refused rename with waits doubling from 10 to 1280 ms and returns the last refusal once they are spent.
fn rename_retrying<H>(host: &mut H, mut rename: impl FnMut(&mut H) -> io::Result<()>, transient: impl Fn(&io::Error) -> bool,
    mut wait: impl FnMut(&mut H, std::time::Duration) -> io::Result<()>) -> io::Result<()> {
    let mut delay = 10;
    loop {
        let Err(error) = rename(host) else { return Ok(()); };
        if delay > 1280 || !transient(&error) { return Err(error); }
        wait(host, std::time::Duration::from_millis(delay))?;
        delay *= 2;
    }
}
''')

edit(ADOPTION, '''#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
''', '''#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/retry.rs"]
mod retry_tests;
''')

edit(ARCHIVE, '''    let reader = ZipArchive::parse(source).map_err(io::Error::other)?;
    let mut entries = reader.entries().iter().filter(|item| item.name == pin.member);
    let entry = entries.next().ok_or_else(invalid)?;
    if entries.next().is_some() { return Err(invalid()); }
    reader.read_entry(entry, usize::try_from(pin.maximum).map_err(io::Error::other)?).map_err(io::Error::other)
}
''', '''    let refusal = || io::Error::new(io::ErrorKind::InvalidData, ExtractFailure(pin.member.clone()));
    let reader = ZipArchive::parse(source).map_err(|_| refusal())?;
    let mut entries = reader.entries().iter().filter(|item| item.name == pin.member);
    let entry = entries.next().ok_or_else(refusal)?;
    if entries.next().is_some() { return Err(refusal()); }
    reader.read_entry(entry, usize::try_from(pin.maximum).map_err(io::Error::other)?).map_err(|_| refusal())
}

#[derive(Debug)]
struct ExtractFailure(String);

impl std::fmt::Display for ExtractFailure {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str(&self.0) }
}

impl std::error::Error for ExtractFailure {}

/// 🗜️ Names the member a verified archive did not yield.
pub fn failed_extraction(error: &io::Error) -> Option<&str> {
    Some(&error.get_ref()?.downcast_ref::<ExtractFailure>()?.0)
}
''')

edit(RUNTIME, '''fn prepare(kind: &str,''', '''/// 🚫️ Why a route or a runtime preparation does not start; see [schema](🧬️schema/🚫️refusal.json).
#[derive(Debug)]
pub(super) struct Refusal {
    pub id: &'static str,
    pub fields: Vec<(&'static str, String)>,
    pub code: i32,
}

impl Refusal {
    fn new(id: &'static str, fields: &[(&'static str, &str)], code: i32) -> Self {
        Self { id, fields: fields.iter().map(|(key, value)| (*key, (*value).to_owned())).collect(), code }
    }

    fn borrowed(&self) -> Vec<(&str, &str)> {
        self.fields.iter().map(|(key, value)| (*key, value.as_str())).collect()
    }

    #[cfg(test)]
    fn field(&self, name: &str) -> Option<&str> {
        self.fields.iter().find(|(key, _)| *key == name).map(|(_, value)| value.as_str())
    }
}

/// 🛤️ The entry script of a route, its declaration and the runtime that runs it.
type Route<'a> = (Option<PathBuf>, &'a Value, String, &'a Value);

fn route_runtime<'a>(kind: &str, root: &Path, registry: &'a Value, env: version::Environment<'_>) -> Result<Route<'a>, Option<Refusal>> {
    let entries = registry["implementation"]["entries"].as_object().ok_or(None)?;
    let entry = entries.get(kind).unwrap_or(&Value::Null);
    let entry_path = match kind {
        "script" => None,
        "workspace" | "build" => {
            if entry.is_null() {
                return Err(Some(Refusal::new("entryUnknown", &[("name", kind), ("declared", &declared_names(entries))], 2)));
            }
            let path = root.join(entry["script"].as_str().filter(|path| relative_name(path)).ok_or(None)?);
            if !allowed_path(&path) { return Err(None); }
            if !std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
                return Err(Some(Refusal::new("entryMissing", &[("path", &path.to_string_lossy())], 2)));
            }
            Some(path)
        }
        _ => return Err(None),
    };
    let entry_runtime = match entry["runtime"].as_str().filter(|value| !value.is_empty()) {
        Some(name) => name,
        None => registry["selected"].as_str().ok_or(None)?,
    };
    let name = env(registry["cache"]["runtimeEnvironment"].as_str().ok_or(None)?).filter(|value| !value.is_empty()).unwrap_or_else(|| entry_runtime.into());
    let runtimes = registry["runtimes"].as_object().ok_or(None)?;
    let Some(runtime) = runtimes.get(&name) else {
        return Err(Some(Refusal::new("runtimeUnknown", &[("name", &name), ("declared", &declared_names(runtimes))], 2)));
    };
    Ok((entry_path, entry, name, runtime))
}

fn prepare(kind: &str,''')

edit(RUNTIME, '''    let entries = registry["implementation"]["entries"].as_object()?;
    let entry = entries.get(kind).unwrap_or(&Value::Null);
    let entry_path = match kind {
        "script" => None,
        "workspace" | "build" => {
            if entry.is_null() {
                report_message(root, registry, args, env, "entryUnknown", &[("name", kind), ("declared", &declared_names(entries))]);
                *completed = Some(2);
                return None;
            }
            let path = root.join(entry["script"].as_str().filter(|path| relative_name(path))?);
            if !allowed_path(&path) { return None; }
            if !std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
                report_message(root, registry, args, env, "entryMissing", &[("path", &path.to_string_lossy())]);
                *completed = Some(2);
                return None;
            }
            Some(path)
        }
        _ => return None,
    };
    let cache = &registry["cache"];
    let entry_runtime = entry["runtime"].as_str().filter(|value| !value.is_empty()).unwrap_or(registry["selected"].as_str()?);
    let name = env(cache["runtimeEnvironment"].as_str()?).filter(|value| !value.is_empty()).unwrap_or_else(|| entry_runtime.into());
    let runtimes = registry["runtimes"].as_object()?;
    let Some(runtime) = runtimes.get(&name) else {
        report_message(root, registry, args, env, "runtimeUnknown", &[("name", &name), ("declared", &declared_names(runtimes))]);
        *completed = Some(2);
        return None;
    };
''', '''    let (entry_path, entry, name, runtime) = match route_runtime(kind, root, registry, env) {
        Ok(route) => route,
        Err(refusal) => {
            let refusal = refusal?;
            report_message(root, registry, args, env, refusal.id, &refusal.borrowed());
            *completed = Some(refusal.code);
            return None;
        }
    };
''')

edit(RUNTIME, '''                Err(error) => {
                    *completed = error;
                    return None;
                }''', '''                Err(refusal) => {
                    *completed = refusal.map(|refusal| refusal.code);
                    return None;
                }''')

edit(RUNTIME, '''    language: impl FnOnce() -> Result<&'a str, String>, messages: &Value,
) -> Result<PathBuf, Option<i32>> {''', '''    language: impl FnOnce() -> Result<&'a str, String>, messages: &Value,
) -> Result<PathBuf, Option<Refusal>> {''')

edit(RUNTIME, '''        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => return Err(Some(130)),
        Err(_) => {}''', '''        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => return Err(Some(Refusal::new("cancelled", &[], 130))),
        Err(_) => {}''')

edit(RUNTIME, '''    let locale = language().map_err(|error| {
        eprintln!("{error}");
        Some(2)
    })?;
    let say = |id, fields: &[(&str, &str)]| print_message(messages, locale, id, fields);
''', '''    let locale = language().map_err(|error| {
        eprintln!("{error}");
        Some(Refusal::new("languageRefused", &[("reason", &error)], 2))
    })?;
    let say = |id, fields: &[(&str, &str)]| print_message(messages, locale, id, fields);
    let refuse = |id: &'static str, fields: &[(&'static str, &str)], code: i32| {
        say(id, fields);
        Some(Refusal::new(id, fields, code))
    };
''')

edit(RUNTIME, '''        say("pathTooLong", &[("path", &destination.to_string_lossy()), ("limit", &namespace::path_limit().to_string())]);
        return Err(Some(2));''', '''        return Err(refuse("pathTooLong", &[("path", &destination.to_string_lossy()), ("limit", &namespace::path_limit().to_string())], 2));''')

edit(RUNTIME, '''    let probe_refusal = |actual: &str| {
        say("probeFailed", &[("runtime", name), ("actual", actual), ("expected", version)]);
        Some(2)
    };''', '''    let probe_refusal = |actual: &str| refuse("probeFailed", &[("runtime", name), ("actual", actual), ("expected", version)], 2);''')

edit(RUNTIME, '''            say("mirrorRefused", &[("url", &download::display(mirror.unwrap_or(base))), ("source", &download::display(base))]);
            return Err(Some(2));''', '''            return Err(refuse("mirrorRefused", &[("url", &download::display(mirror.unwrap_or(base))), ("source", &download::display(base))], 2));''')

edit(RUNTIME, '''            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                say("cancelled", &[]);
                return Err(Some(130));
            }
            Err(error) => {
                if let Some(actual)''', '''            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => return Err(refuse("cancelled", &[], 130)),
            Err(error) => {
                if let Some(actual)''')

edit(RUNTIME, '''    let reason = |reason: &str| {
        say("downloadFailed", &[("url", &download::display(&url)), ("reason", reason),
            ("source", &download::display(base)), ("directory", &stores.user.to_string_lossy())]);
        Some(2)
    };''', '''    let reason = |reason: &str| refuse("downloadFailed", &[("url", &download::display(&url)), ("reason", reason),
        ("source", &download::display(base)), ("directory", &stores.user.to_string_lossy())], 2);''')

edit(RUNTIME, '''        Ok(adoption::DownloadLease::Installed(path)) => return Ok(path),
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
            say("cancelled", &[]);
            return Err(Some(130));
        }
        Err(error) => {
            say("cacheUnavailable", &[("reason", &error.to_string())]);
            return Err(Some(2));
        }''', '''        Ok(adoption::DownloadLease::Installed(path)) => return Ok(path),
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => return Err(refuse("cancelled", &[], 130)),
        Err(error) => return Err(refuse("cacheUnavailable", &[("reason", &error.to_string())], 2)),''')

edit(RUNTIME, '''    let integrity = |what, actual: &str, expected: &str| {
        say("integrityFailed", &[("what", what), ("archive", archive_name), ("actual", actual), ("expected", expected)]);
        Some(2)
    };''', '''    let integrity = |what: &str, actual: &str, expected: &str| refuse("integrityFailed",
        &[("what", what), ("archive", archive_name), ("actual", actual), ("expected", expected)], 2);''')

edit(RUNTIME, '''        Err(Failure::Cancelled) => { say("cancelled", &[]); return Err(Some(130)); }
        Err(Failure::Mirror) => return Err(Some(2)),
        Err(Failure::Redirect(url)) => { say("redirectRefused", &[("url", &url)]); return Err(Some(2)); }''', '''        Err(Failure::Cancelled) => return Err(refuse("cancelled", &[], 130)),
        Err(Failure::Mirror) => return Err(Some(Refusal::new("mirrorRefused", &[], 2))),
        Err(Failure::Redirect(url)) => return Err(refuse("redirectRefused", &[("url", &url)], 2)),''')

edit(RUNTIME, '''            if cancelled() { say("cancelled", &[]); return Err(Some(130)); }''', '''            if cancelled() { return Err(refuse("cancelled", &[], 130)); }''')

edit(RUNTIME, '''        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
            say("cancelled", &[]);
            Err(Some(130))
        }
        Err(error) => Err(match adoption::fleet_archive::failed_probe(&error) {
            Some(actual) => probe_refusal(actual),
            None => reason(&error.to_string()),
        }),''', '''        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => Err(refuse("cancelled", &[], 130)),
        Err(error) => Err(match (adoption::fleet_archive::failed_probe(&error), adoption::fleet_archive::failed_extraction(&error)) {
            (Some(actual), _) => probe_refusal(actual),
            (None, Some(member)) => refuse("extractFailed", &[("member", member), ("archive", archive_name)], 2),
            (None, None) => reason(&error.to_string()),
        }),''')

edit(RUNTIME, '''#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
''', '''#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(all(test, unix))]
#[path = "🧪️tests/📥️provision/🦀️.rs"]
mod provision_tests;

#[cfg(test)]
#[path = "🧪️tests/🏗️entry/🦀️.rs"]
mod entry_tests;

#[cfg(test)]
#[path = "🧪️tests/🪟️windows/🦀️.rs"]
mod windows_tests;
''')


def plan():
    """🗺️ Every resulting file, or the list of what cannot be applied."""
    results, failures = {}, []
    for path, old, new in EDITS:
        if path not in results:
            results[path] = (REPOSITORY / path).read_bytes().decode("utf-8")
        found = results[path].count(old)
        if found != 1:
            failures.append(f"{path}: old text found {found} times: {old.splitlines()[0].strip()[:90]!r}")
            continue
        results[path] = results[path].replace(old, new)
    for source in sorted((HERE / "files").rglob("*")):
        if not source.is_file() or "__pycache__" in source.parts:
            continue
        path = source.relative_to(HERE / "files").as_posix()
        content = source.read_bytes().decode("utf-8")
        target = REPOSITORY / path
        if target.exists() and target.read_bytes().decode("utf-8") != content:
            failures.append(f"{path}: exists with other content")
        if len(path) > 256:
            failures.append(f"{path}: longer than 256 characters")
        results[path] = content
    for path, content in results.items():
        if path.endswith(".json"):
            try:
                json.loads(content)
            except ValueError as error:
                failures.append(f"{path}: not JSON: {error}")
    return results, failures


def main(arguments):
    """🚀️ Checks, overlays or applies; only an explicit target writes."""
    if not (arguments in ([], ["--check"], ["--apply"]) or len(arguments) == 2 and arguments[0] == "--overlay"):
        sys.exit("usage: apply.py [--check | --apply | --overlay DIR] / Aufruf: apply.py [--check | --apply | --overlay ORDNER]")
    results, failures = plan()
    if failures:
        sys.exit("\n".join(failures))
    if arguments not in ([], ["--check"]):
        base = REPOSITORY if arguments == ["--apply"] else pathlib.Path(arguments[1]).resolve()
        for path, content in results.items():
            target = base / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(content.encode("utf-8"))
    print(f"{len(EDITS)} replacements, {len(results)} files" + ("" if arguments not in ([], ["--check"]) else ", nothing written"))


main(sys.argv[1:])
