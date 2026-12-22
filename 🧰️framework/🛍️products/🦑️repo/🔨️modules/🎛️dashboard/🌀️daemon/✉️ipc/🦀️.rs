//! ✉️ The dashboard wire: the frames a client and the workspace daemon exchange, the task identity
//! that travels with a session, and the workspace paths both ends agree on.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json

use super::agent_jobs;
use dashboard_fleet::{Request as FleetRequest, Snapshot as FleetSnapshot, StatusView};
use dashboard_launch::{Launch, LaunchProcess, Ready, Stop, TaskLabel};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// 🔢 The wire revision both ends state when a connection opens; a mismatch is reported, never tolerated silently.
pub const PROTOCOL: u32 = 6;
pub const MAX_ATTACH_RESUME: usize = 128;
pub const KIND_CONTROL: u8 = 1;
pub const KIND_OUTPUT: u8 = 2;
pub const KIND_INPUT: u8 = 3;
pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;
/// 📦 The most terminal bytes one output or input frame carries.
pub const MAX_CHUNK_BYTES: usize = 64 * 1024;
const MAX_ENVIRONMENT_PAIRS: usize = 8192;
const MAX_GROUP_MEMBERS: usize = 64;
pub const BUILD_TOOL_ENVIRONMENT: &str = "SEMIO_BUILD_TOOL";
/// 🗣️ The variable through which a task learns the language of the dashboard that started it; the repo CLI reads it before every operating system setting.
pub const TASK_LANGUAGE_ENVIRONMENT: &str = "SEMIO_LANGUAGE";

/// 🌐️ The environment entry that makes a task speak `language` (`en`, `de`), for `SpawnGroup::from_launch`.
pub fn task_language(language: &str) -> (String, String) { (TASK_LANGUAGE_ENVIRONMENT.to_string(), language.to_string()) }
pub use dashboard_build_graph as build_authority;

/// 🏗️ Reads the client's last selected build tool with native environment-name semantics.
pub fn build_tool_environment(environment: &[(String, String)]) -> Option<&str> {
    environment.iter().rev().find(|(name, _)| if cfg!(windows) { name.eq_ignore_ascii_case(BUILD_TOOL_ENVIRONMENT) } else { name == BUILD_TOOL_ENVIRONMENT }).map(|(_, value)| value.as_str())
}

fn dashboard_default_build_tool(root: &Path) -> std::io::Result<String> {
    build_authority::default_build_tool(root).map_err(|error| std::io::Error::new(error.kind(), format!(
        "Cannot read workspace build policy / Arbeitsbereich-Baurichtlinie kann nicht gelesen werden: {}: {error}",
        build_authority::build_policy_path(root).display()
    )))
}

/// 📌️ Pins the effective tool before reuse, reading the actual neutral workspace default at most once.
pub fn bind_build_tools<'a>(root: &Path, inherited: Option<&str>, commands: impl IntoIterator<Item = &'a mut SessionCommand>) -> std::io::Result<()> {
    let mut default = None;
    for command in commands {
        if !command.uses_build_tool(root) { continue; }
        let tool = match command.selected_build_tool(root, inherited) {
            Some(tool) => tool.to_string(),
            None => { if default.is_none() { default = Some(dashboard_default_build_tool(root)?); } default.as_ref().unwrap().clone() },
        };
        if !build_authority::is_build_tool(&tool) { return Err(std::io::Error::other("neutral build tool required")); }
        command.env.retain(|(name, _)| if cfg!(windows) { !name.eq_ignore_ascii_case(BUILD_TOOL_ENVIRONMENT) } else { name != BUILD_TOOL_ENVIRONMENT });
        command.env.push((BUILD_TOOL_ENVIRONMENT.to_string(), tool));
    }
    Ok(())
}

/// 📂 Canonical workspace paths retain native command-runtime spelling on Windows.
pub fn canonical_path(path: &Path) -> PathBuf {
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(windows)]
    {
        let text = path.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") { return PathBuf::from(format!(r"\\{rest}")); }
        if let Some(rest) = text.strip_prefix(r"\\?\") { return PathBuf::from(rest); }
    }
    path
}

/// 🎛️ Client → daemon control envelope (JSON).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ClientMsg {
    Hello { client_id: String, protocol: u32, build_id: String, #[serde(default)] env: Vec<(String, String)> },
    Attach {
        client_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "present")]
        resume: Option<Vec<String>>,
    },
    Watch {},
    Subscribe { session_id: String },
    Unsubscribe { session_id: String },
    Detach {},
    Spawn { session_id: String, command: Box<SessionCommand> },
    SpawnGroup {
        group_id: String, stop: GroupStop, members: Vec<GroupMember>, #[serde(default)] requires: Vec<GroupMember>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "present")] receipt: Option<LaunchReceipt>,
    },
    Input { session_id: String, data: Vec<u8> },
    Resize { session_id: String, cols: u16, rows: u16 },
    TaskAction { request_id: String, session_id: String, incarnation: String, action: TaskAction },
    StopRun { session_id: String, pid: u32, started_ms: u64 },
    StopLaunch { session_id: String, receipt: LaunchReceipt },
    StopGroup { group_id: String },
    KillGroup { group_id: String },
    Forget { session_id: String },
    List {},
    FleetWatch { request: FleetRequest },
    ObserveAgentJob { workspace: String, job: agent_jobs::Job },
    WatchAgentJobs { workspace: String },
    FleetUnwatch {},
    Shutdown {},
    Ping {},
}

