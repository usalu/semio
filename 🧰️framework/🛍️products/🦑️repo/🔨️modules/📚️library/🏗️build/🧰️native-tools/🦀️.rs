//! 🧰️ Pinned native tools: which archive of which tool a host installs, where it lives below the tools partition, the checksum-gated download, extraction with the program every operating system ships, tree verification, the receipt that proves an installation and the `PATH` that selects only pinned tools. The pins are the authored policy `🧰️toolchains/🔣️.json`; this crate reads it and never restates a pin.
//! @see ../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json
//! @see ../../⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🟦️.ts (the managed provisioning implementation and shared verification vectors)

use semio_framework_hash::{hex_lower, Sha256};
#[cfg(test)]
use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json")).expect("native toolchain policy"));

/// 🧾️ The owner recorded in every receipt.
pub const OWNER: &str = "workspace:native-tools";
/// 📏️ The finite ceiling of an extracted tree: entries and depth.
pub const CEILING: (usize, usize) = (200_000, 32);

/// 🚫️ A refusal: the catalog key and the rendered message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal { pub key: &'static str, pub message: String }

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str(&self.message) }
}

/// 🗣️ Renders one policy text in a language, or in every language joined when none is resolved, so no language is ever assumed.
pub fn message(key: &str, values: &[(&str, &str)], language: Option<&str>) -> String {
    let texts = &POLICY["messages"]["texts"][key];
    let fill = |template: &str| values.iter().fold(template.to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value));
    let languages: Vec<&str> = POLICY["messages"]["languages"].as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(Value::as_str).collect());
    match language.filter(|language| languages.contains(language)) {
        Some(language) => fill(texts[language].as_str().unwrap_or(key)),
        None => languages.iter().map(|language| fill(texts[*language].as_str().unwrap_or(key))).collect::<Vec<_>>().join(" / "),
    }
}

fn refuse(key: &'static str, values: &[(&str, &str)], language: Option<&str>) -> Refusal { Refusal { key, message: message(key, values, language) } }

/// 🔧️ Names the host: `darwin-arm64`, `linux-x64`, `win32-x64`.
pub fn host(platform: &str, architecture: &str) -> Result<String, Refusal> {
    let name = format!("{platform}-{architecture}");
    if POLICY["hosts"].as_array().is_some_and(|hosts| hosts.iter().any(|row| row == &name)) { Ok(name) } else { Err(refuse("host", &[("host", &name)], None)) }
}

/// 🖥️ The host this process runs on, in Node vocabulary.
pub fn current_host() -> Result<String, Refusal> {
    let platform = match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other };
    let architecture = match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", "x86" => "ia32", other => other };
    host(platform, architecture)
}

/// 📦️ One pinned archive of one tool for one host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Distribution { pub archive: String, pub format: String, pub bytes: u64, pub sha256: String, pub prefix: String, pub binary_directory: String, pub binaries: Vec<String>, pub directory: Option<String> }

fn distribution_of(rows: &Value, host: &str) -> Option<Distribution> {
    let row = rows.as_array()?.iter().find(|row| row["host"] == host)?;
    let text = |name: &str| row[name].as_str().map(str::to_owned);
    Some(Distribution { archive: text("archive")?, format: text("format")?, bytes: row["bytes"].as_u64()?, sha256: text("sha256")?, prefix: text("prefix")?, binary_directory: text("binaryDirectory")?, binaries: row["binaries"].as_array()?.iter().filter_map(|word| word.as_str().map(str::to_owned)).collect(), directory: text("directory") })
}

/// 🎯️ Everything one archive installation needs: what it is called, where it lives, where it comes from and which executable proves it.
#[derive(Debug, Clone)]
pub struct Subject { pub tool: String, pub version: String, pub host: String, pub directory: PathBuf, pub binary_directory: PathBuf, pub url: String, pub row: Distribution, pub version_arguments: Vec<String>, pub identity: String }

fn spec(tool: &str) -> Option<&'static Value> {
    let found = match tool { "go" => &POLICY["go"]["tool"], "uv" => &POLICY["python"]["tool"], other if POLICY["cargo"].get(other).is_some() => &POLICY["cargo"][other], other => &POLICY["cmake"][other] };
    (!found.is_null()).then_some(found)
}

