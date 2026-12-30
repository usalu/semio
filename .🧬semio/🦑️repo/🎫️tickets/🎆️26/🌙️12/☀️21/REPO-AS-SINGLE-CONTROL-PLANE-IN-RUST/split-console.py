"""✂️ One-time split of the dashboard web console into the console crate family under the source boundary."""
import pathlib, re, shutil

ROOT = pathlib.Path.cwd()
DASH = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
C = DASH / "🎛️console"

def read(p): return (C / p).read_text()
def write(p, text):
    target = C / p
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)
def move(a, b):
    target = C / b
    target.parent.mkdir(parents=True, exist_ok=True)
    (C / a).rename(target)

def public(text):
    return text.replace("pub(in super::super) ", "pub ").replace("pub(super) ", "pub ")

def deepen(text, levels):
    """Rewrites relative includes of files that moved `levels` directories below the console folder."""
    up = "../" * levels
    text = re.sub(r'(include_str!\(")((?:\.\./)+)(?=(?:🧫️fixtures|📚️library|🤝️shared-worktree|🔨️modules|\.\./)|)', lambda m: m.group(1) + up + m.group(2), text)
    return text

def put(source, target, levels, edits=()):
    text = public(read(source))
    text = deepen(text, levels)
    for old, new in edits:
        assert old in text, (source, old)
        text = text.replace(old, new)
    (C / source).unlink()
    write(target, text)

# host
H = "🖥️host"
text = read("host.rs")
text = text.replace('#[path = "host/ai.rs"]', '#[path = "🤖️ai/🦀️.rs"]')
for name, folder in [("linux", "🐧️linux"), ("macos", "🍎️macos"), ("windows", "🪟️windows")]:
    text = text.replace(f'#[path = "host/{name}.rs"]', f'#[path = "{folder}/🦀️.rs"]')
text = public(text)
text = deepen(text, 1)
machines = read("machines.rs")
start = machines.index("fn record(path: &Path)")
end = machines.index("pub(super) fn observe(root: &Path)")
identity = machines[start:end]
machines = machines[:start] + machines[end:]
write("machines.rs", machines)
text = "//! 🖥️ Host telemetry of the console: processor, memory, power, programs and signed-in accounts of this machine, its fleet identity and clock.\n" + text
text = text.replace("const COMMAND_TIMEOUT", """const IDENTITY_LIMIT: u64 = 1 << 20;

/// ⏱️ Milliseconds since the Unix epoch.
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

/// 🆔️ Whether a fleet origin identifier is well formed.
pub fn valid_origin(id: &str) -> bool {
    id.len() <= 64 && id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric) && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

/// 🪪️ The fleet origin identifier this machine publishes under.
pub fn local_id(root: &Path) -> Option<String> {
    let path = machine_state::path(root, [".cache", "f", "machine.json"], &|key| std::env::var(key).ok());
    let machine: Value = serde_json::from_slice(&dashboard_fleet::readiness::read_record(&path, IDENTITY_LIMIT)?).ok()?;
    machine["originId"].as_str().filter(|id| valid_origin(id)).map(str::to_owned)
}

const COMMAND_TIMEOUT""", 1)
text = text.replace("pub mod ai;", "pub mod ai;\npub use ai::utc_ms;")
(C / "host.rs").unlink()
write(f"{H}/🦀️.rs", text)
put("host/ai.rs", f"{H}/🤖️ai/🦀️.rs", 2, [("super::super::now()", "super::now()")])
put("host/linux.rs", f"{H}/🐧️linux/🦀️.rs", 2)
put("host/macos.rs", f"{H}/🍎️macos/🦀️.rs", 2)
put("host/windows.rs", f"{H}/🪟️windows/🦀️.rs", 2)

# projects
P = "🗂️projects"
for source, folder, cases in [("builds.rs", "🏗️builds", []), ("durations.rs", "⏱️durations", []), ("dependencies.rs", "🔗️dependencies", ["dependencies-cases.json"]), ("dag.rs", "🕸️dag", ["dag-cases.json", "dag.feature"]), ("freshness.rs", "🌿️freshness", ["freshness-cases.json"]), ("projects.rs", "📁️catalog", ["projects-cases.json"])]:
    text = read(source)
    text = text.replace("super::machines::local_id", "super::local_id").replace("super::host::ai::utc_ms", "super::utc_ms")
    write(source, text)
    put(source, f"{P}/{folder}/🦀️.rs", 2)
    for name in cases:
        move(name, f"{P}/{folder}/{name}")

