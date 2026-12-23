//! 🕸️ CLI: `semio-os-mcp stdio [--folder <dir> | --hub <url> --space <id>] [Design notes](README.md#source-notes-1).

use crate::root::{HttpOptions, HubOptions, StdioOptions, run_http, run_stdio};
use semio_os_mcp_capabilities::catalog_source_discovery::discover_catalog_source;
use semio_os_mcp_catalog::catalog::{audit_source, description_findings};
use semio_os_mcp_foundation::agent_credential::{AgentCredentialSource, CredentialExchangeProtocolV1, install_credential_exchange_protocols_v1};
use semio_os_mcp_inference_hub::service::{RemoteInferenceProtocolV1, install_remote_inference_protocols_v1};
use semio_os_mcp_port::policy::AutoApprovePolicy;
use semio_os_mcp_schema::schema::schema_mirror_json;


enum Mode {
    Stdio(StdioOptions),
    Http(HttpOptions),
    /// 🚨️ `semio-os-mcp audit [--folder <dir>]` — compiles the catalog source from the committed [Design notes](README.md#source-notes-27).
    Audit { folder: String },
}

fn parse_scopes(raw: &str) -> Vec<String> {
    raw.split(',').map(str::trim).filter(|scope| !scope.is_empty()).map(str::to_string).collect()
}

/// 🚦️ `--auto-approve never|readonly|all` — the launch-time human decision that waives the approval
/// gate when no `elicitation`-capable client and no attached OS shell can be asked. An unknown value
/// is a hard argv error, never a silent downgrade to `never`.
fn parse_auto_approve(raw: &str) -> Result<AutoApprovePolicy, String> {
    AutoApprovePolicy::parse(raw).ok_or_else(|| format!("--auto-approve expects never|readonly|all, got `{raw}`"))
}

/// 🏠️ Hub/space selection accepts a delegated credential file path, never credential bytes in world-readable argv.
/// The delegation UI supplies the private credential file for MCP clients that cannot inherit bootstrap descriptors.
#[derive(Default)]
struct HubArgs {
    pub(crate) base_url: Option<String>,
    pub(crate) space_id: Option<String>,
    credential_file: Option<String>,
    credential_fd: Option<i32>,
}

impl HubArgs {
    fn into_options(self) -> Result<Option<HubOptions>, String> {
        let credential = match (self.credential_file, self.credential_fd) {
            (Some(_), Some(_)) => return Err("--credential-file and --credential-fd are mutually exclusive".to_string()),
            (Some(path), None) => Some(AgentCredentialSource::File(path)),
            (None, Some(descriptor)) => Some(AgentCredentialSource::Descriptor(descriptor)),
            (None, None) => None,
        };
        match (self.base_url, self.space_id) {
            (None, None) if credential.is_some() => Err("an agent credential requires --hub <url> --space <id>".to_string()),
            (None, None) => Ok(None),
            (Some(base_url), Some(space_id)) => Ok(Some(HubOptions { base_url, space_id, credential })),
            (Some(_), None) => Err("--hub requires --space <id>".to_string()),
            (None, Some(_)) => Err("--space requires --hub <url>".to_string()),
        }
    }
}

/// 🔢️ `--credential-fd <n>`. In `stdio` mode descriptors 0/1/2 are this process's MCP framing
/// channel and descriptor 3 is the local-bootstrap envelope, so none of them may be re-used for a
/// delegation — a launcher that wants to pipe the credential passes another inherited descriptor.
fn parse_credential_fd(raw: &str, stdio_mode: bool) -> Result<i32, String> {
    let descriptor: i32 = raw.parse().map_err(|_| "--credential-fd must be a descriptor number".to_string())?;
    if descriptor < 0 {
        return Err("--credential-fd must be non-negative".to_string());
    }
    if descriptor == 3 {
        return Err("--credential-fd 3 is the local-bootstrap envelope; pass another descriptor".to_string());
    }
    if stdio_mode && descriptor <= 2 {
        return Err("--credential-fd 0/1/2 carry this process's stdio MCP framing; pass another descriptor or use --credential-file".to_string());
    }
    Ok(descriptor)
}