/// 🧲️ Every pinned archive tool, in the order the repository provisions them.
pub fn tool_ids() -> Vec<String> {
    ["go", "uv", "cmake", "ninja"].iter().map(|name| (*name).to_owned()).chain(POLICY["cargo"].as_object().into_iter().flat_map(|rows| rows.keys().cloned())).collect()
}

fn join_path(base: &Path, relative: &str) -> PathBuf { relative.split('/').filter(|part| !part.is_empty() && *part != ".").fold(base.to_path_buf(), |path, part| path.join(part)) }

/// 🛣️ The subject of one pinned tool below a tools partition root.
pub fn tool_subject(tool: &str, host: &str, tools_root: &Path) -> Result<Subject, Refusal> {
    let spec = spec(tool).ok_or_else(|| refuse("host", &[("host", tool)], None))?;
    let row = distribution_of(&spec["distributions"], host).ok_or_else(|| refuse("host", &[("host", host)], None))?;
    let version = spec["version"].as_str().unwrap_or_default().to_owned();
    let directory = tools_root.join("native").join(tool).join(&version).join(format!("{host}-{}", &row.sha256[..16]));
    Ok(Subject {
        tool: tool.to_owned(), binary_directory: join_path(&directory, &row.binary_directory), url: format!("{}/{}", spec["release"].as_str().unwrap_or_default(), row.archive),
        identity: format!("{tool}:{version}:{host}:{}", row.sha256), version_arguments: words(&spec["versionArguments"]), version, host: host.to_owned(), directory, row,
    })
}

fn words(value: &Value) -> Vec<String> { value.as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(|word| word.as_str().map(str::to_owned)).collect()) }

/// 🐍️ The subject of one pinned CPython series, in the directory uv recognises as a managed installation.
pub fn interpreter_subject(series: &str, host: &str, tools_root: &Path) -> Result<Subject, Refusal> {
    let cpython = &POLICY["python"]["cpython"];
    let entry = &cpython["series"][series];
    let row = distribution_of(&entry["distributions"], host).ok_or_else(|| refuse("python", &[("series", series)], None))?;
    let version = entry["version"].as_str().unwrap_or_default().to_owned();
    let directory = join_path(tools_root, POLICY["python"]["layout"]["interpreters"].as_str().unwrap_or_default()).join(row.directory.as_deref().unwrap_or_default());
    Ok(Subject {
        tool: "cpython".to_owned(), binary_directory: join_path(&directory, &row.binary_directory), url: format!("{}/{}", cpython["release"].as_str().unwrap_or_default(), row.archive.replace('+', "%2B")),
        identity: format!("cpython:{version}:{host}:{}", row.sha256), version_arguments: words(&cpython["versionArguments"]), version, host: host.to_owned(), directory, row,
    })
}

/// 🧭️ The `PATH` entries that make the pinned tools the only ones a build sees first.
pub fn path_entries(host: &str, tools_root: &Path, tools: &[&str]) -> Result<Vec<PathBuf>, Refusal> {
    tools.iter().map(|tool| tool_subject(tool, host, tools_root).map(|subject| subject.binary_directory)).collect()
}

/// 🧭️ Puts the pinned tools first on the `PATH` of an environment, under the spelling of the variable that environment already uses.
pub fn with_pinned_path(environment: &[(String, String)], host: &str, tools_root: &Path, tools: &[&str]) -> Result<Vec<(String, String)>, Refusal> {
    let key = environment.iter().map(|row| row.0.clone()).find(|name| name.eq_ignore_ascii_case("path")).unwrap_or_else(|| "PATH".to_owned());
    let current = environment.iter().find(|row| row.0 == key).map(|row| row.1.clone()).unwrap_or_default();
    let entries = path_entries(host, tools_root, tools)?;
    let joined = std::env::join_paths(entries.into_iter().chain(std::env::split_paths(&current).filter(|path| !path.as_os_str().is_empty()))).map_err(|error| Refusal { key: "directory", message: error.to_string() })?;
    let mut rows: Vec<(String, String)> = environment.iter().filter(|row| row.0 != key).cloned().collect();
    rows.push((key, joined.to_string_lossy().into_owned()));
    Ok(rows)
}