# fleet
F = "📡️fleet"
text = read("activity.rs")
at = text.index("impl Kernel {")
sampling = text[at:]
text = text[:at]
text = text.replace("mod processes;", '#[path = "⚙️processes/🦀️.rs"]\nmod processes;').replace("mod turns;", '#[path = "💬️turns/🦀️.rs"]\nmod turns;')
for name in ["replace_activity"]:
    text = re.sub(rf"(?m)^fn {name}\b", f"pub fn {name}", text)
write("activity.rs", text.rstrip() + "\n")
put("activity.rs", f"{F}/🫀️activity/🦀️.rs", 2)
move("activity.feature", f"{F}/🫀️activity/activity.feature")
put("activity/processes.rs", f"{F}/🫀️activity/⚙️processes/🦀️.rs", 3, [("super::super::super::host::command", "console_host::command")])
put("activity/turns.rs", f"{F}/🫀️activity/💬️turns/🦀️.rs", 3)
text = read("machines.rs").replace('#[path = "inventory.rs"]', '#[path = "🧾️inventory/🦀️.rs"]')
write("machines.rs", text)
put("machines.rs", f"{F}/🖧️machines/🦀️.rs", 2)
put("inventory.rs", f"{F}/🖧️machines/🧾️inventory/🦀️.rs", 3)
put("shelly.rs", f"{F}/🔌️shelly/🦀️.rs", 2)
put("artifacts.rs", f"{F}/📦️artifacts/🦀️.rs", 2)
put("critical.rs", f"{F}/🎯️critical/🦀️.rs", 2)
move("critical-cases.json", f"{F}/🎯️critical/critical-cases.json")

# peer and web
K = "🧠️kernel"
W = "🌐️web"
http = read("http.rs")
def cut(text, start, end):
    a = text.index(start)
    b = text.index(end, a)
    return text[:a] + text[b:], text[a:b]
http, body = cut(http, "struct ResourceBody<R>", "fn encode_server_roster")
http, client = cut(http, "fn remote_response(", "#[derive(Clone, Copy)]\nstruct Owner")
http, eof_test = cut(http, "#[cfg(test)]\n#[test]\nfn resource_response_requires_real_eof_at_cap", "#[cfg(test)]\n#[test]\nfn private_fields_require_live_owner")
http, limits = cut(http, "const PEER_RESPONSE_LIMIT", "\n\n\n")
peer = """//! 🤝️ Authenticated transport to peer consoles: bounded reads of their state and forwarding of actions.
use super::control::{ActionFailure, ActionResult};
use super::{err, Duration, Value};
use std::io::{self, Read};

""" + limits.strip() + "\n\n" + body + client + eof_test
peer = peer.replace("const PEER_RESPONSE_LIMIT", "const PEER_RESPONSE_LIMIT").replace("const SERVER_ROSTER_RESPONSE_LIMIT", "pub const SERVER_ROSTER_RESPONSE_LIMIT")
for name in ["decode_resource_response", "peer_action_reply"]:
    peer = peer.replace(f"\nfn {name}", f"\npub fn {name}")
peer = public(peer).replace('include_str!("../', 'include_str!("../../../')
write(f"{K}/🤝️peer/🦀️.rs", peer.rstrip() + "\n")

