//! 🔎 Resolves registered tool commands on a host using the declared workspace pins and locator order.
use crate::{pin, rows as array, Value};
use std::fs;
use std::path::{Path, PathBuf};

const TOOLCHAINS: &str = include_str!("../../🏗️build/🧰️toolchains/🔣️.json");
const NATIVE_COMPILER: &str = include_str!("../🛠️native-compiler/🧬️schema/🔣️.json");

fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }
fn path_text(path: &Path) -> String { path.to_string_lossy().into_owned() }
fn document(source: &str) -> Value { serde_json::from_str(source).expect("authored tool declaration") }

/// 🖥️ Identifies the host and the interpreter supplied by its launcher.
pub struct Host<'a> {
    pub platform: &'a str,
    pub architecture: &'a str,
    pub runtime: Option<&'a Path>,
    pub variable: &'a dyn Fn(&str) -> Option<String>,
}

impl<'a> Host<'a> {
    /// 🧭 Maps the native OS and architecture to tool registry host names.
    pub fn current(runtime: Option<&'a Path>, variable: &'a dyn Fn(&str) -> Option<String>) -> Self {
        Self {
            platform: match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", os => os },
            architecture: match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", arch => arch },
            runtime, variable,
        }
    }
}

/// 🗂️ Maps a declared machine partition to its physical directory.
pub type Partition = fn(&Path, &str, &dyn Fn(&str) -> Option<String>) -> PathBuf;

fn executable(path: &Path) -> bool {
    if !path.is_file() { return false; }
    #[cfg(unix)]
    {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        unsafe extern "C" { fn access(path: *const std::ffi::c_char, mode: std::ffi::c_int) -> std::ffi::c_int; }
        CString::new(path.as_os_str().as_bytes()).is_ok_and(|path| unsafe { access(path.as_ptr(), 1) == 0 })
    }
    #[cfg(not(unix))]
    true
}

fn directory_names(path: &Path) -> Vec<String> {
    fs::read_dir(path).into_iter().flatten().filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok()).collect()
}

/// 🧒 Describes the selected program and the operands surrounding caller input.
#[derive(Default)]
pub struct Command {
    pub path: String,
    pub prefix: Vec<String>,
    pub suffix: Vec<String>,
}

impl Command {
    fn new(path: &Path) -> Self { Self { path: path_text(path), ..Self::default() } }
}

struct Attempts<'a>(Option<&'a mut Vec<String>>);

impl Attempts<'_> {
    fn record(&mut self, render: impl FnOnce() -> String) {
        let value = render();
        if let Some(output) = self.0.as_mut() { output.push(value); }
    }
}

/// 🧭 Reports the command, matching locator, attempted names and captured pin.
pub struct Resolution {
    pub command: Option<Command>,
    pub source: String,
    pub tried: Vec<String>,
    pub pin: Value,
}

/// 🧰 Resolves multiple tools against a single workspace pin observation.
pub struct Resolver<'a> {
    root: &'a Path,
    registry: &'a Value,
    host: Host<'a>,
    pins: std::cell::RefCell<pin::Sources>,
    partition_path: Partition,
}

impl<'a> Resolver<'a> {
    /// 📂 Binds the physical checkout, host and machine partition routing for this inventory.
    pub fn new(root: &'a Path, registry: &'a Value, host: Host<'a>, partition_path: Partition) -> Self {
        Self { root, registry, host, pins: std::cell::RefCell::new(pin::Sources::new(root)), partition_path }
    }

    /// 🚪 Resolves a primary, declared alias, or genuine sibling executable.
    pub fn command(&self, entry: &Value, requested: Option<&str>) -> Resolution {
        self.resolve_command(entry, 0, requested)
    }

    fn home(&self) -> PathBuf {
        [if self.host.platform == "win32" { "USERPROFILE" } else { "HOME" }, "HOME"].into_iter()
            .filter_map(self.host.variable).find(|value| !value.is_empty()).map(PathBuf::from).or_else(std::env::home_dir).unwrap_or_default()
    }

    fn partition(&self, name: &str) -> PathBuf {
        (self.partition_path)(self.root, self.registry["partitions"][name].as_str().unwrap_or(name), self.host.variable)
    }

    fn path_entries(&self) -> Vec<PathBuf> {
        (self.host.variable)("PATH").or_else(|| (self.host.variable)("Path")).into_iter()
            .flat_map(|path| std::env::split_paths(&path).filter(|path| !path.as_os_str().is_empty()).collect::<Vec<_>>()).collect()
    }