/// 🔗️ Whether a link of an extracted tree leaves the tree: an absolute target, or more `..` than the link has directories.
pub fn link_escapes(path: &str, target: &str) -> bool {
    let absolute = target.starts_with(['/', '\\']) || target.as_bytes().get(1) == Some(&b':') && target.as_bytes()[0].is_ascii_alphabetic();
    if absolute { return true; }
    let mut stack: Vec<&str> = path.split(['/', '\\']).collect();
    stack.pop();
    stack.retain(|part| !part.is_empty() && *part != ".");
    for part in target.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => { if stack.pop().is_none() { return true; } }
            other => stack.push(other),
        }
    }
    false
}

/// 🧾️ The receipt published next to an installed tool: who owns it, which pin it is and the digest of every executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt { pub owner: String, pub identity: String, pub files: Vec<(String, String)> }

impl Receipt {
    fn parse(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        Some(Self { owner: value["owner"].as_str()?.to_owned(), identity: value["identity"].as_str()?.to_owned(), files: value["files"].as_object()?.iter().filter_map(|(name, digest)| Some((name.clone(), digest.as_str()?.to_owned()))).collect() })
    }

    fn render(&self) -> String {
        let files: serde_json::Map<String, Value> = self.files.iter().map(|(name, digest)| (name.clone(), Value::String(digest.clone()))).collect();
        format!("{}\n", serde_json::json!({ "owner": self.owner, "identity": self.identity, "files": files }))
    }
}

fn regular(path: &Path) -> bool { std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file() && !meta.file_type().is_symlink()) }

