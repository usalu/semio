//! 📦 Resolves and observes installed tool version probes.

use super::{bounded, native_version, Observation, Placement, Report, VersionProbe};
use std::time::Duration;
use semio_framework_process_owned_child::capture_text;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../../../../../../🔨️modules/⚙️runtime/🟢️node/🧲️native/🏗️addon/🦀️.rs"]
mod node_addon;

pub use node_addon::observe_with_schema as observe_node_addon;

fn array(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }

fn component(value: &str) -> bool {
    !value.is_empty() && value != "." && value != ".." && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

struct Distribution<'a> {
    version: &'a str,
    sha: &'a str,
    binary_dir: &'a str,
    binaries: &'a [Value],
}

impl<'a> Distribution<'a> {
    fn read(spec: &'a Value, host: &str) -> Option<Self> {
        let version = spec["version"].as_str().filter(|value| component(value))?;
        let row = array(&spec["distributions"]).iter().find(|row| row["host"] == host)?;
        let sha = row["sha256"].as_str().filter(|sha| sha.len() == 64 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
        let binary_dir = row["binaryDirectory"].as_str().filter(|value| *value == "." || value.split('/').all(component))?;
        let binaries = row["binaries"].as_array()?;
        if binaries.is_empty() || binaries.iter().any(|name| !name.as_str().is_some_and(component)) { return None; }
        Some(Self { version, sha, binary_dir, binaries })
    }

    fn home(&self, tools: &Path, id: &str, host: &str) -> PathBuf {
        tools.join("native").join(id).join(self.version).join(format!("{host}-{}", &self.sha[..16]))
    }

    fn directory_in(&self, home: &Path) -> PathBuf {
        if self.binary_dir == "." { home.to_owned() } else { home.join(self.binary_dir) }
    }
}

/// 🚪 Parses the explicit ordered verification request, including the launcher language option.
pub fn select_ids<'a>(args: &'a [String], flag: &str) -> Option<Vec<&'a str>> {
    let contract = native_version();
    let mut operands = Vec::new();
    let mut arguments = args.iter();
    while let Some(word) = arguments.next() {
        if word == flag {
            if arguments.next().is_none_or(|value| value.starts_with('-')) { return None; }
        } else if !word.strip_prefix(flag).is_some_and(|tail| tail.starts_with('=')) {
            if word.starts_with('-') { return None; }
            operands.push(word.as_str());
        }
    }
    let head = array(&contract["arguments"]);
    if operands.len() < head.len() || !head.iter().zip(&operands).all(|(expected, value)| expected == *value) {
        return None;
    }
    let ids = operands.split_off(head.len());
    (ids.len() as u64 <= contract["maximumRows"].as_u64()?).then_some(ids)
}

/// 📜 Selects explicit probes in caller order or the host-eligible authored default group.
pub fn select_probes<'a>(catalogue: &'a Value, ids: Vec<&'a str>, platform: &str) -> Option<Vec<(&'a str, VersionProbe)>> {
    if !ids.is_empty() {
        return ids.into_iter().map(|id| Some((id, VersionProbe::select(catalogue, id)?))).collect();
    }
    let group = catalogue["groups"]["all"].as_array()?;
    if catalogue["groups"]["all"] != super::TABLE["groups"]["all"] { return None; }
    let mut selected = Vec::with_capacity(group.len());
    for id in group {
        let name = id.as_str()?;
        let row = array(&catalogue["tools"]).iter().find(|row| row["id"] == name)?;
        if let Some(platforms) = row.get("platforms") {
            if !platforms.as_array()?.iter().any(|value| value == platform) { continue; }
        }
        selected.push((name, VersionProbe::select(catalogue, name)?));
    }
    Some(selected)
}

/// 🧮 An attested installation location and distribution selected from a toolchain document.
struct ArchiveInstallation<'a> {
    distribution: Distribution<'a>,
    home: PathBuf,
    directory: PathBuf,
    program: PathBuf,
    identity: String,
}