/// 🎛️ A single-session operation guarded by its selected incarnation.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskAction { Stop, Kill, Restart }

/// 🧾️ The daemon reports action admission separately from ordinary session updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum TaskActionOutcome {
    Accepted { session: Box<SessionInfo> },
    Refused { code: ErrorCode, message: String },
}

/// 📣 Daemon → client control envelope (JSON).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ServerMsg {
    Attached { daemon_pid: u32, protocol: u32, build_id: String },
    LaunchEpoch { epoch: String },
    SessionChanged { session: Box<SessionInfo> },
    TaskActionResult { request_id: String, session_id: String, outcome: TaskActionOutcome },
    SessionRemoved { session_id: String },
    Sessions { sessions: Vec<SessionInfo>, #[serde(default)] more: bool },
    ReplayStart { session_id: String, #[serde(default)] truncated: bool },
    ReplayComplete { #[serde(default, skip_serializing_if = "Option::is_none")] session_id: Option<String> },
    Error { message: String, #[serde(default, skip_serializing_if = "Option::is_none")] code: Option<ErrorCode>, #[serde(default, skip_serializing_if = "Option::is_none")] session_id: Option<String> },
    Pong {},
    Fleet { snapshot: Box<FleetSnapshot> },
    FleetStatus { status: Box<StatusView> },
    AgentJobs { workspace: String, jobs: Vec<agent_jobs::Observed> },
    Shutdown {},
}



/// 🚨 The kinds of failure an error message names; the schema lists the same words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode { Protocol, Decode, Invalid, HelloRequired, UnknownSession, UnknownGroup, AlreadyRunning, Limit, ViewLimit, Spawn, NotRunning, StaleTask, StaleLaunch, InputBacklog }

impl ErrorCode {
    pub const ALL: [Self; 14] = [Self::Protocol, Self::Decode, Self::Invalid, Self::HelloRequired, Self::UnknownSession, Self::UnknownGroup, Self::AlreadyRunning, Self::Limit, Self::ViewLimit, Self::Spawn, Self::NotRunning, Self::StaleTask, Self::StaleLaunch, Self::InputBacklog];

    /// 🔤 The word the wire and the schema use for the kind.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Protocol => "protocol", Self::Decode => "decode", Self::Invalid => "invalid", Self::HelloRequired => "hello_required", Self::UnknownSession => "unknown_session", Self::UnknownGroup => "unknown_group",
            Self::AlreadyRunning => "already_running", Self::Limit => "limit", Self::ViewLimit => "view_limit", Self::Spawn => "spawn", Self::NotRunning => "not_running", Self::StaleTask => "stale_task", Self::StaleLaunch => "stale_launch", Self::InputBacklog => "input_backlog",
        }
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str(self.as_str()) }
}

/// 🔡️ The error kinds by their short names.
pub mod code {
    use super::ErrorCode;
    pub const PROTOCOL: ErrorCode = ErrorCode::Protocol;
    pub const DECODE: ErrorCode = ErrorCode::Decode;
    pub const INVALID: ErrorCode = ErrorCode::Invalid;
    pub const HELLO_REQUIRED: ErrorCode = ErrorCode::HelloRequired;
    pub const UNKNOWN_SESSION: ErrorCode = ErrorCode::UnknownSession;
    pub const UNKNOWN_GROUP: ErrorCode = ErrorCode::UnknownGroup;
    pub const ALREADY_RUNNING: ErrorCode = ErrorCode::AlreadyRunning;
    pub const LIMIT: ErrorCode = ErrorCode::Limit;
    pub const VIEW_LIMIT: ErrorCode = ErrorCode::ViewLimit;
    pub const SPAWN: ErrorCode = ErrorCode::Spawn;
    pub const NOT_RUNNING: ErrorCode = ErrorCode::NotRunning;
    pub const STALE_TASK: ErrorCode = ErrorCode::StaleTask;
    pub const STALE_LAUNCH: ErrorCode = ErrorCode::StaleLaunch;
    pub const INPUT_BACKLOG: ErrorCode = ErrorCode::InputBacklog;
}

/// 🛑 Whether the members of a group stop when one of them stops.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GroupStop { Together, #[default] Independent }

/// 🧩 One process of a group, started in order under the session identifier its requester chose.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GroupMember {
    pub session_id: String,
    pub command: SessionCommand,
}

/// 📬️ An original view's increasing intent number in a daemon-issued launch epoch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LaunchReceipt {
    pub epoch: String,
    pub sequence: u64,
}

impl LaunchReceipt {
    fn validate(&self) -> std::io::Result<()> {
        validate_id(&self.epoch)?;
        if !(1..=9_007_199_254_740_991).contains(&self.sequence) { return Err(invalid("invalid launch sequence")); }
        Ok(())
    }
}

pub(super) fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(value: D) -> Result<Option<T>, D::Error> { T::deserialize(value).map(Some) }

/// 🏷️ The label verb of a pre-launch check: the daemon starts nothing else of the launch until that process exits with code 0.
pub const GATE_VERB: &str = dashboard_launch::prelaunch::GATE_VERB;