/// 🎟️ Reads the required independently authored Host policies without scalar conversion or renewal.
pub(crate) fn parse_host_driver_policy(original: &str) -> Result<semio_plugin_host::GuestRelayDriverPolicy, String> {
    let policy: semio_plugin_host::GuestRelayDriverPolicy = semio_framework_pack_json::from_json_str(original, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    policy.root.validate().map_err(|error| error.to_string())?;
    Ok(policy)
}

fn read_host_driver_policy(path: &str) -> Result<semio_plugin_host::GuestRelayDriverPolicy, String> {
    parse_host_driver_policy(&std::fs::read_to_string(path).map_err(|error| error.to_string())?)
}

/// ⚖️ Refuses, at start, a driver policy and an operation policy under which no operation could ever be issued, naming both
/// files, the field and the two numbers.
pub(crate) fn require_fitting_policies(driver_path: &str, driver: semio_plugin_host::GuestRelayDriverPolicy, operation_path: &str, operation: semio_os_mcp_port::channel_port::HostOperationPolicy) -> Result<(), String> {
    let caps = semio_os_mcp_plugin_runtime::plugin_artifact_channel::operation_caps(driver, operation);
    let Some((field, reserved, available)) = caps.reserve_shortfall(caps.maximum_lifetime_microseconds) else { return Ok(()) };
    Err(format!(
        "operation policy `{operation_path}` does not fit driver policy `{driver_path}`: `{field}` is {available}, and the reserves take {reserved}; raise it above the reserves or lower them — Die Betriebsrichtlinie `{operation_path}` passt nicht zur Treiberrichtlinie `{driver_path}`: `{field}` ist {available}, die Reserven belegen {reserved}; den Wert über die Reserven anheben oder diese senken"
    ))
}

/// 🧮️ Reads the explicit per-operation cleanup policy without accepting unknown authority fields.
fn read_host_operation_policy(path:&str)->Result<semio_os_mcp_port::channel_port::HostOperationPolicy,String>{
    let text=std::fs::read_to_string(path).map_err(|error|format!("cannot read host operation policy: {error}"))?;
    parse_host_operation_policy(&text)
}

/// 🧾️ The native decoder mirrors the language-neutral per-operation policy schema.
pub(crate) fn parse_host_operation_policy(text:&str)->Result<semio_os_mcp_port::channel_port::HostOperationPolicy,String>{
    let original:semio_framework_value::DslValue=semio_framework_pack_json::from_json_str(text,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error|error.to_string())?;
    let value=serde_json::Value::from(original);
    let object=value.as_object().ok_or("host operation policy must be an object")?;
    if object.len()!=4||value["scope"]!="per-operation"{return Err("host operation policy requires only scope per-operation, cleanup, transit and infrastructure".into())}
    for section in ["cleanup","transit","infrastructure"]{
        let retained=value[section]["retained"].as_object().ok_or("explicit retained limits are required")?;
        if retained.len()!=5||["maximumItems","maximumCopyBytes","maximumCapacityBytes","maximumReleaseBytes","maximumDepth"].iter().any(|axis|retained.get(*axis).and_then(serde_json::Value::as_u64).is_none_or(|value|value==0||value>u64::from(u32::MAX))){return Err("retained requires exactly five positive cross-platform axes".into())}
    }
    let reserve:semio_os_mcp_port::channel_port::HostOperationPolicy=serde_json::from_value(value).map_err(|error|error.to_string())?;
    if [reserve.cleanup.work_fuel,reserve.cleanup.execution_fuel,reserve.cleanup.maximum_microseconds,reserve.transit.work_fuel,reserve.infrastructure.work_fuel].iter().any(|value|*value==0||*value>9007199254740991){return Err("cleanup fuel and duration must be positive".into())}
    Ok(reserve)
}

pub(crate) fn parse_stdio_args(argv: &mut impl Iterator<Item = String>) -> Result<StdioOptions, String> {
    let mut host_driver_policy = None;
    let mut operation_policy = None;
    let (mut host_driver_policy_path, mut operation_policy_path) = (String::new(), String::new());
    let mut options_folder = None;
    let mut options_principal = None;
    let mut options_scopes = Vec::new();
    let mut options_auto_approve = AutoApprovePolicy::default();
    let mut options_no_bridge = false;
    let mut hub = HubArgs::default();
    while let Some(flag) = argv.next() {
        match flag.as_str() {
            "--operation-policy" => {
                operation_policy_path = argv.next().ok_or("--operation-policy requires a JSON path")?;
                operation_policy = Some(read_host_operation_policy(&operation_policy_path)?);
            }
            "--host-driver-policy" => {
                host_driver_policy_path = argv.next().ok_or("--host-driver-policy requires a JSON path")?;
                host_driver_policy = Some(read_host_driver_policy(&host_driver_policy_path)?);
            }
            "--folder" => options_folder = Some(argv.next().ok_or("--folder requires a value")?),
            "--hub" => hub.base_url = Some(argv.next().ok_or("--hub requires a value")?),
            "--space" => hub.space_id = Some(argv.next().ok_or("--space requires a value")?),
            "--credential-file" => hub.credential_file = Some(argv.next().ok_or("--credential-file requires a path")?),
            "--credential-fd" => hub.credential_fd = Some(parse_credential_fd(&argv.next().ok_or("--credential-fd requires a descriptor number")?, true)?),
            "--principal" => options_principal = Some(argv.next().ok_or("--principal requires a value")?),
            "--scopes" => options_scopes = parse_scopes(&argv.next().ok_or("--scopes requires a comma-separated value")?),
            "--auto-approve" => options_auto_approve = parse_auto_approve(&argv.next().ok_or("--auto-approve requires never|readonly|all")?)?,
            "--no-bridge" => options_no_bridge = true,
            other => return Err(format!("unknown flag {other}")),
        }
    }
    let hub = hub.into_options()?;
    if options_folder.is_some() && hub.is_some() {
        return Err("--folder and --hub are mutually exclusive".to_string());
    }
    if let (Some(driver), Some(operation)) = (host_driver_policy, operation_policy) {
        require_fitting_policies(&host_driver_policy_path, driver, &operation_policy_path, operation)?;
    }
    Ok(StdioOptions { host_driver_policy: host_driver_policy.ok_or("--host-driver-policy is required")?, operation_policy:operation_policy.ok_or("--operation-policy is required")?, folder:options_folder, hub, principal:options_principal, scopes:options_scopes, auto_approve:options_auto_approve, no_bridge:options_no_bridge })
}

pub(crate) fn parse_http_args(argv: &mut impl Iterator<Item = String>) -> Result<HttpOptions, String> {
    let mut host_driver_policy = None;
    let mut operation_policy = None;
    let (mut host_driver_policy_path, mut operation_policy_path) = (String::new(), String::new());
    let mut port: u16 = 6300;
    let mut bind = "127.0.0.1".to_string();
    let mut folder = None;
    let mut hub = HubArgs::default();
    let mut principal = None;
    let mut scopes = Vec::new();
    let mut audit_dir = None;
    let mut allow_origin = Vec::new();
    let mut allow_plaintext_remote = false;
    let mut auto_approve = AutoApprovePolicy::default();
    while let Some(flag) = argv.next() {
        match flag.as_str() {
            "--operation-policy" => {
                operation_policy_path = argv.next().ok_or("--operation-policy requires a JSON path")?;
                operation_policy = Some(read_host_operation_policy(&operation_policy_path)?);
            }
            "--host-driver-policy" => {
                host_driver_policy_path = argv.next().ok_or("--host-driver-policy requires a JSON path")?;
                host_driver_policy = Some(read_host_driver_policy(&host_driver_policy_path)?);
            }
            "--port" => port = argv.next().ok_or("--port requires a value")?.parse().map_err(|_| "--port must be a number".to_string())?,
            "--bind" => bind = argv.next().ok_or("--bind requires a value")?,
            "--folder" => folder = Some(argv.next().ok_or("--folder requires a value")?),
            "--hub" => hub.base_url = Some(argv.next().ok_or("--hub requires a value")?),
            "--space" => hub.space_id = Some(argv.next().ok_or("--space requires a value")?),
            "--credential-file" => hub.credential_file = Some(argv.next().ok_or("--credential-file requires a path")?),
            "--credential-fd" => hub.credential_fd = Some(parse_credential_fd(&argv.next().ok_or("--credential-fd requires a descriptor number")?, false)?),
            "--principal" => principal = Some(argv.next().ok_or("--principal requires a value")?),
            "--scopes" => scopes = parse_scopes(&argv.next().ok_or("--scopes requires a comma-separated value")?),
            "--audit-dir" => audit_dir = Some(argv.next().ok_or("--audit-dir requires a value")?),
            "--allow-origin" => allow_origin.push(argv.next().ok_or("--allow-origin requires a value")?),
            "--allow-plaintext-remote" => allow_plaintext_remote = true,
            "--auto-approve" => auto_approve = parse_auto_approve(&argv.next().ok_or("--auto-approve requires never|readonly|all")?)?,
            other => return Err(format!("unknown flag {other}")),
        }
    }
    let hub = hub.into_options()?;
    if folder.is_some() && hub.is_some() {
        return Err("--folder and --hub are mutually exclusive".to_string());
    }
    if let (Some(driver), Some(operation)) = (host_driver_policy, operation_policy) {
        require_fitting_policies(&host_driver_policy_path, driver, &operation_policy_path, operation)?;
    }
    Ok(HttpOptions { host_driver_policy: host_driver_policy.ok_or("--host-driver-policy is required")?, operation_policy:operation_policy.ok_or("--operation-policy is required")?, port, bind, folder, hub, principal, scopes, audit_dir, allow_origin, auto_approve, allow_plaintext_remote })
}

/// 🚨️ `audit` takes one optional `--folder <dir>` (default `.`) and nothing else — it never opens a
/// workspace, never claims hub authority and never talks to a shell; it reads committed descriptors.
fn parse_audit_args(argv: &mut impl Iterator<Item = String>) -> Result<String, String> {
    let mut folder = ".".to_string();
    while let Some(flag) = argv.next() {
        match flag.as_str() {
            "--folder" => folder = argv.next().ok_or("--folder requires a value")?,
            other => return Err(format!("unknown flag {other}")),
        }
    }
    Ok(folder)
}

fn parse_args() -> Result<Mode, String> {
    let mut argv = std::env::args().skip(1);
    let Some(mode) = argv.next() else {
        return Err(
            "usage: semio-os-mcp <stdio|http|audit|schemas> [stdio/http: --host-driver-policy <path> --operation-policy <path>] [--folder <dir> | --hub <url> --space <id> [--credential-file <path> | --credential-fd <n>]] [--principal <id>] [--scopes a,b] [--auto-approve never|readonly|all] [stdio-only: --no-bridge] [http-only: --port <p> --bind <addr> --audit-dir <dir> --allow-origin <origin> --allow-plaintext-remote]".to_string()
        );
    };
    match mode.as_str() {
        "stdio" => Ok(Mode::Stdio(parse_stdio_args(&mut argv)?)),
        "http" => Ok(Mode::Http(parse_http_args(&mut argv)?)),
        "audit" => Ok(Mode::Audit { folder: parse_audit_args(&mut argv)? }),
        other => Err(format!("unknown mode `{other}` — only `stdio`/`http`/`audit`/`schemas` are implemented by this binary")),
    }
}


/// 🏷️ Exact hub-authority carriers the OS/hub processes export by name — `S_USER`/`VITE_S_USER`
/// (`🏛️ShellHost`'s identity pin), `S_HUB_URL`/`VITE_S_HUB_URL` (`🌐️vite`'s hub origin define) and
/// `S_SESSION` (the local-bootstrap session pin). Every one of them is stripped by
/// `🌎️hub/🔐️auth/📤️credential-delivery`'s `sealedDirectChildEnvironment`, so seeing one here means
/// this process was NOT spawned through the sealing path.
const PROTECTED_CREDENTIAL_NAMES: [&str; 6] = ["S_USER", "VITE_S_USER", "S_HUB_URL", "VITE_S_HUB_URL", "S_SESSION", "VITE_S_SESSION"];

/// 🧱 Transport-credential carriers that are authority by their own bare name, whatever sets them.
const PROTECTED_CREDENTIAL_HEADER_NAMES: [&str; 2] = ["AUTHORIZATION", "COOKIE"];

/// 🔤️ The only namespaces whose variables this OS product mints; a credential-shaped suffix under
/// one of them is a hub carrier, while the same word under a foreign namespace is not.
const PROTECTED_CREDENTIAL_NAMESPACES: [&str; 2] = ["S_", "VITE_S_"];

/// 🚨️ Credential-shaped suffixes, matched only inside a namespace above.
const PROTECTED_CREDENTIAL_MARKERS: [&str; 7] = ["TOKEN", "SESSION", "CREDENTIAL", "BEARER", "CAPABILITY", "AUTHORIZATION", "COOKIE"];

/// 🔍️ Decides whether one already-upper-cased variable name carries hub authority. Deliberately NOT
/// a bare substring scan of the whole environment: a host harness that names its own benign
/// variables `CLAUDE_CODE_SESSION_ID`, `TMUX_SESSION`, `GH_TOKEN` or `VSCODE_SESSION_ID` carries no
/// hub credential, and rejecting those made this binary unusable as the child of every session
/// oriented client — which is the one client `.mcp.json` exists for.
pub(crate) fn protected_credential_environment_name(key: &str) -> bool {
    PROTECTED_CREDENTIAL_NAMES.contains(&key)
        || PROTECTED_CREDENTIAL_HEADER_NAMES.contains(&key)
        || PROTECTED_CREDENTIAL_NAMESPACES
            .iter()
            .filter_map(|namespace| key.strip_prefix(namespace))
            .any(|suffix| PROTECTED_CREDENTIAL_MARKERS.iter().any(|marker| suffix.contains(marker)))
}

fn protected_credential_environment_is_absent() -> bool {
    std::env::vars_os().all(|(key, value)| {
        let key = key.to_string_lossy().to_ascii_uppercase();
        if key == "S_LOCAL_CREDENTIAL_FD" {
            return value == "3";
        }
        !protected_credential_environment_name(&key)
    })
}

#[cfg(unix)]
fn inherited_credential_fd_is_closed() -> bool {
    unsafe extern "C" {
        fn fcntl(fd: i32, command: i32, ...) -> i32;
    }
    (unsafe { fcntl(3, 1) }) < 0
}

#[cfg(windows)]
fn inherited_credential_fd_is_closed() -> bool {
    unsafe extern "C" {
        fn _get_osfhandle(fd: i32) -> isize;
    }
    (unsafe { _get_osfhandle(3) }) == -1
}

fn benign_direct_child_environment_is_preserved() -> bool {
    std::env::var("SEMIO_DIRECT_CHILD_BENIGN").ok().as_deref() == Some("preserved")
}

/// 🧊️ The isolated compile worker's whole body — see `main`'s `compile-component` branch.
fn compile_component_worker() -> Result<i32, String> {
    let mut argv = std::env::args().skip(2);
    let (mut engine, mut out, mut component_bytes) = (None, None, None);
    while let Some(flag) = argv.next() {
        match flag.as_str() {
            "--engine" => engine = Some(argv.next().ok_or("--engine requires a value")?),
            "--out" => out = Some(std::path::PathBuf::from(argv.next().ok_or("--out requires a value")?)),
            "--component-bytes" => component_bytes = Some(argv.next().ok_or("--component-bytes requires a value")?.parse::<usize>().map_err(|error| error.to_string())?),
            other => return Err(format!("unknown flag {other}")),
        }
    }
    let (engine, out) = (engine.ok_or("--engine is required")?, out.ok_or("--out is required")?);
    let result = semio_plugin_host::compile_component_isolated(&engine, std::io::stdin().lock(), component_bytes.ok_or("--component-bytes is required")?, &out);
    if let Err(error) = &result {
        eprintln!("[semio-os-mcp compile-component] {error}");
    }
    Ok(semio_plugin_host::isolated_compile_exit_code(result))
}

/// 🪞️ Credential-free schema export and isolated component compilation run before the serving-mode process seal.
/// `schemas` emits the full os.mcp draft-07 mirror; `compile-component` reads stdin and exits, and its cold worker is killed after its last requester cancels.
pub fn run_mcp_entrypoint(services:Vec<RemoteInferenceProtocolV1>, credentials: Vec<CredentialExchangeProtocolV1>) {
    if let Err(error) = install_credential_exchange_protocols_v1(credentials) { eprintln!("MCP credential protocol inventory refused: {}", error.message); std::process::exit(1); }
    if let Err(error)=install_remote_inference_protocols_v1(services) {eprintln!("MCP installed service inventory refused: {}",error.message);std::process::exit(1);}
    if std::env::args().nth(1).as_deref() == Some("schemas") {
        print!("{}", schema_mirror_json());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("compile-component") {
        std::process::exit(match compile_component_worker() {
            Ok(status) => status,
            Err(message) => {
                eprintln!("[semio-os-mcp compile-component] {message}");
                1
            }
        });
    }
    if !protected_credential_environment_is_absent() {
        eprintln!("[semio-os-mcp] protected parent environment was not sealed");
        std::process::exit(1);
    }
    let has_local_credential = std::env::var("S_LOCAL_CREDENTIAL_FD").ok().as_deref() == Some("3");
    if has_local_credential && !benign_direct_child_environment_is_preserved() {
        eprintln!("[semio-os-mcp] benign direct-child environment was not preserved");
        std::process::exit(1);
    }
    if has_local_credential
        && semio_os_kernel::os_directory::identity::claim_inherited_local_hub_credential("mcp").is_err()
    {
        eprintln!("[semio-os-mcp] protected MCP credential claim failed");
        std::process::exit(1);
    }
    if std::env::args().any(|arg| arg == "--assert-no-local-credential-state") {
        std::process::exit(if inherited_credential_fd_is_closed() && protected_credential_environment_is_absent() && benign_direct_child_environment_is_preserved() { 0 } else { 1 });
    }
    if std::env::var("SEMIO_DIRECT_CHILD_PROBE").ok().as_deref() == Some("1") {
        let status = std::env::current_exe().ok().and_then(|executable| {
            std::process::Command::new(executable)
                .arg("--assert-no-local-credential-state")
                .env_remove("S_LOCAL_CREDENTIAL_FD")
                .env_remove("SEMIO_DIRECT_CHILD_PROBE")
                .status()
                .ok()
        });
        if !status.is_some_and(|status| status.success()) {
            eprintln!("[semio-os-mcp] direct-child descendant seal failed");
            std::process::exit(1);
        }
    }
    let mode = match parse_args() {
        Ok(mode) => mode,
        Err(message) => {
            eprintln!("[semio-os-mcp] {message}");
            std::process::exit(1);
        }
    };
    if let Mode::Audit { folder } = &mode {
        let source = discover_catalog_source(Some(std::path::Path::new(folder)));
        let findings = audit_source(&source);
        for finding in &findings {
            println!("{}", finding.message());
        }
        let undescribed = description_findings(&source);
        for finding in &undescribed {
            println!("{}", finding.message());
        }
        println!("semio-os-mcp audit: {} finding(s), {} description finding(s) over {} descriptor(s) under {folder}", findings.len(), undescribed.len(), source.descriptors.len());
        std::process::exit(if findings.is_empty() && undescribed.is_empty() { 0 } else { 1 });
    }
    serve_on_worker_stack(move || {
        let result = match mode {
            Mode::Stdio(options) => run_stdio(options),
            Mode::Http(options) => run_http(options),
            Mode::Audit { .. } => unreachable!("handled above"),
        };
        if let Err(error) = result {
            error.exit()
        }
    });
}

/// 🪜️ Runs the serving mode on a thread that owns [`semio_framework_async::WORKER_STACK_BYTES`]: the operating system's main stack (8 MiB on macOS and Linux, 1 MiB on Windows) is smaller than one channel exchange needs.
fn serve_on_worker_stack(serve: impl FnOnce() + Send + 'static) {
    let serving = std::thread::Builder::new().name("semio-mcp-serve".to_string()).stack_size(semio_framework_async::WORKER_STACK_BYTES).spawn(serve);
    let ended = match serving {
        Ok(thread) => thread.join(),
        Err(error) => {
            eprintln!("[semio-os-mcp] the serving thread did not start: {error}");
            std::process::exit(1);
        }
    };
    if ended.is_err() {
        std::process::exit(101);
    }
}

#[cfg(test)]
#[path = "🧪️tests/🪜️serving-stack/🦀️.rs"]
mod serving_stack;