    fn with_suffix(&self, path: &Path) -> Option<Command> {
        if executable(path) { return Some(Command::new(path)); }
        if self.host.platform != "win32" { return None; }
        let path = path_text(path);
        let extensions = (self.host.variable)("PATHEXT").unwrap_or_else(|| ".EXE;.CMD;.BAT".into());
        extensions.split(';').filter(|suffix| !suffix.is_empty()).map(|suffix| PathBuf::from(format!("{path}{}", suffix.to_lowercase())))
            .find(|path| executable(path)).map(|path| Command::new(&path))
    }

    fn package_roots(&self) -> impl Iterator<Item = PathBuf> + 'a {
        crate::package_roots(self.root, array(&self.registry["packageRoots"]).iter().map(text))
    }

    fn python(&self, interpreter: &str) -> Option<PathBuf> {
        static DECLARATION: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| document(TOOLCHAINS));
        let python = &DECLARATION["python"];
        let series = text(&python["interpreters"][interpreter]["series"]);
        let host = format!("{}-{}", self.host.platform, self.host.architecture);
        let distribution = array(&python["cpython"]["series"][series]["distributions"]).iter().find(|row| row["host"] == host)?;
        let mut path = self.partition("tools").join(text(&python["layout"]["interpreters"])).join(text(&distribution["directory"]));
        if distribution["binaryDirectory"] != "." { path.push(text(&distribution["binaryDirectory"])); }
        Some(path.join(text(array(&distribution["binaries"]).first()?)))
    }

    fn native_compiler(&self) -> Option<Command> {
        if self.host.platform != "linux" { return None; }
        static DECLARATION: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| document(NATIVE_COMPILER));
        let policy = &DECLARATION["definitions"]["Protocol"]["const"];
        if array(&policy["explicitEnvironment"]).iter().any(|name| (self.host.variable)(text(name)).is_some()) {
            return None;
        }
        let machine = policy["architectures"][self.host.architecture].as_str()?;
        if self.path_entries().iter().any(|directory| ["cc", "gcc", "clang"].into_iter().any(|name| executable(&directory.join(name)))) {
            return None;
        }
        let library = PathBuf::from(text(&policy["libraryDirectory"]));
        for base in [self.home().join(".local/share/flatpak/runtime"), PathBuf::from("/var/lib/flatpak/runtime")] {
            let base = base.join(text(&policy["sdk"])).join(machine);
            let branches = directory_names(&base);
            if branches.len() as u64 > policy["maximumBranches"].as_u64().unwrap_or(0) { continue; }
            let version = |name: &str| name.split_once('.').and_then(|(major, minor)| Some((major.parse::<u32>().ok()?, minor.parse::<u32>().ok()?)));
            let mut versions: Vec<_> = branches.iter().filter_map(|name| version(name).map(|version| (version, name))).collect();
            versions.sort_by_key(|(version, _)| std::cmp::Reverse(*version));
            for (_, branch) in versions {
                let path = base.join(branch).join("active/files/bin").join(text(&policy["compiler"]));
                if !executable(&path) { continue; }
                let canonical = path.canonicalize().ok()?;
                let root = canonical.parent()?.parent()?;
                let library = [library.clone(), library.join(format!("{machine}-linux-gnu"))].into_iter()
                    .find(|candidate| candidate.join("libc.so").exists()).unwrap_or_else(|| library.clone());
                return Some(Command { path: path_text(&canonical), prefix: Vec::new(), suffix: vec![
                    format!("-B{}", text(&policy["linkerDirectory"])), format!("-L{}", library.display()),
                    format!("-isystem{}", root.join("include").display()), format!("-isystem{}", root.join("include").join(format!("{machine}-linux-gnu")).display()),
                ] });
            }
        }
        None
    }

    fn via(&self, name: &str, depth: usize) -> Option<Command> {
        if depth > 4 { return None; }
        let entry = array(&self.registry["tools"]).iter().find(|entry| entry["id"] == name)?;
        self.resolve_command(entry, depth + 1, None).command
    }

    fn locate(&self, entry: &Value, rule: &Value, pin: &Value, tried: &mut Vec<String>, depth: usize, secondary: Option<&str>) -> Option<Command> {
        let id = text(&entry["id"]);
        let primary = text(&entry["commands"][0]);
        match text(&rule["kind"]) {
            "environment" => {
                let name = text(&rule["name"]);
                tried.push(name.into());
                let path = (self.host.variable)(name).or_else(|| (self.host.variable)(&format!("SEMIO_TOOL_{}", id.to_ascii_uppercase().replace('-', "_"))))?;
                (!path.is_empty() && Path::new(&path).exists()).then_some(Command { path, ..Command::default() })
            }
            "runtime" => {
                tried.push("runtime".into());
                let runtime = self.host.runtime?;
                let filename = runtime.file_name()?.to_str()?;
                let name = filename.strip_suffix(".exe").unwrap_or(filename);
                array(&entry["commands"]).iter().any(|command| command == name).then(|| Command::new(runtime))
            }
            "provisioned" => {
                let host = format!("{}-{}", self.host.platform, self.host.architecture);
                let digest = array(&pin["digests"]).iter().find(|row| {
                    (row["platform"] == self.host.platform || row["platform"] == "any")
                        && (row["architecture"] == self.host.architecture || row["architecture"] == "any")
                        && pin::matches(&row["extras"], &entry["pin"]["digests"]["hostExtras"])
                });
                let executable = if let Some(name) = secondary {
                    let windows_name = format!("{name}.exe");
                    let binaries = array(&digest?["extras"]["binaries"]);
                    binaries.iter().any(|row| row == name || row == &windows_name).then_some(name)?
                } else {
                    text(&rule["executable"])
                };
                let (directory, needs_digest) = self.provisioned_layout(rule, text(&pin["version"]), digest, &host);
                let path = directory.join(executable);
                tried.push(path_text(&path));
                (!needs_digest || digest.is_some()).then(|| self.with_suffix(&path)).flatten()
            }
            "managed-python" => {
                let path = self.python(text(&rule["interpreter"]))?;
                tried.push(path_text(&path));
                path.exists().then(|| Command::new(&path))
            }
            "package-script" | "script" => {
                let direct = rule["kind"] == "script";
                let script = direct.then(|| self.root.join(text(&rule["path"])));
                let packages = (!direct).then(|| self.package_roots().map(|root| root.join(text(&rule["package"])).join(text(&rule["script"]))));
                let via = std::cell::OnceCell::new();
                for path in script.into_iter().chain(packages.into_iter().flatten()) {
                    tried.push(path_text(&path));
                    if !path.exists() { continue; }
                    if let Some(command) = via.get_or_init(|| self.via(text(&rule["via"]), depth)) {
                        let mut found = Command { path: command.path.clone(), prefix: command.prefix.clone(), suffix: Vec::new() };
                        found.prefix.push(path_text(&path));
                        found.prefix.extend(array(&rule["prefix"]).iter().map(|value| text(value).to_owned()));
                        return Some(found);
                    }
                }
                None
            }
            "native-compiler" => {
                tried.push("installed native compiler SDK".into());
                self.native_compiler()
            }
            "path" => {
                tried.push(format!("PATH {primary}"));
                let directories = self.path_entries().into_iter().chain(array(&rule["directories"]).iter().map(|path| match text(path) {
                    "~" => self.home(),
                    path => path.strip_prefix("~/").map_or_else(|| PathBuf::from(path), |tail| self.home().join(tail)),
                }));
                let names = secondary.map_or_else(|| rule["names"].as_array().map_or_else(|| vec![primary], |rows| rows.iter().map(text).collect()), |name| vec![name]);
                directories.flat_map(|directory| names.iter().map(move |name| directory.join(name))).find_map(|path| self.with_suffix(&path))
            }
            _ => None,
        }
    }

    fn provisioned_layout(&self, rule: &Value, version: &str, digest: Option<&Value>, host: &str) -> (PathBuf, bool) {
        let mut directory = self.partition(text(&rule["partition"]));
        let mut needs_digest = false;
        for segment in array(&rule["segments"]).iter().map(text) {
            needs_digest |= segment.contains("{sha256") || segment.contains("{extra:");
            let name = provisioned_segment(segment, digest, version, host);
            if name != "." { directory.push(name); }
        }
        (directory, needs_digest)
    }

    /// 📦 Resolves only the declared provisioned location for an independently selected distribution.
    pub fn provisioned_directory(&self, entry: &Value, version: &str, distribution: &Value) -> Option<PathBuf> {
        let rule = array(&entry["locate"]).iter().find(|rule| rule["kind"] == "provisioned")?;
        let host = format!("{}-{}", self.host.platform, self.host.architecture);
        Some(self.provisioned_layout(rule, version, Some(distribution), &host).0)
    }

    fn resolve_command(&self, entry: &Value, depth: usize, requested: Option<&str>) -> Resolution {
        let pin = pin::read(&entry["pin"], &mut self.pins.borrow_mut());
        let mut result = Resolution { command: None, source: "missing".into(), tried: Vec::new(), pin };
        if !array(&entry["platforms"]).iter().any(|platform| platform == self.host.platform) {
            result.tried.push(format!("platform {}", self.host.platform));
            return result;
        }
        let secondary = requested.filter(|name| entry["commands"][0] != *name);
        let invocation = secondary.and_then(|name| array(&entry["invocations"]).iter().find(|row| row["command"] == name));
        let secondary = secondary.filter(|_| invocation.is_none());
        for rule in array(&entry["locate"]) {
            if secondary.is_some() && rule["kind"] != "path" && rule["kind"] != "provisioned" { continue; }
            if let Some(mut command) = self.locate(entry, rule, &result.pin, &mut result.tried, depth, secondary) {
                if let Some(alias) = invocation {
                    command.prefix.extend(array(&alias["prefix"]).iter().map(|value| text(value).to_owned()));
                }
                result.command = Some(command);
                result.source = text(&rule["kind"]).into();
                break;
            }
        }
        result
    }
}