impl<'a> ArchiveInstallation<'a> {
    /// 🔎 Locates the configured binary without consulting command overrides or PATH.
    fn from_pin(probe: &VersionProbe, document: &'a Value, tools: &Path, host: &str) -> Option<Self> {
        let row = probe.row();
        let pointer = row["pin"]["pointer"].as_str()?.strip_suffix("/version")?;
        let executable = row["locate"][0]["executable"].as_str()?;
        Self::from_distribution(probe.id(), executable, Distribution::read(document.pointer(pointer)?, host)?, tools, host)
    }

    fn from_distribution(id: &str, executable: &str, distribution: Distribution<'a>, tools: &Path, host: &str) -> Option<Self> {
        let filename = format!("{executable}{}", std::env::consts::EXE_SUFFIX);
        if !distribution.binaries.iter().any(|binary| binary == &filename) { return None; }
        let home = distribution.home(tools, id, host);
        let directory = distribution.directory_in(&home);
        let program = directory.join(filename);
        let identity = format!("{id}:{}:{host}:{}", distribution.version, distribution.sha);
        Some(Self { distribution, home, directory, program, identity })
    }

    /// 🔑 Supplies the distribution expected by the common provisioned resolver.
    fn resolver_pin(&self) -> Value {
        json!({"sha256":self.distribution.sha,"extras":{"binaryDirectory":self.distribution.binary_dir}})
    }

    /// 🪪 Verifies the pinned receipt and all related binary hashes before spawning.
    fn valid_receipt(&self, tools: &Path, read: impl FnOnce(&Path) -> Option<Value>, cancelled: &dyn Fn() -> bool) -> bool {
        if self.home.ancestors().take_while(|path| *path != tools).any(|path| !path.symlink_metadata().is_ok_and(|metadata| metadata.is_dir())) { return false; }
        let Some(receipt) = read(&self.home.join(".toolchain.json")) else { return false; };
        if receipt["owner"] != "workspace:native-tools" || receipt["identity"] != self.identity { return false; }
        let Ok(workspace) = semio_framework_filesystem_workspace::Workspace::new(&self.home) else { return false; };
        self.distribution.binaries.iter().all(|name| {
            let name = name.as_str().expect("checked binary name");
            let member = if self.distribution.binary_dir == "." { name.to_owned() } else { format!("{}/{name}", self.distribution.binary_dir) };
            let Some(expected) = receipt["files"][&member].as_str() else { return false; };
            let mut hash = semio_framework_hash::Sha256::new();
            workspace.observe_bytes(&member, 1 << 30, cancelled, &mut |bytes| hash.update(bytes)).is_ok()
                && semio_framework_hash::hex_lower(&hash.finalize()) == expected
        })
    }
}

fn bun_pin_policy() -> &'static Value { &native_version()["runtimeProbe"]["bun"] }
fn rustup_policy() -> &'static Value { &native_version()["runtimeProbe"]["rustup"] }
fn dotnet_policy() -> &'static Value { &native_version()["runtimeProbe"]["dotnet"] }

pub(super) fn packaged_policy(id: &str) -> &'static Value { &native_version()["runtimeProbe"]["packaged"][id] }

pub(super) fn supports_packaged_release(id: &str, locator: &Value, pin: &Value, probe: &Value) -> bool {
    let policy = packaged_policy(id);
    locator == &policy["locator"] && pin["pointer"] == policy["pinPointer"] &&
        (policy["pattern"].is_null() || probe["pattern"] == policy["pattern"])
}

pub(super) fn cargo_policy() -> &'static Value { &native_version()["runtimeProbe"]["cargoInstalled"] }

pub(super) fn supports_cargo_install(id: &str, managed: &Value, path: &Value, pin: &Value) -> bool {
    if *managed != json!({"kind":"provisioned","family":"cargo","executable":id})
        || *path != json!({"kind":"path","names":[id],"directories":["~/.cargo/bin"]}) { return false; }
    let policy = cargo_policy();
    let lock = &policy["lock"];
    (array(&policy["literal"]).iter().any(|name| name == id) && pin["format"] == "value")
        || (lock["id"] == id && pin["format"] == "regex" && pin["file"] == lock["file"]
            && pin["pattern"] == lock["pattern"] && pin["flags"] == lock["flags"])
}