/// 🧬️ A launch as the daemon starts it: the services that must be ready first, then the processes of
/// the launch in order, all under one group identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnGroup {
    pub group_id: String,
    pub stop: GroupStop,
    pub members: Vec<GroupMember>,
    pub requires: Vec<GroupMember>,
}

/// 🆔 A session or group identifier no other start of this machine will choose.
pub fn fresh_id(prefix: &str) -> String {
    static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    format!("{prefix}-{:x}-{nanos:x}-{:x}", std::process::id(), SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

impl SpawnGroup {
    /// 🚀 Turns a resolved launch into the message that starts it: one session per process, services
    /// first, `stop: together` for a compound. `client_env` is extra environment of this launch that
    /// wins over the launch's own; the environment of the requesting client is the base of every
    /// process and travels in the connection's hello.
    pub fn from_launch(launch: &Launch, client_env: &[(String, String)]) -> Self {
        let group_id = fresh_id("group");
        let mut services: Vec<(&LaunchProcess, usize)> = Vec::new();
        fn collect<'a>(launch: &'a Launch, services: &mut Vec<(&'a LaunchProcess, usize)>) {
            for need in &launch.requires { collect(need, services); }
            for process in &launch.processes {
                if !services.iter().any(|(known, _)| *known == process) { services.push((process, services.len())); }
            }
        }
        for need in &launch.requires { collect(need, &mut services); }
        let grouped = launch.group.is_some().then(|| group_id.clone());
        let requires = services.iter().map(|(process, index)| GroupMember { session_id: format!("{group_id}.r{index}"), command: SessionCommand::from_process(process, client_env, None) }).collect();
        let members = launch.processes.iter().enumerate().map(|(index, process)| GroupMember { session_id: format!("{group_id}.{index}"), command: SessionCommand::from_process(process, client_env, grouped.clone()) }).collect();
        Self { group_id, stop: if launch.stop == Stop::Together { GroupStop::Together } else { GroupStop::Independent }, members, requires }
    }

    /// 🔒️ Resolves an integrated client's Repo actions to the exact executable that owns its dashboard.
    pub fn from_host_launch(launch: &Launch, client_env: &[(String, String)]) -> Self {
        let mut group = Self::from_launch(launch, client_env);
        if let Ok(executable) = std::env::current_exe() { group.bind_repo_gate(&executable); }
        group
    }

    fn bind_repo_gate(&mut self, executable: &Path) {
        if !executable.is_absolute() || dashboard_core::args::child_prefix(executable).is_empty() { return; }
        let Some(program) = executable.to_str() else { return };
        for member in self.members.iter_mut().chain(self.requires.iter_mut()) {
            if member.command.cmd == "repo" { member.command.cmd = program.to_owned(); }
        }
    }

    /// 🎬️ The control message that asks the daemon to start the group.
    pub fn message(self) -> ClientMsg {
        ClientMsg::SpawnGroup { group_id: self.group_id, stop: self.stop, members: self.members, requires: self.requires, receipt: None }
    }
}

#[test]
fn integrated_launch_pins_members_and_dependencies_to_the_client_gate() {
    let member = |cmd: &str| GroupMember {
        session_id: cmd.into(),
        command: SessionCommand { cmd: cmd.into(), args: vec!["test-file".into(), "--".into(), "--draft/prüf suite_test.go".into()], ..SessionCommand::default() },
    };
    let mut group = SpawnGroup { group_id: "case".into(), stop: GroupStop::Independent, members: vec![member("repo"), member("bun")], requires: vec![member("repo")] };
    let parent = std::env::temp_dir();
    group.bind_repo_gate(&parent.join("semio"));
    assert_eq!(group.members[0].command.cmd, "repo");
    let gate = parent.join(if cfg!(windows) { "repo.exe" } else { "repo" });
    group.bind_repo_gate(&gate);
    assert_eq!(group.members[0].command.cmd, gate.to_str().unwrap());
    assert_eq!(group.requires[0].command.cmd, gate.to_str().unwrap());
    assert_eq!(group.members[1].command.cmd, "bun");
    assert_eq!(group.members[0].command.args, ["test-file", "--", "--draft/prüf suite_test.go"]);
    assert!(group.members[0].command.uses_build_tool(&parent));
}

/// ▶️ The exact task invocation retained for restart and restored views.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SessionCommand {
    pub cmd: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: Vec<(String, String)>,
    pub cols: u16,
    pub rows: u16,
    #[serde(default)]
    pub command_id: String,
    #[serde(default)]
    pub label: TaskLabel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready: Option<Ready>,
}

/// 🚦 The lifecycle projected from the daemon's persisted local-only events.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus { #[default] Pending, Running, Stopping, Exited, Failed, Interrupted, TimedOut }

impl SessionStatus {
    /// 🔴 Whether the session still waits for or owns a process.
    pub fn live(self) -> bool { matches!(self, Self::Pending | Self::Running | Self::Stopping) }
}

/// 📋 A process projection shared by every dashboard attached to this workspace.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SessionInfo {
    pub session_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub incarnation: String,
    pub command: SessionCommand,
    pub status: SessionStatus,
    #[serde(deserialize_with = "nullable")]
    pub pid: Option<u32>,
    #[serde(deserialize_with = "nullable")]
    pub code: Option<i32>,
    #[serde(default)]
    pub started_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
}

