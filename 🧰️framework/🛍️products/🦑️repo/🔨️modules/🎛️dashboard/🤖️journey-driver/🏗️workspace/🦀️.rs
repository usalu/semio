//! 🏗️ The journey workspace: isolated fixture metadata with free ports and immutable fixture code,
//! its own daemon (the daemon of a workspace is named after the workspace path) and the real `semio`.
//!
//! @see ../../🧪️tests/🧫️fixtures/🧭️journeys/🏗️workspace/📋️project.json

use semio_framework_test_fixtures::repo_root;
use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;
use std::sync::atomic::{AtomicUsize, Ordering};

static WORKSPACES: AtomicUsize = AtomicUsize::new(0);

const DASHBOARD: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard";
const FIXTURES: &str = "🧪️tests/🧫️fixtures/🧭️journeys";

/// 🧫️ The immutable fixtures of the journeys case below the repository root.
pub fn fixtures() -> PathBuf { repo_root!().join(DASHBOARD).join(FIXTURES) }

/// 🧫️ The portable human workflow vectors consumed by the terminal journeys.
pub fn journey_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json")).unwrap()
}

/// 📜️ Immutable fixture behavior, executed with the isolated workspace as its working directory.
pub fn fixture_script() -> PathBuf {
    fixtures().join("🏗️workspace/📜️script.ts").canonicalize().unwrap()
}

/// 🔢️ The sentinel ports of the fixture manifest that every copy replaces by free ones.
const PORT_A: u16 = 47101;
const PORT_B: u16 = 47102;

/// 🔎️ The first program called `name` on `PATH`.
pub fn which(name: &str) -> PathBuf {
    let paths = std::env::var_os("PATH").unwrap_or_default();
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    std::env::split_paths(&paths).map(|folder| folder.join(&exe)).find(|candidate| candidate.is_file()).unwrap_or_else(|| panic!("{name} is not on PATH"))
}

/// 🧪️ The executable the owner supplies: an absent or empty one is refused, an explicit one is kept as given.
pub fn binary_from(supplied: Option<std::ffi::OsString>) -> PathBuf {
    PathBuf::from(supplied.filter(|path| !path.is_empty()).expect("SEMIO_TEST_CLI from the owning dashboard journey target is required"))
}

/// 📦️ The executable the installation record of `SEMIO_BUILD_MODE` names, relative to the repository root.
fn installed_binary() -> Option<std::ffi::OsString> {
    let mode = std::env::var("SEMIO_BUILD_MODE").ok()?;
    let root = repo_root!();
    let record = root.join(".🧬semio/🦑️repo/⚡️cache/🎛️dashboard").join(&mode).join("installed.json");
    let installed: serde_json::Value = serde_json::from_slice(&std::fs::read(&record).ok()?).ok()?;
    Some(root.join(installed["path"].as_str()?).into_os_string())
}

/// 🧪️ The executable under test: `SEMIO_TEST_CLI`, else the installed dashboard of `SEMIO_BUILD_MODE`.
pub fn binary() -> PathBuf {
    binary_from(std::env::var_os("SEMIO_TEST_CLI").filter(|path| !path.is_empty()).or_else(installed_binary))
}

/// 🧭️ The actual fixture script is the authored file of the shared fixtures and the compiled-in vectors equal the committed ones.
pub fn assert_fixture_source() {
    let expected = fixtures().join("🏗️workspace/📜️script.ts").canonicalize().unwrap();
    assert_eq!(fixture_script(), expected);
    assert_eq!(std::fs::read(fixture_script()).unwrap(), std::fs::read(&expected).unwrap());
    let committed: serde_json::Value = serde_json::from_slice(&std::fs::read(fixtures().join("🔣️.json")).unwrap()).unwrap();
    assert_eq!(journey_fixture(), committed);
    assert_eq!(repo_root!().join(DASHBOARD).join(committed["nativeSources"]["script"].as_str().unwrap()).canonicalize().unwrap(), expected);
}

/// 🔒️ An absent or empty executable is refused naming its environment variable and an explicit one is retained without reading an installation record.
pub fn assert_binary_selection() {
    let cases = journey_fixture()["nativeSources"]["binaryCases"].clone();
    let environment = journey_fixture()["nativeSources"]["binaryEnvironment"].as_str().unwrap().to_string();
    for row in cases.as_array().unwrap() {
        let value = row["value"].as_str().map(std::ffi::OsString::from);
        let outcome = std::panic::catch_unwind(|| binary_from(value.clone()));
        match (row["accepted"].as_bool().unwrap(), outcome) {
            (true, Ok(path)) => assert_eq!(path, PathBuf::from(row["value"].as_str().unwrap())),
            (false, Err(refusal)) => assert!(refusal.downcast_ref::<String>().is_some_and(|message| message.contains(&environment)), "the refusal names {environment}"),
            (accepted, other) => panic!("accepted {accepted} but {other:?}"),
        }
    }
}

fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0)).and_then(|listener| listener.local_addr()).map(|address| address.port()).expect("a free port")
}

/// 🧰️ One isolated workspace and the daemon the binary starts for it.
pub struct Workspace {
    pub root: PathBuf,
    pub port_a: u16,
    pub port_b: u16,
    runtime: PathBuf,
}

impl Workspace {
    /// 📂 Generates short-lived metadata under the test artifact root without copying source code.
    pub fn new(_name: &str) -> Self {
        let source = fixtures().join("🏗️workspace");
        let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(|| std::env::temp_dir().join("semio-journeys"), PathBuf::from);
        std::fs::create_dir_all(&artifacts).unwrap();
        let artifacts = if artifacts.is_absolute() { artifacts } else { std::env::current_dir().unwrap().join(artifacts) };
        let index = WORKSPACES.fetch_add(1, Ordering::Relaxed);
        let base = artifacts.join(format!("j{:x}.{:x}", std::process::id(), index));
        let root = base.join("w");
        assert!(root.to_string_lossy().encode_utf16().count() <= 152, "journey roots must leave room for native logs within 256 UTF-16 units");
        std::fs::create_dir_all(root.join(".git")).expect("create the workspace");
        let (port_a, port_b) = (free_port(), free_port());
        let text = std::fs::read_to_string(source.join("📋️project.json")).unwrap().replace(&PORT_A.to_string(), &port_a.to_string()).replace(&PORT_B.to_string(), &port_b.to_string());
        let mut manifest: serde_json::Value = serde_json::from_str(&text).unwrap();
        for tool in manifest["metadata"]["semio"]["dashboard"]["tools"].as_array_mut().unwrap() {
            for argument in tool["command"].as_array_mut().unwrap() {
                if argument.as_str() == Some("{workspace}/📜️script.ts") { *argument = fixture_script().display().to_string().into(); }
            }
        }
        std::fs::write(root.join("📋️project.json"), serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let runtime = base.join("r");
        std::fs::create_dir_all(&runtime).unwrap();
        Self { root: std::fs::canonicalize(&root).unwrap(), port_a, port_b, runtime }
    }

    /// 🎚️ Adds the portable choice/flag/text fixture only to the journey that exercises its form.
    pub fn with_form_tool(name: &str) -> Self {
        Self::with_fixture_tool(name, "localizedForm")
    }

    /// 🐚️ Uses the immutable production developer operation with a test-owned original invocation.
    pub fn with_terminal_tool(name: &str) -> Self {
        Self::with_fixture_tool(name, "workspaceTerminal")
    }

    pub fn with_fixture_tool(name: &str, key: &str) -> Self {
        let workspace = Self::new(name);
        let path = workspace.root.join("📋️project.json");
        let mut manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let fixture = journey_fixture();
        let mut tool = fixture[key]["tool"].clone();
        if key == "workspaceTerminal" { tool["parameters"][1]["default"] = fixture[key][if cfg!(windows) { "windowsShell" } else { "unixShell" }].clone(); }
        tool["command"][1] = fixture_script().display().to_string().into();
        manifest["metadata"]["semio"]["dashboard"]["tools"].as_array_mut().unwrap().push(tool);
        std::fs::write(path, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        workspace
    }

    /// 🌐️ Observes the authored named-worker test at the actual subprocess boundary.
    pub fn worker_test_tool() -> Self {
        let workspace = Self::new("named worker test");
        let project = workspace.root.join("📋️project.json");
        let root = repo_root!().join("📋️project.json");
        let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(root).unwrap()).unwrap();
        let tools = "/metadata/semio/dashboard/tools";
        let mut tool = manifest.pointer(tools).unwrap().as_array().unwrap().iter().find(|row| row["id"] == "fleet-test-worker").unwrap().clone();
        let command = tool["command"].as_array_mut().unwrap();
        assert_eq!(command[0], "repo");
        command.splice(..1, ["bun".into(), fixture_script().display().to_string().into(), "test-file-argv".into()]);
        let mut local: serde_json::Value = serde_json::from_slice(&std::fs::read(&project).unwrap()).unwrap();
        local.pointer_mut(tools).unwrap().as_array_mut().unwrap().push(tool);
        std::fs::write(project, serde_json::to_vec_pretty(&local).unwrap()).unwrap();
        workspace
    }

    /// 🎯️ The authored Test File declaration, optionally observed by a fixture at the process boundary.
    pub fn with_test_file_tool() -> Self { Self::test_file_tool(true) }

    fn test_file_tool(argument_probe: bool) -> Self {
        let workspace = Self::new("test file launcher");
        let project = workspace.root.join("📋️project.json");
        let root = repo_root!().join("📋️project.json");
        let authored: serde_json::Value = serde_json::from_slice(&std::fs::read(root).unwrap()).unwrap();
        let tools = |value: &serde_json::Value| value.pointer("/metadata/semio/dashboard/tools").unwrap().as_array().unwrap().clone();
        let fixture = journey_fixture();
        let mut tool = tools(&authored).into_iter().find(|row| row["id"] == fixture["testFileLaunch"]["toolId"]).unwrap();
        let command = tool["command"].as_array_mut().unwrap();
        assert_eq!(command[0], "repo");
        if argument_probe { command.splice(..1, ["bun".into(), fixture_script().display().to_string().into(), "test-file-argv".into()]); }
        let mut local: serde_json::Value = serde_json::from_slice(&std::fs::read(&project).unwrap()).unwrap();
        local.pointer_mut("/metadata/semio/dashboard/tools").unwrap().as_array_mut().unwrap().push(tool);
        std::fs::write(project, serde_json::to_vec_pretty(&local).unwrap()).unwrap();
        workspace
    }

    /// 🧪️ Pairs the unchanged Test File declaration with the invoking Repo gate and its native plan laws.
    pub fn native_test_file(path: &str) -> (Self, Vec<(String, String)>) {
        let workspace = Self::test_file_tool(false);
        let checkout = repo_root!();
        let registry_path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";
        let policy_root = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file";
        let policy_path = format!("{policy_root}/🔣️.json");
        let registry: serde_json::Value = serde_json::from_slice(&std::fs::read(checkout.join(registry_path)).unwrap()).unwrap();
        let policy: serde_json::Value = serde_json::from_slice(&std::fs::read(checkout.join(&policy_path)).unwrap()).unwrap();
        let mut files = vec![registry_path.to_owned(), registry["language"]["protocol"].as_str().unwrap().into(), policy_path,
            format!("{policy_root}/🧬️schema/🔣️.json"), format!("{policy_root}/📖️texts/🔣️.json"),
            "🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json".into()];
        files.extend(policy["tables"].as_array().unwrap().iter().map(|row| row["table"].as_str().unwrap().to_owned()));
        for file in files {
            let target = workspace.root.join(&file);
            assert!(target.to_string_lossy().encode_utf16().count() <= 256, "test-file law path too long: {}", target.display());
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::copy(checkout.join(file), target).unwrap();
        }
        std::fs::write(workspace.root.join("package.json"), r#"{"workspaces":[]}"#).unwrap();
        let test_file = workspace.root.join(path);
        let module = test_file.parent().unwrap();
        std::fs::create_dir_all(module).unwrap();
        std::fs::write(module.join("go.mod"), "module fixture.test/journey\n").unwrap();
        std::fs::write(test_file, "package journey\n").unwrap();
        let executable = std::env::var_os("SEMIO_TOOL_REPO").map(PathBuf::from).expect("the owning Repo launcher is required");
        let name = if cfg!(windows) { "repo.exe" } else { "repo" };
        assert!(executable.is_absolute() && executable.is_file() && executable.file_name().unwrap().eq_ignore_ascii_case(std::ffi::OsStr::new(name)), "expected absolute Repo launcher");
        let executable_dir = executable.parent().unwrap();
        let inherited_path = std::env::var_os("PATH").unwrap_or_default();
        let paths = std::env::join_paths(std::iter::once(executable_dir.to_path_buf()).chain(std::env::split_paths(&inherited_path))).unwrap();
        let mut env = workspace.env();
        env.extend([("PATH".into(), paths.into_string().unwrap()), ("SEMIO_WORKSPACE_ROOT".into(), workspace.root.display().to_string()),
            ("SEMIO_REPO_PROFILE".into(), "1".into()), ("SEMIO_SOURCE_SNAPSHOT_MODE".into(), "off".into()), ("SEMIO_BUILD_TOOL".into(), "semio".into())]);
        for key in ["SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT", "SEMIO_SOURCE_SNAPSHOT_FRESH"] {
            env.push((key.into(), String::new()));
        }
        (workspace, env)
    }

    /// 💾️ The bounded local preference journal of this isolated test workspace.
    pub fn preference_path(&self) -> PathBuf { self.runtime.join("p.jsonl") }

    /// 🌐️ Where the independent opener records the exact address the UI handed it.
    pub fn opened_url_path(&self) -> PathBuf { self.runtime.join("opened.json") }

    /// 🧾️ A durable independent receipt unaffected by native terminal hard wrapping.
    pub fn terminal_receipt_path(&self) -> PathBuf { self.runtime.join("t.json") }

    /// 📐️ Physical console cursor facts of the immutable fixture width probe.
    pub fn width_probe_path(&self) -> PathBuf { self.runtime.join("width.json") }

    /// 📏️ Verifies the actual native files remain within the repository's cross-platform path budget.
    pub fn assert_paths(&self) {
        fn maximum(path: &Path) -> usize {
            let length = path.to_string_lossy().encode_utf16().count();
            assert!(length <= 256, "journey path exceeds 256 UTF-16 units: {}", path.display());
            if path.is_dir() { std::fs::read_dir(path).unwrap().map(|entry| maximum(&entry.unwrap().path())).max().unwrap_or(length).max(length) } else { length }
        }
        maximum(self.root.parent().unwrap());
    }

    /// 🧱 A workspace that also carries `count` generated tools in a second project (for the launcher search load).
    pub fn with_bulk_tools(name: &str, count: usize) -> Self {
        let workspace = Self::new(name);
        let tools: Vec<String> = (0..count).map(|index| format!(r#"{{"id":"bulk-{index:06}","verb":"{}","command":["bun","--version"]}}"#, ["dev", "build", "test", "check"][index % 4])).collect();
        std::fs::create_dir_all(workspace.root.join("bulk")).unwrap();
        std::fs::write(workspace.root.join("bulk/📋️project.json"), format!(r#"{{"name":"journey-bulk","metadata":{{"semio":{{"dashboard":{{"tools":[{}]}}}}}}}}"#, tools.join(","))).unwrap();
        workspace
    }

    /// 🌍️ The environment every process of this workspace gets: its own socket directory and no inherited nesting.
    pub fn env(&self) -> Vec<(String, String)> {
        vec![
            ("SEMIO_DASHBOARD_RUNTIME_DIR".into(), self.runtime.display().to_string()),
            ("SEMIO_DASHBOARD_INSTANCE".into(), String::new()),
            ("SEMIO_DASHBOARD_CONFIG".into(), self.preference_path().display().to_string()),
            ("JOURNEY_TERMINAL_RECORD".into(), self.terminal_receipt_path().display().to_string()),
            ("JOURNEY_WIDTH_RECORD".into(), self.width_probe_path().display().to_string()),
            ("SEMIO_LANGUAGE".into(), "en".into()),
            ("SEMIO_APPEARANCE".into(), String::new()),
            ("SEMIO_LOCKED_TERMINOLOGY".into(), String::new()),
            ("SEMIO_DASHBOARD_RENDERER".into(), String::new()),
            ("SEMIO_DASHBOARD_LAYOUT".into(), String::new()),
            ("SEMIO_DASHBOARD_PREFIX".into(), String::new()),
        ]
    }

    /// ⌨️ Runs `semio args…` in the workspace and waits for it.
    pub fn cli(&self, args: &[&str]) -> Output {
        let mut command = Command::new(binary());
        command.args(args).current_dir(&self.root).stdin(Stdio::null()).envs(self.env());
        command.output().expect("run semio")
    }

    /// 📄 `semio args…` as stdout text, failing the test with stderr when the exit code is not 0.
    pub fn ok(&self, args: &[&str]) -> String {
        let output = self.cli(args);
        assert!(output.status.success(), "semio {args:?} exited {:?}\nstdout:\n{}\nstderr:\n{}", output.status.code(), String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// 🔌️ Fetches `http://127.0.0.1:port/path` with a plain socket (no HTTP library in the oracle's way).
    pub fn get(port: u16, path: &str) -> Result<(u16, String), String> {
        let mut stream = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(3)).map_err(|error| error.to_string())?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
        write!(stream, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").map_err(|error| error.to_string())?;
        let mut response = String::new();
        stream.read_to_string(&mut response).map_err(|error| error.to_string())?;
        let status = response.split_whitespace().nth(1).and_then(|code| code.parse().ok()).ok_or_else(|| format!("no status in {response:?}"))?;
        Ok((status, response.split("\r\n\r\n").nth(1).unwrap_or_default().to_string()))
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = self.cli(&["daemon", "stop"]);
        std::thread::sleep(Duration::from_millis(300));
        if std::env::var_os("SEMIO_KEEP_WORKSPACES").is_some() { println!("[kept] {}", self.root.display()); return; }
        let _ = std::fs::remove_dir_all(&self.runtime);
        if let Some(base) = self.root.parent() { let _ = std::fs::remove_dir_all(base); }
    }
}