fn ecma_line_end(ch: char) -> bool { matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

fn ecma_line_starts(text: &str) -> impl Iterator<Item = &str> {
    std::iter::once(text).chain(text.char_indices().filter_map(|(index, ch)| ecma_line_end(ch)
        .then(|| &text[index + ch.len_utf8()..])))
}

pub(super) fn listed_dotnet_pin<'a>(pin: &'a str, output: &str) -> Option<&'a str> {
    let suffix = dotnet_policy()["lineSuffix"].as_str()?;
    ecma_line_starts(output).any(|line| line.strip_prefix(pin).is_some_and(|tail| tail.starts_with(suffix))).then_some(pin)
}

pub(super) fn supports_rustup_pin(id: &str, pin: &Value) -> bool {
    let policy = rustup_policy();
    match id {
        "rustup" => pin["format"] == policy["managerPinFormat"],
        "rust" => pin["format"] == policy["toolchainPinFormat"] && pin["pattern"] == policy["channelPattern"] && pin["flags"] == "m",
        _ => false,
    }
}

pub(super) fn supports_bun_pin(pin: &Value) -> bool {
    let policy = bun_pin_policy();
    let key = policy["packageManagerKey"].as_str().expect("authored package manager key");
    let prefix = policy["packageManagerPrefix"].as_str().expect("authored package manager prefix");
    let version = native_version()["versionCapture"].as_str().expect("authored version capture");
    pin["pattern"] == format!("\"{key}\"\\s*:\\s*\"{prefix}{version}\"") && pin.get("flags").is_none()
}