fn provisioned_segment(segment: &str, digest: Option<&Value>, version: &str, host: &str) -> String {
    let empty = Value::Null;
    let digest = digest.unwrap_or(&empty);
    let sha = text(&digest["sha256"]);
    let mut expanded = String::new();
    let mut remaining = segment;
    while let Some((head, substitution)) = remaining.split_once('{') {
        expanded.push_str(head);
        let Some((key, tail)) = substitution.split_once('}') else {
            expanded.push('{'); expanded.push_str(substitution);
            return expanded;
        };
        match key {
            "sha256" => expanded.push_str(sha),
            "version" => expanded.push_str(version),
            "host" => expanded.push_str(host),
            key if key.starts_with("sha256:") => {
                let length = key[7..].parse::<usize>().unwrap_or(sha.len());
                expanded.extend(sha.chars().take(length));
            }
            key if key.starts_with("extra:") => expanded.push_str(&pin::scalar(&digest["extras"][&key[6..]]).unwrap_or_default()),
            key => { expanded.push('{'); expanded.push_str(key); expanded.push('}'); }
        }
        remaining = tail;
    }
    expanded.push_str(remaining);
    expanded
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn attempted_locations_are_formatted_only_for_a_detailed_report() {
        let fixture = document(include_str!("../🧪️tests/🔎️resolve/package-roots.json"));
        let mut visited = 0;
        for pair in array(&fixture["expected"]) {
            Attempts(None).record(|| { visited += 1; text(pair).to_owned() });
        }
        assert_eq!(visited, 0);
        let mut report = Vec::new();
        for pair in array(&fixture["expected"]) {
            Attempts(Some(&mut report)).record(|| { visited += 1; text(pair).to_owned() });
        }
        assert_eq!(visited, report.len());
        assert_eq!(json!(report), fixture["expected"]);
    }

    #[test]
    fn managed_wasm_paths_match_the_shared_resolver_vectors() {
        let registry = crate::authored();
        let fixture = document(include_str!("../🧪️tests/🔎️resolve/wasm-tools.json"));
        let digest = json!({"sha256":"a".repeat(64), "extras":{}});
        for row in array(&fixture) {
            let entry = array(&registry["tools"]).iter().find(|entry| entry["id"] == row["tool"]).unwrap();
            let rule = array(&entry["locate"]).iter().find(|rule| rule["kind"] == "provisioned").unwrap();
            let platform = text(&row["platform"]);
            let host = format!("{platform}-arm64");
            let partition = text(&registry["partitions"][text(&rule["partition"])]).to_owned();
            let directories = array(&rule["segments"]).iter().map(|segment| provisioned_segment(text(segment), Some(&digest), "130", &host));
            let executable = format!("{}{}", text(&rule["executable"]), if platform == "win32" { ".exe" } else { "" });
            let result = std::iter::once(partition).chain(directories).chain([executable]).collect::<Vec<_>>().join("/");
            assert_eq!(result, text(&row["path"]), "{row}");
        }
    }

    #[test]
    fn managed_cpp_paths_match_the_shared_resolver_vectors() {
        let registry = crate::authored();
        let fixture = document(include_str!("../🧪️tests/🔎️resolve/cpp-tools.json"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(7).unwrap();
        for row in array(&fixture) {
            let entry = array(&registry["tools"]).iter().find(|entry| entry["id"] == row["tool"]).unwrap();
            let rule = array(&entry["locate"]).iter().find(|rule| rule["kind"] == "provisioned").unwrap();
            let host = Host { platform: text(&row["platform"]), architecture: text(&row["arch"]), runtime: None, variable: &|_| None };
            let resolver = Resolver::new(root, registry, host, |workspace, part, _| workspace.join(part));
            let pins = pin::read(&entry["pin"], &mut resolver.pins.borrow_mut());
            let command = text(&row["command"]);
            let secondary = (entry["commands"][0] != command).then_some(command);
            let mut tried = Vec::new();
            resolver.locate(entry, rule, &pins, &mut tried, 0, secondary);
            let expected = text(&row["path"]).trim_end_matches(".exe");
            assert_eq!(tried, [path_text(&root.join(expected))], "{row}");
        }
    }
}