# web
http = http.replace("//! 🌐 Loopback API and authenticated peer transport.\nuse super::*;\nuse super::control::{ActionFailure, ActionResult};\n", """//! 🌐️ The web console: the loopback or TLS API over the console kernel and the page embedded in the binary.
use console_kernel::{err, setting, ActionFailure, ActionResult, Kernel, StateRead, CONTRACT, MAX_SERVER_ROSTER_ROWS, SERVER_ROSTER_RESPONSE_LIMIT};
use serde_json::{json, Value};
use std::{sync::Arc, time::Duration};
""")
http = http.replace("use std::io::{self, Read};\n", "use std::io;\n")
http = http.replace('#[path = "assets.rs"]\nmod assets;', '#[path = "🎨️assets/🦀️.rs"]\nmod assets;\n#[path = "🔐️tls/🦀️.rs"]\nmod tls;')
http = http.replace("topology::strip_accounts", "console_kernel::strip_accounts").replace("control::MAX_SERVER_ROSTER_ROWS", "MAX_SERVER_ROSTER_ROWS")
http = http.replace('serde_json::from_str(include_str!("contract.json")).unwrap()', "serde_json::from_str(CONTRACT).unwrap()")
http = http.replace("activity::WORKER_ACTIVITY_LIMIT", "console_kernel::WORKER_ACTIVITY_LIMIT")
http = http.replace("fn server_roster_enforces_body_extent_in_both_directions() {", "fn server_roster_enforces_body_extent_in_both_directions() {\n    use console_kernel::decode_resource_response;\n    use std::io::Read;")
http = http.replace("fn authenticated_action_forwarding_preserves_worker_outcome() {", "fn authenticated_action_forwarding_preserves_worker_outcome() {\n    use console_kernel::peer_action_reply;")
http = http.replace("k.jobs.lock().map_err(err)?.clear();", "k.release_jobs()?;")
http = public(http).replace('include_str!("../', 'include_str!("../../')
http = re.sub(r"\n{3,}", "\n\n", http)
write(f"{W}/🦀️.rs", http)
(C / "http.rs").unlink()
put("assets.rs", f"{W}/🎨️assets/🦀️.rs", 2)
text = public(read("tls.rs")).replace("use super::*;\n", "use console_kernel::err;\n")
(C / "tls.rs").unlink()
write(f"{W}/🔐️tls/🦀️.rs", text)
for name in ["index.html", "dag.js", "dag.css", "codebase.js", "workmodel.js", "overview.js", "codebase.css", "overview.css", "tables.js", "filters.js", "charts.js", "force.js", "charts.css", "force.css", "panels.css", "codebase.feature", "codebase-tree.feature", "overview.feature", "table-groups.feature", "table-layout.feature"]:
    move(name, f"{W}/{name}")

# kernel
mod = read("mod.rs")
mod, start_fn = cut(mod, "fn start(root: &Path, args: &[String])", "impl Kernel {\n    fn endpoint")
run_at = mod.index("pub(super) fn run(root: &Path")
mod = mod[:run_at].rstrip() + "\n"
head_at = mod.index("mod activity;")
head_end = mod.index("fn now() -> u64")
now_end = mod.index("fn err(e: impl")
mounts = "".join(f'#[path = "{folder}/🦀️.rs"]\n{prefix}mod {name};\n' for name, folder, prefix in [("codebase", "📚️codebase", ""), ("control", "🎮️control", ""), ("development", "🛠️development", ""), ("journal", "📓️journal", ""), ("peer", "🤝️peer", ""), ("sampling", "🫀️sampling", ""), ("topology", "🕸️topology", "")])
imports = """use console_fleet::{activity, artifacts, critical, machines, shelly};
use console_host::{self as host, now};
use console_projects::{builds, catalog as projects, dag, freshness};
use peer as http;
""" + mounts + """pub use console_fleet::activity::WORKER_ACTIVITY_LIMIT;
pub use control::{ActionFailure, ActionResult, MAX_SERVER_ROSTER_ROWS};
pub use peer::{decode_resource_response, peer_action_reply, SERVER_ROSTER_RESPONSE_LIMIT, WORKER_ROSTER_ROUTE};
pub use topology::strip_accounts;

/// 📜️ The state and action contract every console front end speaks.
pub const CONTRACT: &str = include_str!("contract.json");

"""
mod = mod[:head_at] + imports + mod[now_end:]
mod = mod.replace("//! 🎛️ A local event journal and worker command kernel shared by every dashboard front end.", "//! 🧠️ The console kernel: a local event journal and worker command execution shared by every console front end.")
mod = mod.replace("fn err(e: impl std::fmt::Display) -> String {", "/// ⚠️ Renders any displayable failure as the console error text.\npub fn err(e: impl std::fmt::Display) -> String {")
mod = mod.replace("fn setting(key: &str) -> Option<String> {", "/// ⚙️ One non-empty `SEMIO_DASHBOARD_` environment setting.\npub fn setting(key: &str) -> Option<String> {")
mod = mod.replace("#[derive(Default)]\nstruct StateRead(AtomicBool);", "/// 🛑️ The cancellation signal of one state read.\n#[derive(Default)]\npub struct StateRead(AtomicBool);")
mod = mod.replace("    fn cancel(&self) {", "    pub fn cancel(&self) {").replace("    fn check(&self) -> Result", "    pub fn check(&self) -> Result")
mod = mod.replace("struct Kernel {\n    dir: PathBuf,\n    root: PathBuf,\n    id: String,\n    token: String,\n    users: Map<String, Value>,", "/// 🧠️ One console kernel: the machine identity, its access rules, its peers, jobs and journal.\npub struct Kernel {\n    pub dir: PathBuf,\n    pub root: PathBuf,\n    pub id: String,\n    pub token: String,\n    pub users: Map<String, Value>,")
mod = mod.replace("    fleet_enabled: bool,", "    pub fleet_enabled: bool,")
for name in ["open", "discover_projects", "state", "act", "query"]:
    mod = re.sub(rf"(?m)^    fn {name}\(", f"    pub fn {name}(", mod)