fn regex_space(ch: char) -> bool {
    matches!(ch, '\t'..='\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn assignment<'a>(input: &'a str, key: &str, separator: char) -> Option<&'a str> {
    let rest = input.strip_prefix(key)?.trim_start_matches(regex_space).strip_prefix(separator)?;
    Some(rest.trim_start_matches(regex_space))
}

fn rust_channel(input: &str) -> Option<&str> {
    let key = rustup_policy()["channelKey"].as_str()?;
    ecma_line_starts(input).find_map(|line| {
        let quoted = assignment(line, key, '=')?.strip_prefix('"')?;
        let (channel, _) = quoted.split_once('"')?;
        (!channel.is_empty()).then_some(channel)
    })
}

fn node_addon_pin(input: &str) -> Option<&str> {
    let (_, protocol) = input.split_once("\"Protocol\"")?;
    let key = "\"version\":";
    protocol.match_indices(key).find_map(|(index, _)| {
        let version = protocol[index + key.len()..].trim_start_matches(regex_space);
        let digits = version.bytes().take_while(u8::is_ascii_digit).count();
        (digits > 0).then(|| &version[..digits])
    })
}

fn cargo_lock_version(input: &str) -> Option<&str> {
    let lock = &cargo_policy()["lock"];
    let name = lock["name"].as_str()?;
    let prefix = lock["versionPrefix"].as_str()?;
    ecma_line_starts(input).find_map(|line| {
        let remainder = line.strip_prefix(name)?;
        let version = remainder.strip_prefix("\r\n").or_else(|| remainder.strip_prefix('\n'))?.strip_prefix(prefix)?;
        let (version, tail) = version.split_once('"')?;
        (!version.is_empty() && (tail.is_empty() || tail.starts_with(ecma_line_end))).then_some(version)
    })
}

fn package_manager(input: &str) -> Option<&str> {
    let policy = bun_pin_policy();
    let key = format!("\"{}\"", policy["packageManagerKey"].as_str()?);
    let prefix = format!("\"{}", policy["packageManagerPrefix"].as_str()?);
    input.char_indices().find_map(|(start, _)| {
        let version = assignment(&input[start..], &key, ':')?.strip_prefix(&prefix)?;
        let found = super::version_at(version)?;
        version[found.len()..].starts_with('"').then_some(found)
    })
}

/// 📌 The observed version pin and its JSON declaration when applicable.
pub struct Pin {
    pub version: String,
    pub document: Value,
}

/// 📏 Selects the authored bound for a repository version declaration.
pub fn pin_source_limit(probe: &VersionProbe) -> u64 {
    if probe.placement == Placement::CargoInstalled {
        cargo_policy()["lock"]["maximumBytes"].as_u64().expect("authored Cargo lock limit")
    } else {
        1 << 20
    }
}

/// 📖 Reads only the already attested source format of this version probe.
pub fn decode_pin(probe: &VersionProbe, bytes: &[u8]) -> Option<Pin> {
    let rule = &probe.row()["pin"];
    if rule["format"] == "value" {
        return Some(Pin { version: rule["value"].as_str()?.to_owned(), document: Value::Null });
    }
    if rule["format"] == "regex" {
        let text = String::from_utf8_lossy(bytes);
        let version = match probe.placement {
            Placement::Bun => package_manager(&text),
            Placement::Rustup => rust_channel(&text),
            Placement::CargoInstalled => cargo_lock_version(&text),
            Placement::NodeAddon => node_addon_pin(&text),
            _ => None,
        }?.to_owned();
        return Some(Pin { version, document: Value::Null });
    }
    let document: Value = serde_json::from_slice(bytes).ok()?;
    let value = document.pointer(rule["pointer"].as_str()?)?;
    let version = if probe.placement == Placement::Chromium {
        super::chromium::revision(value, rule)?
    } else if rule["format"] == "rows" {
        let fields = rule["where"].as_object()?;
        let selected = value.as_array()?.iter().find(|row| fields.iter().all(|(name, required)| &row[name] == required))?;
        selected[rule["field"].as_str()?].as_str()?
    } else {
        value.as_str()?
    }.to_owned();
    Some(Pin { version, document })
}

#[cfg(any(windows, test))]
#[path = "windows-node.rs"]
mod windows_node;
#[cfg(any(windows, test))]
pub(super) use windows_node::WindowsNodeLocations;

/// 🧷 Paths whose launch authority was already observed by the frontend.
#[derive(Default)]
pub struct RuntimeLocations {
    bun: Option<(String, PathBuf)>,
    search_directories: Vec<PathBuf>,
    #[cfg(windows)]
    windows_node: WindowsNodeLocations,
    home: Option<PathBuf>,
    dotnet_assets: Vec<Value>,
    dotnet_root: Option<PathBuf>,
    cargo_managed: Option<PathBuf>,
}

impl RuntimeLocations {
    /// 📄 Names the separate tool-setup Bun release declaration.
    pub fn bun_release_file() -> &'static str {
        bun_pin_policy()["releaseFile"].as_str().expect("authored Bun release file")
    }

    /// 📦 Binds the workspace Bun publication to the authenticated launcher distribution.
    pub fn establish_bun(&mut self, release: &Value, launcher: &Value, distribution: &Value, published: PathBuf) -> Option<()> {
        let release = release.pointer(bun_pin_policy()["releasePointer"].as_str()?)?;
        let version = release["version"].as_str()?;
        if release["runtime"] != "bun" || launcher["version"] != version { return None; }
        if !array(&bun_pin_policy()["launcherLibc"]).contains(&distribution["libc"]) { return None; }
        let chosen = array(&release["distributions"]).iter().find(|row| row["platform"] == distribution["platform"]
            && row["arch"] == distribution["arch"] && row["musl"] == false)?;
        if chosen["sha256"] != distribution["sha256"] { return None; }
        self.bun = Some((version.to_owned(), published));
        Some(())
    }

    /// 📄 Names the authored bootstrap installer declaration used by .NET setup.
    pub fn dotnet_asset_file() -> &'static str { dotnet_policy()["assetFile"].as_str().expect("authored .NET asset file") }

    /// 📦 Binds the available installer rows and the user's optional .NET search root.
    pub fn establish_dotnet(&mut self, bootstrap: &Value, root: Option<&Path>) -> Option<()> {
        self.dotnet_root = match root { Some(path) => Some(absolute_search_path(path)?), None => None };
        let policy = dotnet_policy();
        self.dotnet_assets = bootstrap.pointer(policy["assets"].as_str()?)?.as_array()?.iter()
            .filter(|row| row["tool"] == policy["installers"]["posix"] || row["tool"] == policy["installers"]["windows"])
            .cloned().collect();
        Some(())
    }

    fn dotnet_distribution<'a>(&'a self, version: &'a str, host: &str) -> Option<Distribution<'a>> {
        if !component(version) { return None; }
        let (platform, architecture) = host.split_once('-')?;
        let windows = platform == "win32";
        let family = if windows { "windows" } else { "posix" };
        let policy = dotnet_policy();
        let asset = self.dotnet_assets.iter().find(|row| row["tool"] == policy["installers"][family]
            && (!windows || row["arch"] == architecture))?;
        let sha = asset["sha256"].as_str().filter(|sha| sha.len() == 64 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
        Some(Distribution { version, sha, binary_dir: ".", binaries: policy["binaries"][family].as_array()? })
    }

    /// 🗄️ Names the storage partition used by the Cargo installation owner.
    pub fn cargo_partition() -> &'static str { cargo_policy()["partition"].as_str().expect("authored Cargo partition") }

    /// 📦 Resolves the managed Cargo binaries within the authorized storage partition.
    pub fn establish_cargo(&mut self, mut partition: PathBuf) -> Option<()> {
        for segment in array(&cargo_policy()["segments"]) { partition.push(segment.as_str()?); }
        self.cargo_managed = Some(absolute_search_path(&partition)?);
        Some(())
    }

    /// 🔍 Reconstructs an attested tool search path and defers ambiguous relative directories.
    pub fn establish_search(&mut self, home: PathBuf, launcher: &Path, warm_runtime: Option<&Path>, ambient: &std::ffi::OsStr) -> Option<()> {
        #[cfg(windows)]
        { self.windows_node = WindowsNodeLocations::read(|name| std::env::var_os(name).map(PathBuf::from)); }
        self.home = Some(absolute_search_path(&home)?);
        if let Some(directory) = warm_runtime { self.search_directories.push(absolute_search_path(directory)?); }
        self.search_directories.push(absolute_search_path(launcher)?);
        for directory in std::env::split_paths(ambient) {
            if !directory.as_os_str().is_empty() { self.search_directories.push(absolute_search_path(&directory)?); }
        }
        Some(())
    }

    fn program(&self, probe: &VersionProbe, pin: &str) -> Option<PathBuf> {
        if probe.placement == Placement::Bun {
            let (version, program) = self.bun.as_ref()?;
            return (version == pin).then(|| program.clone());
        }
        if probe.placement == Placement::CargoInstalled {
            let filename = format!("{}{}", probe.id(), std::env::consts::EXE_SUFFIX);
            let managed = self.cargo_managed.as_ref()?.join(filename);
            if managed.exists() { return Some(managed); }
        }
        #[cfg(windows)]
        if probe.placement == Placement::Node {
            if let Some(path) = self.windows_node.bootstrap(pin).filter(|path| path.exists()) { return Some(path); }
        }
        let policy = probe.path_locator()?;
        let home = self.home.as_ref()?;
        let declared = array(&policy["directories"]).iter().filter_map(|path| {
            let path = path.as_str()?;
            if let Some(suffix) = path.strip_prefix("~/") { return Some(home.join(suffix)); }
            if probe.placement == Placement::Dotnet && path == "$DOTNET_ROOT" { self.dotnet_root.clone() } else { None }
        });
        #[cfg(windows)]
        let declared = declared.chain(self.windows_node.program_directories(&policy["windowsProgramDirectories"]));
        declared.chain(self.search_directories.iter().cloned()).find_map(|directory| {
            array(&policy["names"]).iter().filter_map(|name| name.as_str())
                .map(|name| directory.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))).find(|path| path.exists())
        })
    }
}

fn absolute_search_path(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() || path.components().any(|part| matches!(part, std::path::Component::ParentDir)) { return None; }
    path.to_str()?;
    Some(path.components().collect())
}

struct InterpreterInstallation {
    marker: PathBuf,
    program: PathBuf,
}

impl InterpreterInstallation {
    fn locate(document: &Value, tools: &Path, series: &str, cancelled: &dyn Fn() -> bool) -> Option<Self> {
        let policy = &native_version()["interpreter"];
        let layout = document.pointer(policy["layout"].as_str()?)?.as_str()?;
        if !layout.split('/').all(component) { return None; }
        let platform = if cfg!(windows) { "windows" } else { "unix" };
        let executable = array(&policy["executables"][platform]).iter().map(Value::as_str).collect::<Option<PathBuf>>()?;
        let marker = policy["marker"].as_str()?;
        let prefix = format!("{}{series}.", policy["seriesPrefix"].as_str()?);
        let mut selected: Option<(String, Self)> = None;
        for entry in fs::read_dir(tools.join(layout)).ok()? {
            if cancelled() { return None; }
            let entry = entry.ok()?;
            let Ok(name) = entry.file_name().into_string() else { continue; };
            if !name.starts_with(&prefix) { continue; }
            if selected.as_ref().is_some_and(|(earlier, _)| !name.encode_utf16().cmp(earlier.encode_utf16()).is_gt()) { continue; }
            let program = entry.path().join(&executable);
            let marker = entry.path().join(marker);
            if marker.exists() && program.exists() { selected = Some((name, Self { marker, program })); }
        }
        selected.map(|(_, candidate)| candidate)
    }
}

enum Located<'a> {
    Archive(ArchiveInstallation<'a>),
    Dotnet(ArchiveInstallation<'a>),
    Interpreter(InterpreterInstallation),
    Runtime(PathBuf),
}

/// 📦 A concrete version probe installation selected by its authored locator.
pub struct Installation<'a>(Located<'a>);

pub(super) fn packaged_distribution<'a>(id: &str, document: &'a Value, host: &str) -> Option<&'a Value> {
    let (platform, arch) = host.split_once('-')?;
    let policy = packaged_policy(id);
    let pointer = policy["distributions"].as_str()?;
    let architecture = policy["architecture"].as_str()?;
    document.pointer(pointer)?.as_array()?.iter().find(|row| row["platform"] == platform && row[architecture] == arch
        && row["sha256"].as_str().is_some_and(|sha| sha.len() == 64 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())))
}