fn digest(mut stream: impl Read, cancelled: &dyn Fn() -> bool) -> io::Result<(u64, String)> {
    let mut buffer = [0; 64 * 1024];
    let mut hash = Sha256::new();
    let mut received = 0;
    loop {
        if cancelled() { return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled")); }
        match stream.read(&mut buffer) {
            Ok(0) => return Ok((received, hex_lower(&hash.finalize()))),
            Ok(count) => {
                received += count as u64;
                hash.update(&buffer[..count]);
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}

fn plain_directory_chain(path: &Path, root: &Path, language: Option<&str>) -> Result<(), Refusal> {
    let mut current = path.to_path_buf();
    while current == root || current.starts_with(root) {
        if current == root { return Ok(()); }
        match std::fs::symlink_metadata(&current) {
            Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {}
            Ok(_) => return Err(refuse("directory", &[("path", &current.to_string_lossy())], language)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(Refusal { key: "directory", message: error.to_string() }),
        }
        if !current.pop() { break; }
    }
    Ok(())
}

fn base_of(row: &Distribution) -> String { if row.binary_directory == "." { String::new() } else { format!("{}/", row.binary_directory) } }

/// 🔐️ Checks the executables of one installed pin against its receipt and returns the directory that holds them.
pub fn prepared(subject: &Subject, tools_root: &Path, language: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<PathBuf, Refusal> {
    if cancelled() { return Err(failure("file", "cancelled")); }
    plain_directory_chain(&subject.directory, tools_root, language)?;
    let values = |path: &str| [("tool", subject.tool.clone()), ("version", subject.version.clone()), ("path", path.to_owned())];
    let render = |key: &'static str, path: &str| { let rows = values(path); let borrowed: Vec<(&str, &str)> = rows.iter().map(|row| (row.0, row.1.as_str())).collect(); refuse(key, &borrowed, language) };
    use semio_framework_filesystem_workspace::{ErrorKind, Workspace};

    let name = ".toolchain.json";
    let invalid = || render("receipt", name);
    if let Err(error) = subject.directory.symlink_metadata() {
        return Err(if error.kind() == io::ErrorKind::NotFound { render("missing", "") } else { invalid() });
    }
    let workspace = Workspace::new(&subject.directory).map_err(|_| invalid())?;
    let maximum = POLICY["receiptMaximumBytes"].as_u64().expect("native receipt byte bound") as usize;
    let bytes = workspace.read_opened_record(name, maximum, cancelled).map_err(|error| {
        if error.kind == ErrorKind::Cancelled { failure("file", "cancelled") } else { invalid() }
    })?.ok_or_else(|| render("missing", ""))?;
    let receipt = std::str::from_utf8(&bytes).ok().and_then(Receipt::parse).ok_or_else(&invalid)?;
    if receipt.owner != OWNER || receipt.identity != subject.identity { return Err(invalid()); }
    let base = base_of(&subject.row);
    for name in &subject.row.binaries {
        let key = format!("{base}{name}");
        let recorded = receipt.files.iter().find(|row| row.0 == key).map(|row| row.1.as_str());
        let path = join_path(&subject.directory, &key);
        let Some(recorded) = recorded.filter(|_| regular(&path)) else { return Err(render("receipt", &key)); };
        match File::open(&path).and_then(|file| digest(file, cancelled)) {
            Ok((_, hash)) if hash == recorded => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Err(failure("file", error)),
            _ => return Err(render("receipt", &key)),
        }
    }
    Ok(subject.binary_directory.clone())
}

/// 🧪️ Walks an extracted tree with cancellation and finite limits, returning its entry count.
pub fn verify_tree(root: &Path, language: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<usize, Refusal> {
    fn visit(root: &Path, directory: &Path, depth: usize, count: &mut usize, language: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<(), Refusal> {
        if cancelled() { return Err(failure("file", "cancelled")); }
        if depth > CEILING.1 { return Err(refuse("depth", &[], language)); }
        let entries = std::fs::read_dir(directory).map_err(|error| Refusal { key: "file", message: error.to_string() })?;
        for entry in entries {
            if cancelled() { return Err(failure("file", "cancelled")); }
            let path = entry.map_err(|error| Refusal { key: "file", message: error.to_string() })?.path();
            *count += 1;
            if *count > CEILING.0 { return Err(refuse("size", &[], language)); }
            let relative = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().into_owned();
            let meta = std::fs::symlink_metadata(&path).map_err(|error| Refusal { key: "file", message: error.to_string() })?;
            if meta.file_type().is_symlink() {
                let target = std::fs::read_link(&path).map_err(|error| Refusal { key: "file", message: error.to_string() })?.to_string_lossy().into_owned();
                if link_escapes(&relative, &target) { return Err(refuse("link", &[("path", &relative), ("target", &target)], language)); }
            } else if meta.is_dir() { visit(root, &path, depth + 1, count, language, cancelled)?; } else if !meta.is_file() { return Err(refuse("special", &[("path", &relative)], language)); }
        }
        Ok(())
    }
    let mut count = 0;
    visit(root, root, 0, &mut count, language, cancelled)?;
    if cancelled() { return Err(failure("file", "cancelled")); }
    Ok(count)
}

/// 🌿️ Everything provisioning touches outside the file system: the network, child programs, the platform, the offline flag and the log; replaceable so every host and every failure is testable on any host.
pub trait Port {
    /// 🖥️ The platform in Node vocabulary.
    fn platform(&self) -> &str;
    /// 📴️ Whether the network is forbidden.
    fn offline(&self) -> bool;
    /// 🗣️ The language, `None` when unresolved.
    fn language(&self) -> Option<&str>;
    /// 📥️ Downloads a URL to a new file under the pinned size.
    fn fetch(&self, url: &str, destination: &Path, bytes: u64, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String>;
    /// 🏃️ Runs a program to completion.
    fn run(&self, program: &str, arguments: &[String], directory: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String>;
    /// 📸️ Runs a program and returns its standard output and error.
    fn capture(&self, program: &str, arguments: &[String], directory: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<String, String>;
    /// 🖨️ Reports one line.
    fn log(&self, line: &str);
}

fn failure(key: &'static str, error: impl ToString) -> Refusal { Refusal { key, message: error.to_string() } }

fn download(subject: &Subject, directory: &Path, port: &dyn Port, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<PathBuf, Refusal> {
    let language = port.language();
    let bytes = subject.row.bytes.to_string();
    let values = [("tool", subject.tool.as_str()), ("version", subject.version.as_str()), ("host", subject.host.as_str()), ("bytes", bytes.as_str())];
    if port.offline() { return Err(refuse("offline", &values, language)); }
    port.log(&message("download", &values, language));
    let archive = directory.join(&subject.row.archive);
    port.fetch(&subject.url, &archive, subject.row.bytes, cancelled).map_err(|reason| failure("http", reason))?;
    let file = File::open(&archive).map_err(|error| failure("file", error))?;
    let (size, hash) = digest(file.take(subject.row.bytes.saturating_add(1)), cancelled).map_err(|error| failure("file", error))?;
    if size != subject.row.bytes || hash != subject.row.sha256 { return Err(refuse("checksum", &values, language)); }
    Ok(archive)
}

fn extractor(format: &str, platform: &str) -> Option<Vec<String>> { POLICY["extract"][format][platform].as_array().map(|row| row.iter().filter_map(|word| word.as_str().map(str::to_owned)).collect()) }

fn set_executable(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    return std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o755));
    #[cfg(not(unix))]
    return Ok(()).map(|()| { let _ = path; });
}

/// 📦️ Provisions one pinned archive: download under the pinned checksum, unpack with the program every operating system ships, verify the tree, record the executables in a receipt and publish the directory by one rename; a second call finds the receipt and does nothing, and an installation without a receipt is not ours and is set aside.
pub fn prepare(subject: &Subject, tools_root: &Path, port: &dyn Port, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<PathBuf, Refusal> {
    let language = port.language();
    let parent = subject.directory.parent().unwrap_or(tools_root).to_path_buf();
    plain_directory_chain(&parent, tools_root, language)?;
    if subject.directory.join(".toolchain.json").exists() { return prepared(subject, tools_root, language, cancelled); }
    std::fs::create_dir_all(&parent).map_err(|error| failure("directory", error))?;
    let temporary = (0..1000).map(|attempt| parent.join(format!(".prepare-{}-{attempt}", std::process::id()))).find(|path| std::fs::create_dir(path).is_ok()).ok_or_else(|| failure("directory", "no temporary directory"))?;
    let outcome = install(subject, tools_root, port, cancelled, &temporary);
    let _ = std::fs::remove_dir_all(&temporary);
    outcome
}

fn install(subject: &Subject, tools_root: &Path, port: &dyn Port, cancelled: &(dyn Fn() -> bool + Sync), temporary: &Path) -> Result<PathBuf, Refusal> {
    let language = port.language();
    let archive = download(subject, temporary, port, cancelled)?;
    let extracted = temporary.join("extracted");
    std::fs::create_dir(&extracted).map_err(|error| failure("directory", error))?;
    let template = extractor(&subject.row.format, port.platform()).ok_or_else(|| refuse("host", &[("host", port.platform())], language))?;
    let program = template.first().cloned().unwrap_or_default();
    let arguments: Vec<String> = template[1..].iter().map(|part| part.replace("{archive}", &archive.to_string_lossy()).replace("{destination}", &extracted.to_string_lossy())).collect();
    port.run(&program, &arguments, temporary, cancelled).map_err(|reason| failure("file", reason))?;
    if cancelled() { return Err(failure("file", "cancelled")); }
    let payload = if subject.row.prefix.is_empty() { extracted.clone() } else { extracted.join(&subject.row.prefix) };
    let values = [("tool", subject.tool.as_str()), ("version", subject.version.as_str()), ("member", subject.row.prefix.as_str())];
    if !payload.is_dir() { return Err(refuse("member", &values, language)); }
    verify_tree(&payload, language, cancelled)?;
    let base = base_of(&subject.row);
    let mut files = Vec::new();
    for name in &subject.row.binaries {
        let key = format!("{base}{name}");
        let path = join_path(&payload, &key);
        if !regular(&path) { return Err(refuse("binary", &[("tool", &subject.tool), ("version", &subject.version), ("binary", name)], language)); }
        if port.platform() != "win32" { set_executable(&path).map_err(|error| failure("file", error))?; }
        let (_, hash) = File::open(&path).and_then(|file| digest(file, cancelled)).map_err(|error| failure("file", error))?;
        files.push((key, hash));
    }
    let main = join_path(&payload, &format!("{base}{}", subject.row.binaries.first().map_or("", String::as_str)));
    let reported = port.capture(&main.to_string_lossy(), &subject.version_arguments, temporary, cancelled).map_err(|reason| failure("pin", reason))?;
    if !reported.contains(&subject.version) {
        let first = reported.lines().next().unwrap_or_default().trim().to_owned();
        return Err(refuse("pin", &[("tool", &subject.tool), ("actual", &first), ("expected", &subject.version), ("source", &subject.version_arguments.join(" "))], language));
    }
    std::fs::write(payload.join(".toolchain.json"), Receipt { owner: OWNER.to_owned(), identity: subject.identity.clone(), files }.render()).map_err(|error| failure("file", error))?;
    if cancelled() { return Err(failure("file", "cancelled")); }
    if subject.directory.exists() && !subject.directory.join(".toolchain.json").exists() { std::fs::rename(&subject.directory, temporary.join("unreceipted")).map_err(|error| failure("directory", error))?; }
    if let Err(error) = std::fs::rename(&payload, &subject.directory) { if !subject.directory.exists() { return Err(failure("directory", error)); } }
    prepared(subject, tools_root, language, cancelled)
}

/// 🏁️ Provisions the named pinned tools of a host (or only finds them) in order and returns the binary directory of each.
pub fn provision(tools: &[&str], host: &str, tools_root: &Path, port: &dyn Port, provision: bool, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Vec<(String, PathBuf)>, Refusal> {
    let mut directories = Vec::new();
    for tool in tools {
        if cancelled() { return Err(failure("file", "cancelled")); }
        let subject = tool_subject(tool, host, tools_root)?;
        let directory = if provision { prepare(&subject, tools_root, port, cancelled)? } else { prepared(&subject, tools_root, port.language(), cancelled)? };
        directories.push(((*tool).to_owned(), directory));
    }
    Ok(directories)
}

/// 🖥️ The operating system: downloads through `curl` and programs through the process interface of the workspace.
pub struct System<'a> { pub platform: &'a str, pub offline: bool, pub language: Option<&'a str>, pub log: &'a dyn Fn(&str) }

fn run_system_tool(command: std::process::Command, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    use semio_framework_process_owned_child::{Settlement, Stop, run_admitted};

    let program = command.get_program().to_string_lossy().into_owned();
    match run_admitted(command, &|| cancelled().then_some(Stop::Interrupt)).map_err(|error| error.to_string())? {
        Settlement::Exited(0) => Ok(()),
        Settlement::Exited(code) => Err(format!("{program} exited {code}")),
        Settlement::Signaled(signal) => Err(format!("{program} received signal {signal}")),
        Settlement::Stopped(_) => Err("cancelled".to_owned()),
    }
}

impl Port for System<'_> {
    fn platform(&self) -> &str { self.platform }
    fn offline(&self) -> bool { self.offline }
    fn language(&self) -> Option<&str> { self.language }

    fn fetch(&self, url: &str, destination: &Path, bytes: u64, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String> {
        let mut command = semio_framework_repo_workspace::spawn_command("curl");
        command.args(["-fsSL", "--proto", "=https", "--max-filesize", &bytes.to_string(), "-o", &destination.to_string_lossy(), url]).stdin(std::process::Stdio::null());
        run_system_tool(command, cancelled)
    }

    fn run(&self, program: &str, arguments: &[String], directory: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String> {
        let mut command = semio_framework_repo_workspace::spawn_command(program);
        command.args(arguments).current_dir(directory).stdin(std::process::Stdio::null());
        run_system_tool(command, cancelled)
    }

    fn capture(&self, program: &str, arguments: &[String], directory: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<String, String> {
        use semio_framework_process_owned_child::capture_text::{Limits, capture};

        if cancelled() { return Err("cancelled".to_owned()); }
        let mut command = semio_framework_repo_workspace::spawn_command(program);
        command.args(arguments).current_dir(directory);
        let result = capture(command, Limits { bytes: 64 * 1024, lines: 256 }, cancelled).map_err(|error| {
            if error.kind() == std::io::ErrorKind::Interrupted { "cancelled".to_owned() } else { error.to_string() }
        })?;
        if let Some(reason) = result.refusal { return Err(reason); }
        if result.exit != Some(0) { return Err(format!("{program} exited {:?} (signal {:?})", result.exit, result.child_signal)); }
        Ok(result.output)
    }

    fn log(&self, line: &str) { (self.log)(line); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