fn nullable<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> { Option::<T>::deserialize(deserializer) }

fn invalid(message: &str) -> std::io::Error { std::io::Error::new(std::io::ErrorKind::InvalidInput, message.to_string()) }

fn validate_id(id: &str) -> std::io::Result<()> {
    if id.is_empty() || id.chars().count() > 128 { return Err(invalid("invalid session identifier")); }
    Ok(())
}

fn validate_incarnation(value: &str) -> std::io::Result<()> {
    if value.len() <= 80 {
        if let Some(parts) = value.strip_prefix("instance-") {
            let mut count = 0;
            if parts.split('-').all(|part| {
                count += 1;
                count <= 3 && !part.is_empty()
                    && part.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
            }) && count == 3 { return Ok(()); }
        }
    }
    Err(invalid("invalid session incarnation"))
}

fn validate_agent_workspace(workspace: &str) -> std::io::Result<()> {
    if workspace.len() != 16 || !workspace.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(invalid("invalid agent activity workspace"));
    }
    Ok(())
}

fn validate_environment(env: &[(String, String)]) -> bool {
    env.iter().all(|(name, value)| !name.is_empty() && !name.contains(['=', '\0']) && !value.contains('\0'))
}

impl SessionCommand {
    /// 🔨️ Locates the arguments of the neutral Repo launcher: the `repo` binary takes them from the first word, a Bun script launcher owned by the workspace after its script and the `repo` word.
    fn build_offset(&self, root: &Path) -> Option<usize> {
        let name = self.cmd.rsplit(['/', '\\']).next()?;
        if name == "repo" || name == "repo.exe" { return Some(0); }
        if name != "bun" && name != "bun.exe" { return None; }
        if !self.args.get(1).is_some_and(|value| value == "repo") { return None; }
        let normalize = |path: &Path| {
            let mut output = std::path::PathBuf::new();
            for component in path.components() {
                match component { std::path::Component::CurDir => {}, std::path::Component::ParentDir => { output.pop(); }, value => output.push(value.as_os_str()) }
            }
            output
        };
        let script = normalize(&root.join(&self.cwd).join(&self.args[0]));
        build_authority::build_launcher_paths(root).iter().any(|path| {
            #[cfg(windows)] { normalize(path).to_string_lossy().eq_ignore_ascii_case(&script.to_string_lossy()) }
            #[cfg(not(windows))] { normalize(path) == script }
        }).then_some(2)
    }

    /// 🔧️ Identifies the neutral Repo launcher whose selected backend belongs to task identity.
    pub fn uses_build_tool(&self, root: &Path) -> bool { self.build_offset(root).is_some() }

    /// 🎯️ Resolves only explicit outer Repo options and environment; the workspace owns the default.
    pub fn selected_build_tool<'a>(&'a self, root: &Path, inherited: Option<&'a str>) -> Option<&'a str> {
        let offset = self.build_offset(root)?;
        let mut tool = build_tool_environment(&self.env).or(inherited);
        let mut arguments = self.args[offset..].iter();
        while let Some(argument) = arguments.next() {
            if argument == "--" { break; }
            if argument == "--tool" { tool = Some(arguments.next().map(String::as_str).unwrap_or("")); }
            else if let Some(value) = argument.strip_prefix("--tool=") { tool = Some(value); }
        }
        tool
    }

    /// ♻️ Refuses unresolved build identity while ordinary non-build tasks need no backend.
    pub fn same_build_tool(&self, other: &Self, root: &Path) -> bool {
        match (self.selected_build_tool(root, None), other.selected_build_tool(root, None)) {
            (Some(left), Some(right)) => left == right,
            (None, None) => !self.uses_build_tool(root) && !other.uses_build_tool(root),
            _ => false,
        }
    }

    /// 🏃️ The invocation of one process of a resolved launch at the default terminal size.
    pub fn from_process(process: &LaunchProcess, extra_env: &[(String, String)], group: Option<String>) -> Self {
        let mut env = process.env.clone();
        for (key, value) in extra_env {
            match env.iter_mut().find(|(name, _)| name == key) { Some(pair) => pair.1 = value.clone(), None => env.push((key.clone(), value.clone())) }
        }
        Self { cmd: process.cmd.clone(), args: process.args.clone(), cwd: process.cwd.display().to_string(), env, cols: 80, rows: 24, command_id: process.command_id.clone(), label: process.label.clone(), group, ready: process.ready.clone() }
    }

    pub fn validate(&self) -> std::io::Result<()> {
        if self.cmd.is_empty() || self.cmd.contains('\0') || self.cols == 0 || self.rows == 0 || self.cols > 32767 || self.rows > 32767
            || self.cwd.contains('\0') || self.args.iter().any(|arg| arg.contains('\0')) || !validate_environment(&self.env) || self.command_id.len() > 512
            || self.ready.as_ref().is_some_and(|ready| ready.port == 0 || ready.path.contains(|character: char| character.is_whitespace() || character == '\0')) {
            return Err(invalid("invalid session command"));
        }
        if let Some(group) = &self.group { validate_id(group)?; }
        Ok(())
    }