impl<'a> Installation<'a> {
    /// 🔍 Resolves a workspace provisioned version probe without environment executable overrides.
    pub fn locate(probe: &VersionProbe, pin: &'a Pin, tools: &Path, host: &str, runtime: &'a RuntimeLocations, cancelled: &dyn Fn() -> bool) -> Option<Self> {
        let located = match probe.placement {
            Placement::Archive => Located::Archive(ArchiveInstallation::from_pin(probe, &pin.document, tools, host)?),
            Placement::Interpreter => Located::Interpreter(InterpreterInstallation::locate(&pin.document, tools, &pin.version, cancelled)?),
            Placement::Dotnet => {
                let executable = probe.row()["locate"][0]["executable"].as_str()?;
                let managed = runtime.dotnet_distribution(&pin.version, host)
                    .and_then(|distribution| ArchiveInstallation::from_distribution(probe.id(), executable, distribution, tools, host))
                    .filter(|location| location.program.exists());
                match managed {
                    Some(location) => Located::Dotnet(location),
                    None => Located::Runtime(runtime.program(probe, &pin.version)?),
                }
            }
            Placement::Bun | Placement::Node | Placement::Rustup | Placement::CargoInstalled => Located::Runtime(runtime.program(probe, &pin.version)?),
            Placement::PackagedRelease | Placement::ContentDigest | Placement::PrintToolchain | Placement::Chromium | Placement::NodeAddon | Placement::Script => return None,
        };
        Some(Self(located))
    }