mod = mod.replace("    fn local_daemon_action(", "    pub fn local_daemon_action(")
mod = mod.replace("    fn discover_projects", "    pub fn discover_projects")
mod += """
impl Kernel {
    /// 🧹️ Stops and releases every job this kernel still owns.
    pub fn release_jobs(&self) -> Result<(), String> {
        self.jobs.lock().map_err(err)?.clear();
        Ok(())
    }
}
"""
mod = mod.replace('include_str!("../', 'include_str!("../../')
(C / "mod.rs").unlink()
write(f"{K}/🦀️.rs", mod)
text = public(sampling)
text = text.replace("local(&self.root)", "activity::local(&self.root)").replace("replace_activity(node", "activity::replace_activity(node").replace("reconcile(node", "activity::reconcile(node")
write(f"{K}/🫀️sampling/🦀️.rs", "//! 🫀️ Samples the live activity of this machine into the kernel and attaches it to nodes.\nuse super::*;\n\n" + text)
for source, folder, level in [("journal.rs", "📓️journal", 2), ("topology.rs", "🕸️topology", 2), ("control.rs", "🎮️control", 2), ("development.rs", "🛠️development", 2), ("codebase.rs", "📚️codebase", 2)]:
    text = read(source)
    text = text.replace('include_str!("cases.json")', 'include_str!("../cases.json")').replace("console::control::registered_local_dev_uses_the_workspace_daemon", "control::registered_local_dev_uses_the_workspace_daemon")
    write(source, text)
    put(source, f"{K}/{folder}/🦀️.rs", level)
for name in ["cases.json", "contract.json"]:
    move(name, f"{K}/{name}")

# view and terminal
V = "🪟️view"
TE = "⌨️terminal"
terminal = read("terminal.rs")
def block(start, end):
    a = terminal.index(start)
    return terminal[a:terminal.index(end, a)]
helpers = block("fn text<'a>", "enum Event {")
event = block("enum Event {", "fn input(tx: Sender<Event>")
reader = block("fn input(tx: Sender<Event>", "struct View {")
view_struct = block("struct View {", "fn work_summary(")
summaries = block("fn work_summary(", "impl View {")
impl_at = terminal.index("impl View {")
poll_at = terminal.index("    fn poll(&mut self", impl_at)
update_at = terminal.index("    fn update(&mut self", impl_at)
action_at = terminal.index("    fn action(&mut self", impl_at)
status_at = terminal.index("    fn status(&self)", impl_at)
terminal_at = terminal.index("struct Terminal {", impl_at)
new_refresh_cancel = terminal[impl_at:poll_at]
poll = terminal[poll_at:update_at]
update = terminal[update_at:action_at]
action_command = terminal[action_at:status_at]
render = terminal[status_at:terminal_at]
tests_at = terminal.index("#[cfg(test)]\nmod tests {", terminal_at)
screen = terminal[terminal_at:terminal.index("#[cfg(unix)]\nmod native", terminal_at)]
interactive_at = screen.index("pub(super) fn interactive")
shell, interactive = screen[:interactive_at], screen[interactive_at:]
native = terminal[terminal.index("#[cfg(unix)]\nmod native", terminal_at):tests_at]
tests = terminal[tests_at:]

pub_helpers = re.sub(r"(?m)^fn ", "pub fn ", helpers)
fields = re.sub(r"(?m)^    ([a-z_]+): ", r"    pub \1: ", view_struct).replace("struct View {", "/// 🪟️ The state of one console view: the selection, the latest snapshot and the pending action.\npub struct View {")
methods = new_refresh_cancel + update + render
methods = re.sub(r"(?m)^    fn (new|refresh|cancel|update|status|content|matches)\(", r"    pub fn \1(", methods)
view = """//! 🪟️ The console view: its state and the plain text, sheet and graph projections a terminal draws from it.
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use console_host::now;
use console_projects::dag;

#[path = "📈️graphs/🦀️.rs"]
pub mod graphs;
#[path = "📋️model/🦀️.rs"]
pub mod model;

const LIVE_INTERVAL: Duration = Duration::from_secs(5);
const PAGE_SIZE: usize = 12;

""" + pub_helpers + fields + summaries.replace("super::now()", "now()") + methods.replace("super::now", "now")
view = view.replace("fn repository(panel", "pub fn repository(panel")
view = view.rstrip() + "\n\n" + tests.replace("super::super::now()", "now()")
write(f"{V}/🦀️.rs", view)