    /// 🪞 Whether two invocations are the same process: program, arguments, directory and declared environment; the language a task speaks is not part of its identity.
    pub fn same_task(&self, other: &Self) -> bool {
        let env = |pairs: &[(String, String)]| pairs.iter().map(|(key, value)| (if cfg!(windows) { key.to_uppercase() } else { key.clone() }, value.clone())).filter(|(key, _)| key != TASK_LANGUAGE_ENVIRONMENT).collect::<std::collections::BTreeMap<_, _>>();
        self.cmd == other.cmd && self.args == other.args && self.cwd == other.cwd && env(&self.env) == env(&other.env)
    }
}

impl SessionInfo {
    /// 📌️ Creates a single-session action from this observed incarnation.
    pub fn task_action(&self, action: TaskAction) -> std::io::Result<ClientMsg> {
        validate_incarnation(&self.incarnation)?;
        Ok(ClientMsg::TaskAction { request_id: fresh_id("action"), session_id: self.session_id.clone(), incarnation: self.incarnation.clone(), action })
    }

    pub fn validate(&self) -> std::io::Result<()> {
        validate_id(&self.session_id)?;
        if !self.incarnation.is_empty() { validate_incarnation(&self.incarnation)?; }
        if self.pid == Some(0) { return Err(invalid("invalid session pid")); }
        if let Some(group) = &self.group { validate_id(group)?; }
        self.command.validate()
    }
}

impl ClientMsg {
    pub fn validate(&self) -> std::io::Result<()> {
        match self {
            Self::Hello { env, .. } => if env.len() > MAX_ENVIRONMENT_PAIRS || !validate_environment(env) { Err(invalid("invalid client environment")) } else { Ok(()) },
            Self::Spawn { session_id, command } => { validate_id(session_id)?; command.validate() }
            Self::SpawnGroup { group_id, members, requires, receipt, .. } => {
                validate_id(group_id)?;
                if let Some(receipt) = receipt { receipt.validate()?; }
                if members.is_empty() || members.len() + requires.len() > MAX_GROUP_MEMBERS { return Err(invalid("invalid group size")); }
                let mut seen = std::collections::BTreeSet::new();
                for member in members.iter().chain(requires) {
                    validate_id(&member.session_id)?;
                    member.command.validate()?;
                    if !seen.insert(&member.session_id) { return Err(invalid("duplicate group member")); }
                }
                Ok(())
            }
            Self::FleetWatch { request } => request.validate(),
            Self::ObserveAgentJob { workspace, job } => { validate_agent_workspace(workspace)?; job.validate() },
            Self::WatchAgentJobs { workspace } => validate_agent_workspace(workspace),
            Self::StopGroup { group_id } | Self::KillGroup { group_id } => validate_id(group_id),
            Self::StopRun { session_id, pid, started_ms } => {
                if *pid == 0 || !(1..=9_007_199_254_740_991).contains(started_ms) { return Err(invalid("invalid running task identity")); }
                validate_id(session_id)
            }
            Self::StopLaunch { session_id, receipt } => { validate_id(session_id)?; receipt.validate() }
            Self::TaskAction { request_id, session_id, incarnation, .. } => {
                validate_id(request_id)?;
                validate_id(session_id)?;
                validate_incarnation(incarnation)
            }
            Self::Input { session_id, .. } | Self::Subscribe { session_id } | Self::Unsubscribe { session_id } | Self::Forget { session_id } => validate_id(session_id),
            Self::Resize { session_id, cols, rows } => {
                validate_id(session_id)?;
                if *cols == 0 || *rows == 0 || *cols > 32767 || *rows > 32767 { return Err(invalid("invalid terminal size")); }
                Ok(())
            }
            Self::Attach { client_id, resume } => {
                validate_id(client_id)?;
                if let Some(ids) = resume {
                    if ids.len() > MAX_ATTACH_RESUME { return Err(invalid("too many sessions to resume")); }
                    let mut unique = std::collections::BTreeSet::new();
                    for id in ids {
                        validate_id(id)?;
                        if !unique.insert(id) { return Err(invalid("duplicate session to resume")); }
                    }
                }
                Ok(())
            }
            Self::Watch {} | Self::Detach {} | Self::List {} | Self::FleetUnwatch {} | Self::Shutdown {} | Self::Ping {} => Ok(()),
        }
    }
}

impl ServerMsg {
    pub fn validate(&self) -> std::io::Result<()> {
        match self {
            Self::Attached { daemon_pid: 0, .. } => Err(invalid("invalid daemon pid")),
            Self::LaunchEpoch { epoch } => validate_id(epoch),
            Self::SessionChanged { session } => session.validate(),
            Self::TaskActionResult { request_id, session_id, outcome } => {
                validate_id(request_id)?;
                validate_id(session_id)?;
                if let TaskActionOutcome::Accepted { session } = outcome {
                    if session.session_id != *session_id { return Err(invalid("action result session differs")); }
                    validate_incarnation(&session.incarnation)?;
                    session.validate()?;
                }
                Ok(())
            }
            Self::SessionRemoved { session_id } | Self::ReplayStart { session_id, .. } => validate_id(session_id),
            Self::ReplayComplete { session_id: Some(session_id) } => validate_id(session_id),
            Self::Sessions { sessions, .. } => sessions.iter().try_for_each(SessionInfo::validate),
            Self::AgentJobs { jobs, .. } if jobs.len() > agent_jobs::POLICY.maximum_jobs => Err(invalid("too many agent job observations")),
            Self::AgentJobs { workspace, jobs } => { validate_agent_workspace(workspace)?; jobs.iter().try_for_each(agent_jobs::Observed::validate) },
            _ => Ok(()),
        }
    }