    /// 🏗️ Binds the exact managed release through the registry without applying executable overrides.
    pub fn packaged(probe: &VersionProbe, pin: &Pin, host: &str, registered: impl FnOnce(&Value) -> Option<PathBuf>) -> Option<Self> {
        let distribution = packaged_distribution(probe.id(), &pin.document, host)?;
        let directory = registered(distribution)?;
        let name = if probe.placement == Placement::ContentDigest {
            probe.id()
        } else {
            probe.row()["locate"][0]["executable"].as_str()?
        };
        Some(Self(Located::Runtime(directory.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))))
    }

    /// 🍎 Selects the hosts that require this managed content.
    pub fn digest_required(probe: &VersionProbe, host: &str) -> bool {
        host.split_once('-').is_some_and(|(platform, _)| packaged_policy(probe.id())["requiredPlatform"] == platform)
    }

    /// 🧮 Validates the pinned bytes without launching a process from the publication.
    pub fn matches_digest(&self, probe: &VersionProbe, pin: &Pin, host: &str, cancelled: &dyn Fn() -> bool) -> bool {
        let Some(row) = packaged_distribution(probe.id(), &pin.document, host) else { return false; };
        let Some((bytes, expected)) = row["bytes"].as_u64().zip(row["sha256"].as_str()) else { return false; };
        content_matches(self.program(), bytes, expected, cancelled)
    }

    /// 📍 Returns the installed program selected by the verdict's locator.
    pub fn program(&self) -> &Path {
        match &self.0 {
            Located::Archive(location) | Located::Dotnet(location) => &location.program,
            Located::Interpreter(location) => &location.program,
            Located::Runtime(program) => program,
        }
    }

    /// 🔗 Supplies the proof needed to compare a native archive with the common provisioned resolver.
    pub fn archive_binding(&self) -> Option<(&Path, Value)> {
        match &self.0 {
            Located::Archive(location) => Some((&location.directory, location.resolver_pin())),
            Located::Dotnet(_) | Located::Interpreter(_) | Located::Runtime(_) => None,
        }
    }

    /// 🏷 Checks the real receipt or marker required by the selected provisioned locator.
    pub fn installed(&self, tools: &Path, read: impl FnOnce(&Path) -> Option<Value>, cancelled: &dyn Fn() -> bool) -> bool {
        match &self.0 {
            Located::Archive(location) | Located::Dotnet(location) => location.valid_receipt(tools, read, cancelled),
            Located::Interpreter(location) => location.marker.exists() && location.program.exists(),
            Located::Runtime(program) => program.exists(),
        }
    }
}