text = public(read("terminal/model.rs"))
text = text.replace("super::super::now", "super::now").replace('include_str!("../workmodel-cases.json")', 'include_str!("../workmodel-cases.json")')
write(f"{V}/📋️model/🦀️.rs", text)
(C / "terminal/model.rs").unlink()
text = public(read("terminal/graphs.rs"))
text = text.replace("super::super::dag::components", "super::dag::components").replace("super::super::now", "super::now").replace("crate::console::json", "serde_json::json").replace("crate::console::now", "super::now")
write(f"{V}/📈️graphs/🦀️.rs", text)
(C / "terminal/graphs.rs").unlink()
move("workmodel-cases.json", f"{V}/workmodel-cases.json")

drive = """/// 🕹️ Drives a view against the console kernel: background reads, actions and typed commands.
trait Drive {
    fn poll(&mut self, kernel: &Arc<Kernel>, tx: &Sender<Event>) -> bool;
    fn action(&mut self, worker: &Arc<Kernel>, tx: &Sender<Event>, action: Value);
    fn command(&mut self, line: &str, kernel: &Arc<Kernel>, tx: &Sender<Event>) -> bool;
}

impl Drive for View {
""" + poll + action_command.rstrip() + "\n}\n\n"
lib = """//! ⌨️ Dashboard terminal, with a plain screen-reader mode and a responsive live display.
use console_kernel::{err, Kernel};
use console_view::{chart, graphs, metric, model, now, repository, row_text, safe, text, View};
use serde_json::{json, Value};
use std::io::{self, IsTerminal, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::env;

#[path = "⌨️input/🦀️.rs"]
mod input;
#[path = "🧭️workspace/🦀️.rs"]
mod workspace;

const INPUT_LIMIT: usize = 128 * 1024;

""" + event + reader + drive + shell + interactive.replace("pub(super) fn interactive", "/// ⌨️ Runs the interactive console on the attached terminal until the user quits.\npub fn interactive") + native
write(f"{TE}/🦀️.rs", lib.rstrip() + "\n")
(C / "terminal.rs").unlink()
move("terminal/input.rs", f"{TE}/⌨️input/🦀️.rs")
text = read("terminal/workspace.rs").replace("mod menus;", '#[path = "🍔️menus/🦀️.rs"]\nmod menus;').replace("mod pointer;", '#[path = "🖱️pointer/🦀️.rs"]\nmod pointer;')
write(f"{TE}/🧭️workspace/🦀️.rs", text)
(C / "terminal/workspace.rs").unlink()
move("terminal/workspace/menus.rs", f"{TE}/🧭️workspace/🍔️menus/🦀️.rs")
move("terminal/workspace/pointer.rs", f"{TE}/🧭️workspace/🖱️pointer/🦀️.rs")
move("terminal/workspace.feature", f"{TE}/🧭️workspace/workspace.feature")
for folder in ["terminal/workspace", "terminal", "activity", "host"]:
    (C / folder).rmdir()

# entry module of the dashboard crate
start_fn = start_fn.replace("fn start(root", "fn start(root").replace('println!("{}", include_str!("contract.json"));', 'println!("{CONTRACT}");')
start_fn = start_fn.replace("http::serve(kernel,", "console_web::serve(kernel,").replace("terminal::interactive(kernel)", "console_terminal::interactive(kernel)")
write("🦀️.rs", """//! 🎛️ The web, terminal and command line front ends of the console over one kernel.
use console_kernel::{err, setting, Kernel, CONTRACT};
use std::{path::Path, sync::Arc};

""" + start_fn + """/// 🚦️ Runs one `web`, `tui` or `cli` invocation and returns its process exit code.
pub fn run(root: &Path, args: &[String]) -> i32 {
    match start(root, args) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{}", serde_json::json!({"error":error}));
            1
        }
    }
}
""")
lib = DASH / "🦀️.rs"
text = lib.read_text()
lib.write_text(text.replace('#[path = "🎛️console/mod.rs"]', '#[path = "🎛️console/🦀️.rs"]'))