    /// 🚧️ An error a client can act on: `code` names the kind, `session_id` the session it concerns.
    pub fn error(code: ErrorCode, message: impl Into<String>, session_id: Option<&str>) -> Self {
        Self::Error { message: message.into(), code: Some(code), session_id: session_id.map(str::to_string) }
    }
}

/// 📁 Cache directory for the dashboard daemon endpoint, pid, journal and session logs.
pub fn semio_root_dir(root: &Path) -> PathBuf {
    root.join(".🧬semio")
}

pub fn repo_meta_dir(root: &Path) -> PathBuf {
    semio_root_dir(root).join("🦑️repo")
}

pub fn dashboard_cache_dir(root: &Path) -> PathBuf {
    repo_meta_dir(root).join("⚡️cache").join("🎛️dashboard")
}

/// ☑️ The name of the daemon instance the environment selects, if any. `SEMIO_DASHBOARD_INSTANCE=<name>` gives a
/// workspace a second, isolated daemon with its own endpoint, lock, journal and logs, so a smoke test can run on the
/// real workspace without touching the developer's daemon. Characters other than letters, digits, `.`, `_` and `-`
/// become `_`; the name is cut to 32 characters; an empty value selects the default instance.
pub fn instance() -> Option<String> {
    instance_named(std::env::var("SEMIO_DASHBOARD_INSTANCE").ok().as_deref())
}

/// 🪧 The instance a raw name selects.
pub fn instance_named(raw: Option<&str>) -> Option<String> {
    let name: String = raw?.trim().chars().take(32).map(|character| if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') { character } else { '_' }).collect();
    (!name.is_empty() && name != "." && name != "..").then_some(name)
}

/// 🗂️ The directory of one daemon instance's endpoint record, pid, lock, journal and logs: the dashboard cache
/// itself for the default instance, a folder of its own for a named one.
pub fn daemon_dir_of(root: &Path, instance: Option<&str>) -> PathBuf {
    match instance {
        Some(name) => dashboard_cache_dir(root).join("instances").join(name),
        None => dashboard_cache_dir(root),
    }
}

/// 🪬 The directory of the daemon instance this process selects.
pub fn daemon_dir(root: &Path) -> PathBuf { daemon_dir_of(root, instance().as_deref()) }

pub fn pid_path(root: &Path) -> PathBuf {
    daemon_dir(root).join("daemon.pid")
}

pub fn event_log_path(root: &Path) -> PathBuf {
    daemon_dir(root).join("events.jsonl")
}

pub fn lock_path(root: &Path) -> PathBuf { daemon_dir(root).join("daemon.lock") }

/// 📍 The file in which a running daemon records where it listens.
pub fn endpoint_path(root: &Path) -> PathBuf { daemon_dir(root).join("daemon.endpoint") }

/// 🗃️ The directory of the per-session output logs.
pub fn log_dir(root: &Path) -> PathBuf { daemon_dir(root).join("logs") }

/// #️⃣ The hash every persistent name of the dashboard derives from: XXH3 with the default secret, which is the
/// same value on every platform, toolchain and run, unlike the standard library's randomised hasher.
///
/// @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧱️invocation-catalog/🦀️.rs
pub fn stable_hash(bytes: &[u8]) -> u64 {
    dashboard_core::xxh3_64(bytes)
}

/// 🔑 The stable name of a workspace in endpoint names: sixteen hexadecimal digits of its canonical path, and of the
/// instance name when the environment selects one.
pub fn workspace_key(root: &Path) -> String {
    workspace_key_of(root, instance().as_deref())
}

/// 🪪 The stable name of one daemon instance of a workspace.
pub fn workspace_key_of(root: &Path, instance: Option<&str>) -> String {
    let path = canonical_path(root).to_string_lossy().into_owned();
    let named = instance.map_or(path.clone(), |name| format!("{path}\0{name}"));
    format!("{:016x}", stable_hash(named.as_bytes()))
}

/// 🗄️ The directory of daemon sockets the environment names: `SEMIO_DASHBOARD_RUNTIME_DIR`, else the per-user directory below.
#[cfg(unix)]
pub fn runtime_dir() -> PathBuf {
    std::env::var_os("SEMIO_DASHBOARD_RUNTIME_DIR").filter(|value| !value.is_empty()).map_or_else(user_socket_dir, PathBuf::from)
}

/// 🧷 The short per-user directory every socket can live in. It never depends on `TMPDIR`, which differs between
/// the shells and editors that start views, and it is shallow on purpose: `sun_path` holds 104 bytes on macOS and 108 on Linux.
#[cfg(unix)]
pub fn user_socket_dir() -> PathBuf {
    PathBuf::from("/tmp").join(format!("semio-dashboard-{}", semio_ui_tui_terminal::pty::user_id()))
}

/// 🔌 Where a daemon named `key` listens: `<runtime>/<key>.sock` while `fits` accepts that path, else
/// `<fallback>/<xxh3 of the preferred path>.sock`, so a deep runtime directory never keeps a daemon from starting
/// and two runtime directories never share a socket.
///
/// @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/🌀️daemon/🔌️socket/🔣️.json
#[cfg(unix)]
pub fn socket_beneath(runtime: &Path, fallback: &Path, key: &str, fits: impl Fn(&Path) -> bool) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    let preferred = runtime.join(format!("{key}.sock"));
    if fits(&preferred) { return preferred; }
    fallback.join(format!("{:016x}.sock", stable_hash(preferred.as_os_str().as_bytes())))
}