/// 🌿 Prepends the authored native tool directories to the subprocess search path.
pub fn configure_path(command: &mut Command, document: &Value, tools: &Path, host: &str, runtimes: &RuntimeLocations) {
    let native = array(&native_version()["pathTools"]).iter().filter_map(|row| {
        let id = row["id"].as_str()?;
        let dist = Distribution::read(document.pointer(row["distribution"].as_str()?)?, host)?;
        Some(dist.directory_in(&dist.home(tools, id, host)))
    });
    let ambient = std::env::var_os("PATH").unwrap_or_default();
    let original = if runtimes.search_directories.is_empty() {
        std::env::split_paths(&ambient).filter(|path| !path.as_os_str().is_empty()).collect()
    } else {
        runtimes.search_directories.clone()
    };
    let path = native.chain(original);
    if let Ok(path) = std::env::join_paths(path) { command.env("PATH", path); }
}

pub(super) fn content_matches(path: &Path, bytes: u64, expected: &str, cancelled: &dyn Fn() -> bool) -> bool {
    if !path.symlink_metadata().is_ok_and(|metadata| metadata.is_file() && metadata.len() == bytes) { return false; }
    let Some((parent, name)) = path.parent().zip(path.file_name().and_then(|name| name.to_str())) else { return false; };
    let Ok(workspace) = semio_framework_filesystem_workspace::Workspace::new(parent) else { return false; };
    let mut hash = semio_framework_hash::Sha256::new();
    workspace.observe_bytes(name, bytes, cancelled, &mut |part| hash.update(part)).is_ok()
        && semio_framework_hash::hex_lower(&hash.finalize()) == expected
}

/// 🔬 Captures the complete answer of one admitted child; a child that cannot run, is refused or ends by a signal has no exit status.
pub fn ask(command: Command, cancelled: &(dyn Fn() -> bool + Sync)) -> super::complete::Answer {
    match capture_text::capture(command, limits(), cancelled) {
        Ok(result) if result.refusal.is_none() && result.child_signal.is_none() => super::complete::Answer { exit: result.exit, output: result.output },
        Ok(result) => super::complete::Answer { exit: None, output: result.output },
        Err(error) => super::complete::Answer { exit: None, output: error.to_string() },
    }
}

fn limits() -> capture_text::Limits {
    let policy = native_version();
    capture_text::Limits {
        bytes: policy["maximumProbeBytes"].as_u64().expect("authored byte limit") as usize,
        lines: policy["maximumProbeLines"].as_u64().expect("authored line limit") as usize,
    }
}

fn exit_message(program: &str, arguments: &[String], result: capture_text::CapturedText) -> String {
    let status = result.exit.map_or_else(|| "null".to_owned(), |code| code.to_string());
    let signal = result.child_signal.map_or_else(|| "null".to_owned(), signal_name);
    format!("{program} {} exited with status {status} signal {signal}\n{}", arguments.join(" "), result.output)
}

/// 📥 Captures and interprets one version child that may run for `limit`.
#[allow(clippy::too_many_arguments)]
pub fn observe_within(probe: &VersionProbe, command: Command, arguments: &[String], pin: &str, path: &Path, limit: Duration, language: &str, cancelled: &(dyn Fn() -> bool + Sync)) -> Report {
    let path = path.to_string_lossy();
    let failed = |message: &str| probe.observe(Observation::ProbeFailed { pin, message });
    let (captured, expired) = bounded::within(limit, cancelled, |stop| capture_text::capture(command, limits(), stop));
    match captured {
        _ if expired => probe.timed_out(pin, limit, language),
        Ok(result) if result.refusal.is_some() => failed(&result.refusal.unwrap_or_default()),
        Ok(result) if result.exit == Some(0) && result.child_signal.is_none() => probe.observe(Observation::Captured { pin, path: &path, output: &result.output }),
        Ok(result) => failed(&exit_message(&path, arguments, result)),
        Err(error) => failed(&format!("spawn {path} {error}")),
    }
}

/// 🪝️ Runs the hook script of a row: success means the pin is met, anything else that the tool is missing, with what the script said.
pub fn observe_script(probe: &VersionProbe, command: Command, arguments: &[String], pin: &str, limit: Duration, language: &str, cancelled: &(dyn Fn() -> bool + Sync)) -> Report {
    let program = command.get_program().to_string_lossy().into_owned();
    let (captured, expired) = bounded::within(limit, cancelled, |stop| capture_text::capture(command, limits(), stop));
    let refusal = match captured {
        _ if expired => return probe.timed_out(pin, limit, language),
        Ok(result) if result.exit == Some(0) && result.refusal.is_none() && result.child_signal.is_none() => None,
        Ok(result) => Some(result.refusal.clone().unwrap_or_else(|| exit_message(&program, arguments, result))),
        Err(error) => Some(format!("spawn {program} {error}")),
    };
    let refusal = refusal.map(|message| String::from_utf16_lossy(&message.encode_utf16().take(600).collect::<Vec<_>>()));
    probe.observe(Observation::Hook { pin, refusal: refusal.as_deref() })
}

#[cfg(not(unix))]
fn signal_name(signal: i32) -> String { signal.to_string() }

#[cfg(unix)]
fn signal_name(signal: i32) -> String {
    match signal {
        1 => "SIGHUP",
        2 => "SIGINT",
        6 => "SIGABRT",
        9 => "SIGKILL",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        15 => "SIGTERM",
        _ => return signal.to_string(),
    }.to_owned()
}