/// 🛤️ Where the daemon of a workspace listens unless its endpoint record says otherwise; the platform's own `sun_path` rule decides what fits.
#[cfg(unix)]
pub fn socket_path(root: &Path) -> PathBuf {
    socket_beneath(&runtime_dir(), &user_socket_dir(), &workspace_key(root), |path| std::os::unix::net::SocketAddr::from_pathname(path).is_ok())
}

#[cfg(windows)]
pub fn pipe_name(root: &Path) -> String {
    format!(r"\\.\pipe\semio-dashboard-{}", workspace_key(root))
}

/// 🧭 The verified endpoint for display, or the deterministic name before a daemon publishes.
pub fn endpoint(root: &Path) -> String {
    if let Ok(recorded) = super::transport::endpoint::read(root) { return recorded.address; }
    #[cfg(unix)]
    { socket_path(root).display().to_string() }
    #[cfg(windows)]
    { pipe_name(root) }
    #[cfg(not(any(unix, windows)))]
    { daemon_dir(root).join("daemon.sock").display().to_string() }
}

/// 🏭️ The identity of this executable's build. An installed dashboard lives in a directory named
/// after the hash of its bytes; any other build is identified by its size and modification instant.
pub fn build_id() -> &'static str {
    static BUILD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BUILD.get_or_init(|| {
        let Ok(executable) = std::env::current_exe() else { return "unknown".into() };
        let pinned = executable.parent().and_then(Path::file_name).and_then(std::ffi::OsStr::to_str).filter(|name| name.len() == 64 && name.bytes().all(|byte| byte.is_ascii_hexdigit()));
        if let Some(hash) = pinned { return hash[..16].to_string(); }
        let Ok(metadata) = std::fs::metadata(&executable) else { return "unknown".into() };
        let modified = metadata.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_nanos());
        format!("dev-{:016x}", stable_hash(format!("{}:{modified}", metadata.len()).as_bytes()))
    })
}

/// ⏱️ Unix milliseconds of now.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn frame_body_length(payload_len: usize) -> std::io::Result<u32> {
    payload_len.checked_add(1).filter(|len| *len <= MAX_FRAME_BYTES)
        .map(|len| len as u32).ok_or_else(|| std::io::Error::other("frame exceeds limit"))
}

/// 🧱 One complete frame as bytes: `u32 le len | u8 kind | payload`.
pub fn frame(kind: u8, payload: &[u8]) -> std::io::Result<Vec<u8>> {
    let len = frame_body_length(payload.len())?;
    let mut bytes = Vec::with_capacity(5 + payload.len());
    bytes.extend_from_slice(&len.to_le_bytes());
    bytes.push(kind);
    bytes.extend_from_slice(payload);
    Ok(bytes)
}

/// 🧾️ One control frame as bytes.
pub fn control_frame(msg: &impl Serialize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::with_capacity(128);
    bytes.extend_from_slice(&[0, 0, 0, 0, KIND_CONTROL]);
    serde_json::to_writer(&mut bytes, msg).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let len = frame_body_length(bytes.len() - 5)?;
    bytes[..4].copy_from_slice(&len.to_le_bytes());
    Ok(bytes)
}

/// 🧵️ One output or input frame as bytes.
pub fn chunk_frame(kind: u8, session_id: &str, data: &[u8]) -> std::io::Result<Vec<u8>> {
    frame(kind, &encode_output(session_id, data))
}

/// 📤️ Writes one length-prefixed frame: `u32 le len | u8 kind | payload`.
pub fn write_frame(out: &mut impl Write, kind: u8, payload: &[u8]) -> std::io::Result<()> {
    out.write_all(&frame(kind, payload)?)?;
    out.flush()
}

/// 📥️ Reads one length-prefixed frame.
pub fn read_frame(input: &mut impl Read) -> std::io::Result<(u8, Vec<u8>)> {
    let mut len_buf = [0u8; 4];
    input.read_exact(&mut len_buf)?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len == 0 || len > MAX_FRAME_BYTES {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad frame length"));
    }
    let mut body = vec![0u8; len];
    input.read_exact(&mut body)?;
    let kind = body[0];
    Ok((kind, body[1..].to_vec()))
}

/// 🔓️ Decodes one complete frame from a persistent nonblocking receive buffer.
pub fn try_decode_frame(buffer: &mut Vec<u8>) -> std::io::Result<Option<(u8, Vec<u8>)>> {
    if buffer.len() < 4 {
        return Ok(None);
    }
    let len = u32::from_le_bytes(buffer[..4].try_into().expect("frame prefix is four bytes")) as usize;
    if len == 0 || len > MAX_FRAME_BYTES {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad frame length"));
    }
    let frame_len = 4usize.saturating_add(len);
    if buffer.len() < frame_len {
        return Ok(None);
    }
    let kind = buffer[4];
    let payload = buffer[5..frame_len].to_vec();
    buffer.drain(..frame_len);
    Ok(Some((kind, payload)))
}

/// 🪣 A receive buffer that hands out complete frames in arrival order without moving the bytes behind them.
#[derive(Default)]
pub struct FrameBuffer {
    bytes: Vec<u8>,
    start: usize,
}

impl FrameBuffer {
    const COMPACT_BYTES: usize = 256 * 1024;

    pub fn extend(&mut self, bytes: &[u8]) {
        self.release_drained_capacity();
        if self.start > 0 && self.start == self.bytes.len() { self.bytes.clear(); self.start = 0; }
        if self.start > Self::COMPACT_BYTES { self.bytes.drain(..self.start); self.start = 0; }
        self.bytes.extend_from_slice(bytes);
    }

    fn release_drained_capacity(&mut self) {
        if self.start > 0 && self.bytes.capacity() > Self::COMPACT_BYTES && self.pending() <= Self::COMPACT_BYTES {
            self.bytes = self.bytes[self.start..].to_vec();
            self.start = 0;
        }
    }

    /// 📏 How many received bytes still wait for the rest of their frame or for their turn.
    pub fn pending(&self) -> usize { self.bytes.len() - self.start }

    /// 📥️ The remaining budget, admitting a larger unread window only for the checked head frame.
    pub fn read_capacity(&self, ordinary: usize) -> usize {
        let limit = ordinary.max(self.frame_length().ok().flatten().unwrap_or_default());
        limit.saturating_sub(self.pending())
    }

    fn frame_length(&self) -> std::io::Result<Option<usize>> {
        let rest = &self.bytes[self.start..];
        if rest.len() < 4 { return Ok(None); }
        let len = u32::from_le_bytes(rest[..4].try_into().expect("frame prefix is four bytes")) as usize;
        if len == 0 || len > MAX_FRAME_BYTES { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad frame length")); }
        Ok(Some(4 + len))
    }

    pub fn next_frame(&mut self) -> std::io::Result<Option<(u8, &[u8])>> {
        let Some(length) = self.frame_length()?.filter(|length| *length <= self.pending()) else {
            self.release_drained_capacity();
            return Ok(None);
        };
        let at = self.start;
        self.start += length;
        Ok(Some((self.bytes[at + 4], &self.bytes[at + 5..self.start])))
    }
}

pub fn write_control(out: &mut impl Write, msg: &impl Serialize) -> std::io::Result<()> {
    out.write_all(&control_frame(msg)?)?;
    out.flush()
}

pub fn decode_control<T: for<'de> Deserialize<'de>>(payload: &[u8]) -> std::io::Result<T> {
    serde_json::from_slice(payload).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// 🎁️ Session output or input frame payload: `u16 le id_len | id_bytes | data`.
pub fn encode_output(session_id: &str, data: &[u8]) -> Vec<u8> {
    let id = session_id.as_bytes();
    let mut out = Vec::with_capacity(2 + id.len() + data.len());
    out.extend_from_slice(&(id.len() as u16).to_le_bytes());
    out.extend_from_slice(id);
    out.extend_from_slice(data);
    out
}

pub fn decode_chunk(payload: &[u8]) -> std::io::Result<(&str, &[u8])> {
    if payload.len() < 2 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "short output frame"));
    }
    let id_len = u16::from_le_bytes([payload[0], payload[1]]) as usize;
    if payload.len() < 2 + id_len {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "output id truncated"));
    }
    let id = std::str::from_utf8(&payload[2..2 + id_len]).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    validate_id(id).map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid session identifier"))?;
    Ok((id, &payload[2 + id_len..]))
}

pub fn decode_output(payload: &[u8]) -> std::io::Result<(String, Vec<u8>)> {
    decode_chunk(payload).map(|(id, data)| (id.to_string(), data.to_vec()))
}

#[cfg(test)]
#[test]
fn missing_workspace_build_policy_is_contextual_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️policy-errors.json")).unwrap();
    let root = std::env::temp_dir().canonicalize().unwrap();
    assert!(!build_authority::build_policy_path(&root).exists());
    let mut command = SessionCommand { cmd: "repo".into(), args: vec!["fleet".into(), "status".into()], ..SessionCommand::default() };
    let error = bind_build_tools(&root, None, std::iter::once(&mut command)).unwrap_err();
    let case = &fixture["cases"][0];
    assert_eq!(format!("{:?}", error.kind()), case["errorKind"].as_str().unwrap());
    let message = error.to_string();
    assert!(message.contains(case["english"].as_str().unwrap()), "{message}");
    assert!(message.contains(case["german"].as_str().unwrap()), "{message}");
    assert!(message.contains(&build_authority::build_policy_path(&root).display().to_string()), "{message}");
    command.args.insert(0, "--tool=nx".into());
    bind_build_tools(&root, None, std::iter::once(&mut command)).unwrap();
    assert!(command.env.iter().any(|(name, value)| name == BUILD_TOOL_ENVIRONMENT && value == "nx"));
}
