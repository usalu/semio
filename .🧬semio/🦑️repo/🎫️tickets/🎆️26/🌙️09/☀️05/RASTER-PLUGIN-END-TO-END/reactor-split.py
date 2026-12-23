"""Splits the reactor lifecycle and turn libraries by topic inside a source clone. Usage: split.py <clone root>. Every edit asserts its anchor, so a changed source stops the run."""
import os, re, sys, json

ROOT = os.path.abspath(sys.argv[1])
assert ROOT.startswith("/private/tmp/")
OS = "🧰️framework/🛍️products/💻️os/🔨️modules/"
PL = OS + "🔌️plugin/"
RE = PL + "⚛️reactor/"
LIFE = RE + "📨️pending/"
TURN = RE + "🔄️turn/"
MARK = "📦️packages/🦀️rust"

def path(p): return os.path.join(ROOT, p)
def read(p): return open(path(p), encoding="utf-8").read()
def write(p, s):
    os.makedirs(os.path.dirname(path(p)), exist_ok=True)
    open(path(p), "w", encoding="utf-8").write(s)
def sub(p, old, new, count=1):
    s = read(p)
    assert s.count(old) == count, (p, old[:80], s.count(old))
    write(p, s.replace(old, new))
def cut(s, start, end):
    a = s.index(start)
    b = s.index(end, a) if end is not None else len(s)
    assert s.count(start) == 1, start
    return s[:a] + s[b:], s[a:b]

def rel(from_dir, to):
    return os.path.relpath(path(to), path(from_dir))

def crate(folder, name, ident, description, deps, dev=(), features="", lib="../../🦀️.rs"):
    home = folder + MARK
    def dep(d):
        if isinstance(d, str):
            return d
        key, target, extra = d
        return f'{key} = {{ path = "{rel(home, target)}"{extra} }}'
    text = f'''[package]
workspace = "{rel(home, ".")}"
name = "{name}"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "{description}"

[package.metadata.semio]
role = "framework"
id = "{ident}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "{lib}"
'''
    if features:
        text += "\n[features]\n" + features
    text += "\n[dependencies]\n" + "".join(dep(d) + "\n" for d in deps)
    if dev:
        text += "\n[dev-dependencies]\n" + "".join(dep(d) + "\n" for d in dev)
    write(home + "/Cargo.toml", text)
    project = "@semio-tech/" + ident + "-rs"
    write(home + "/📋️project.json", json.dumps({"name": project, "tags": ["scope:framework", "language:rust"]}, indent=2, ensure_ascii=False) + "\n")
    sub("Cargo.toml", f'    "{MEMBER_ANCHOR}",\n', f'    "{MEMBER_ANCHOR}",\n    "{home}",\n')
    owners = read("📋️build-owners.json")
    anchor = '    {\n      "name": "@semio-tech/plugin-reactor-lifecycle-rs",'
    entry = f'    {{\n      "name": "{project}",\n      "root": "{home}",\n      "manifest": "{home}/📋️project.json",\n      "packages": []\n    }},\n'
    assert owners.count(anchor) == 1
    write("📋️build-owners.json", owners.replace(anchor, entry + anchor))

MEMBER_ANCHOR = LIFE + MARK

def path_dep(key, target, features=None, package=None):
    extra = ""
    if features:
        extra += ", features = [" + ", ".join(f'"{f}"' for f in features) + "]"
    if package:
        extra += f', package = "{package}"'
    return (key, target, extra)

M = "🧰️framework/🔨️modules/"
FRAMEWORK = "🧰️framework/" + MARK
JOB = M + "🧵️job/" + MARK
VALUE = M + "🌱️value/" + MARK
UI_CONTRACT = M + "🖱️ui/🧬️contract/" + MARK
UI_RUNTIME = M + "🖱️ui/🧠️runtime/" + MARK
ABI = PL + "🚪️io/" + MARK
APP = RE + "🔌️app/" + MARK
KERNEL = "🧰️framework/🛍️products/💻️os/" + MARK
CORE = RE + MARK
TASKS = RE + "⏲️tasks/" + MARK
OPS = RE + "🏃️runtime/🧰️ops/" + MARK
EXCHANGE = RE + "🏃️runtime/🔄️exchange/" + MARK
OWNERSHIP = PL + "🏛️ownership/🧱️owner/" + MARK
OPERATION = PL + "♻️cancellation/" + MARK
LIMITS = TURN + "🧯️retirement-drivers-and-turn-limits/" + MARK
INGRESS = TURN + "🔌️extension-invocation-and-command-ingress/" + MARK

# ── lifecycle: pending patches ──
AUTHORITY = LIFE + "🩹️authority/"
PAGES = RE + "🏃️runtime/📮️publication/📄️pages/"
lib = LIFE + "🦀️.rs"
lifetime = RE + "🚪️lifetime/🦀️.rs"
source = read(lib)
source, region = cut(source, "//#region 📨️PendingPatchAuthority\n", '#[path = "../🚪️lifetime/🦀️.rs"]')
life_source, key = cut(read(lifetime), "/// 🔗️ Process-local descendant identity; its captured weak app lease", "struct GuestLifecycleSerial(u64);")
capture_start = key.index("    pub fn capture<PA")
capture_end = key.index("    pub fn instance(self)")
bind = '''    /// 🪪️ Binds a live lifetime to the allocation identity its captured app lease reports.
    pub fn bind(lifetime: ActorInstanceLifetime, (instance, allocation): (u32, usize)) -> Result<Self, &'static str> {
        if !lifetime.is_valid() || lifetime.instance_id != instance {
            return Err("native close allocation does not match guest lifetime");
        }
        Ok(Self { lifetime, allocation })
    }
'''
assert "lease.allocation_identity()" in key[capture_start:capture_end]
key = key[:capture_start] + bind + key[capture_end:]
life_source = life_source.replace("#[path=\"../🏃️runtime/🎞️command/📥️custody/🎟️source/🦀️.rs\"]", "pub use semio_plugin_reactor_pending_patches::NativeCloseKey;\n#[path=\"../🏃️runtime/🎞️command/📥️custody/🎟️source/🦀️.rs\"]")
assert life_source.count("NativeCloseKey::capture(lifetime, &lease)") == 1
life_source = life_source.replace("NativeCloseKey::capture(lifetime, &lease)", "NativeCloseKey::bind(lifetime, lease.allocation_identity())")
write(lifetime, life_source)

region = region.replace("//#region 📨️PendingPatchAuthority\n", "").replace("//#endregion 📨️PendingPatchAuthority\n", "")
region = region.replace("crate::instance_lifetime::NativeCloseKey", "NativeCloseKey")
region = region.replace('#[path = "🧪️tests/', '#[path = "../🧪️tests/')
assert region.count('#[path = "../🧪️tests/') == 2
write(AUTHORITY + "🦀️.rs", '''//! 📨️ Exact pending patch roots shared by native and component reactor dispatch, keyed by the exact native close identity.

use semio_framework::kernel::{ActorInstanceLifetime, ActorUiPatchReceipt};
use semio_ui_contract::{self as ui_contract, UiPatch};
use semio_ui_runtime::{SurfaceReconcilePublishedAck, SurfaceReconcilePublishedPatch, SurfaceReconcileReadyPatch};
use std::cell::RefCell;

''' + key + region.rstrip() + "\n")
assert "has_unpublished" in region

exports = "pub use semio_plugin_reactor_pending_patches::{PendingPatchAuthority, PendingPatchPhase, parse_surface_instance, with_state};\n\n"
source = source.replace('#[path = "../🚪️lifetime/🦀️.rs"]', exports + '#[path = "../🚪️lifetime/🦀️.rs"]', 1)
write(lib, source)

tests = LIFE + "🧪️tests/🔬️instance-lifetime-patch-close/🦀️.rs"
sub(tests, "crate::instance_lifetime::NativeCloseKey", "crate::NativeCloseKey", 3)
sub(LIFE + "🧪️tests/🩹️receipt/🦀️.rs", "crate::instance_lifetime::NativeCloseKey", "crate::NativeCloseKey")

# ── lifecycle: result pages ──
publication = RE + "🏃️runtime/📮️publication/🦀️.rs"
whole = read(publication)
head_end = whole.index("/// 🔁️ Units one turn may drive")
drive_start = whole.index("/// 🎛️ Each destination action consumes the same caller receipt")
publish_start = whole.index("fn publish(slot:&mut PageSlot")
tests_start = whole.index("#[cfg(test)]\n#[path=\"🧪️tests/🦀️.rs\"]")
body = whole[head_end:drive_start]
drive = whole[drive_start:publish_start]
publish = whole[publish_start:tests_start]

loop_start = drive.index("  for slot in &mut pages.slots{")
loop_end = drive.index("  pending|=!pages.terminal_is_empty();\n")
loop = drive[loop_start:loop_end].replace("for slot in &mut pages.slots{", "for slot in &mut self.slots{").replace("publish(slot,id,", "publish(slot,instance,")
method = ''' /// 🚚️ Drives every held page of one instance toward its renderer effect and answers whether any page is still held.
 pub fn drive(&mut self,instance:u32,effects:&mut Vec<Effect>,maximum_effects:usize,cx:&mut StepContext<'_>)->Result<bool,Fault>{
  let mut pending=false;
''' + loop + '''  Ok(pending||!self.terminal_is_empty())
 }
}
'''
assert body.rstrip().endswith("}")
body = body.rstrip()[:-1].rstrip() + "\n\n" + method
drive = drive[:loop_start] + "  pending|=pages.drive(id,effects,maximum_effects,cx)?;\n" + drive[loop_end + len("  pending|=!pages.terminal_is_empty();\n"):]

write(PAGES + "🦀️.rs", '''//! 📄️ The eight original result page loans of one instance, retained through funded receiving, publication and cancellation.
use semio_framework::kernel::{Effect,MessageEndpoint};
use semio_framework::Fault;
use semio_framework_actor::typed_operation_page::{ResultPageDelivery,ResultPageWireReceiver,TypedOperationResultPage};
#[cfg(test)]
use semio_framework_actor::typed_operation_page::TypedOperationResultToken;
use semio_plugin_reactor_app::app_runtime_helpers::plugin_internal_fault;
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_job::{OriginalTurnFailure,StepContext,receive_original_retained_work};
use std::mem::{size_of,ManuallyDrop};

''' + body + publish + '''#[cfg(test)]
#[path="../🧪️tests/🦀️.rs"]
mod tests;
''')
write(publication, '''//! 📮️ Reactor publication drives the retained result pages of every live instance, one bounded round per turn.
use crate::life_instance_registry::{PLUGIN_RUNTIME_INSTANCE_SLOTS,PluginRuntime};
use semio_framework::kernel::Effect;
use semio_framework::Fault;
use semio_plugin_reactor_app::app_runtime_helpers::plugin_internal_fault;
use semio_plugin_reactor_app::PluginApp;
pub use semio_plugin_reactor_result_pages::{NativeResultPages,TYPED_OPERATION_PAGES_PER_TURN_MAXIMUM,TYPED_OPERATION_UNITS_PER_TURN,close_loan_is_starved};

''' + drive.rstrip() + "\n")

life_manifest = LIFE + MARK + "/Cargo.toml"
sub(life_manifest, 'artifact-app-testing = ["original-actor-context-testing"]\noriginal-actor-context-testing = []', 'artifact-app-testing = ["original-actor-context-testing", "semio-plugin-reactor-pending-patches/artifact-app-testing"]\noriginal-actor-context-testing = ["semio-plugin-reactor-pending-patches/original-actor-context-testing"]')
sub(life_manifest, "\n[dev-dependencies]", f'semio-plugin-reactor-pending-patches = {{ path = "{rel(LIFE + MARK, AUTHORITY + MARK)}" }}\nsemio-plugin-reactor-result-pages = {{ path = "{rel(LIFE + MARK, PAGES + MARK)}" }}\n\n[dev-dependencies]')

crate(AUTHORITY, "semio-plugin-reactor-pending-patches", "plugin-reactor-pending-patches",
      "The pending patch authority of the plugin reactor and the native close identity it is keyed by",
      [path_dep("semio-framework", FRAMEWORK), path_dep("semio-framework-value", VALUE), path_dep("semio-plugin-abi", ABI),
       path_dep("semio_ui_contract", UI_CONTRACT, package="semio-ui-contract"), path_dep("semio_ui_runtime", UI_RUNTIME, package="semio-ui-runtime")],
      dev=['serde_json = "1.0.140"'], features="artifact-app-testing = []\noriginal-actor-context-testing = []\n")
crate(PAGES, "semio-plugin-reactor-result-pages", "plugin-reactor-result-pages",
      "The retained result page loans of the plugin reactor publication",
      [path_dep("semio-framework", FRAMEWORK), "semio-framework-actor = { workspace = true }", path_dep("semio-framework-job", JOB),
       path_dep("semio-framework-value", VALUE), path_dep("semio-plugin-reactor-app", APP)],
      dev=[path_dep("semio-framework-job", JOB, ["testkit"]), "semio-framework-trace = { workspace = true }",
           path_dep("semio-plugin-mounted-owner", PL + "🏇️mounted-owner/" + MARK), 'serde_json = "1.0.140"'])

# ── turn: execution clock and quiet slice into the turn limits ──
MEMBER_ANCHOR = TURN + MARK
limits = TURN + "🧯️retirement-drivers-and-turn-limits/🦀️.rs"
sub(limits, "pub use more_work_sources::TurnMoreWorkSources;\n", '''pub use more_work_sources::TurnMoreWorkSources;

#[path = "../⏱️turn-execution-and-poll-entry/⏱️execution.rs"]
mod execution;
pub use execution::{guest_turn_executing_us, with_turn_execution, with_turn_execution_clock};

#[path = "../⏱️quiet-slice-turn/🦀️.rs"]
mod quiet_slice_turn;
pub use quiet_slice_turn::*;
''')
sub(limits, "//! 🧯️ Retirement drivers and turn limits of the reactor turn: the retire-until-complete drivers and", "//! 🧯️ Retirement drivers and turn limits of the reactor turn: the executing clock, the quiet slice, the retire-until-complete drivers and")
quiet = TURN + "⏱️quiet-slice-turn/🦀️.rs"
sub(quiet, " See [`super`].", "")
entry = TURN + "⏱️turn-execution-and-poll-entry/🦀️.rs"
sub(entry, '#[path="⏱️execution.rs"]\nmod execution;\npub use execution::{guest_turn_executing_us,with_turn_execution,with_turn_execution_clock};\n\n', "")
sub(entry, "the guest turn execution witness, ", "")
limits_manifest = LIMITS + "/Cargo.toml"
sub(limits_manifest, "\n[dependencies]\n", "\n[dependencies]\nsemio-framework-trace = { workspace = true }\n")

# ── turn: exchange output ──
OUTPUT = TURN + "🔀️exchange-output/"
root = TURN + "🦀️.rs"
reconcile = TURN + "🩹️reconcile-drive-and-publication-receipts/🦀️.rs"
text = read(reconcile)
text, receipts = cut(text, "/// 🧾️ Keeps exact producer grants and original deltas together", "pub(super) fn same_command_cursor(")
text, cursor = cut(text, "pub(super) fn same_command_cursor(", "/// 🔀️ `AppFrame::UiPatch` → a real")
text, frames = cut(text, "/// 🔀️ `AppFrame::UiPatch` → a real", "#[cfg(test)]\n#[path = \"../🎟️receipt/🧪️tests/🔒️refusal/🦀️.rs\"]")
text, _ = cut(text, "#[cfg(test)]\n#[path = \"../🎟️receipt/🧪️tests/🔒️refusal/🦀️.rs\"]", None)
text = text.replace("the live patch receipt, the original publication receipts and the exchange and app frame routing.", "the live patch receipt and the turn progress.")
write(reconcile, text.rstrip() + "\n")

resumes = TURN + "📬️task-resumes-and-wire-effects/🦀️.rs"
text = read(resumes)
text, wire = cut(text, "// 🚫️async: E5 executor bridge — `store::pack_rt::decode_wire_value` is genuinely", "#[cfg(test)]\n#[path = \"🧪️tests/🔬️unit/🦀️.rs\"]")
text = text.replace("drained task resumes and the decoded wire effects, replay shell commands, file opens, app events and admitted effects.", "drained task resumes and their fault rules.")
write(resumes, text)

text = read(entry)
text, exchange = cut(text, "/// 🔀️ Borrows the retained command and partial output", "pub(super) async fn plugin_exchange_turn")
start = read(entry).index("pub(super) async fn plugin_exchange_turn")
rest = read(entry)[start:]
end = rest.index("\n}\n") + 3
exchange += rest[:end]
assert "plugin_exchange(runtime,instance_id" in exchange
text = text.replace(rest[:end], "")
text = text.replace("the boxed plugin exchange and ", "")
write(entry, text.rstrip() + "\n")

sub(root, 'semio_plugin_abi::component_persistent_local!{static REFUSED_PUBLICATION:RefCell<Option<RefusedPublicationOwner>>=RefCell::new(None);}\n', 'pub use semio_plugin_reactor_turn_exchange_output::{OriginalPublicationReceiptRefusal, OriginalPublicationReceipts, collect_original_publication_receipts, decode_wire_effect};\nuse semio_plugin_reactor_turn_exchange_output::{decode_wire_app_event, plugin_exchange_turn, push_admitted_effect, retire_refused_publication, route_app_frame, route_exchange_output};\n')

public = lambda s: s.replace("pub(super) ", "pub ")
receipts = public(receipts).replace("pub struct RefusedPublicationOwner{pub instance:u32,pub operation", "struct RefusedPublicationOwner{instance:u32,operation")
assert "struct RefusedPublicationOwner{instance:u32" in receipts, receipts[:200]
owner_line = next(l for l in receipts.split("\n") if l.startswith("struct RefusedPublicationOwner{"))
receipts = receipts.replace(owner_line, owner_line.replace(",pub ", ","))
for name in ["retire_refused_publication", "retain_refused_publication", "route_exchange_output", "route_app_frame", "push_admitted_effect", "decode_wire_app_event", "plugin_exchange_turn"]:
    pass
exchange = public(exchange)
exchange = exchange.replace("/// 🔀️ Borrows the retained command and partial output; its data remains in the actual Source home.\n", "/// 🔀️ Borrows the retained command and partial output; its data remains in the actual Source home.\n")
write(OUTPUT + "🦀️.rs", '''//! 🔀️ What one plugin exchange hands back to the reactor turn: the original publication receipts, the refused publication and the routing of frames, wire effects and app events.

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
use semio_framework::kernel::{Effect, MessageEndpoint, UiPatch};
use semio_plugin_reactor_core::{ARMED_TIMERS, shell_fault_effect};
use semio_plugin_reactor_lifecycle::{parse_surface_instance, with_state as with_pending_patches};
use semio_plugin_reactor_tasks::JOB_RENDER_BINDINGS;
use semio_plugin_reactor_turn_limits::PATCH_CLOSE_UNITS_PER_TURN;
use semio_ui_contract as ui_contract;
use std::cell::RefCell;

semio_plugin_abi::component_persistent_local!{static REFUSED_PUBLICATION:RefCell<Option<RefusedPublicationOwner>>=RefCell::new(None);}

''' + exchange.rstrip() + "\n\n" + receipts.rstrip() + "\n\n" + public(frames).rstrip() + "\n\n" + public(wire).rstrip() + '''

#[cfg(test)]
#[path = "../🎟️receipt/🧪️tests/🔒️refusal/🦀️.rs"]
mod refused_publication_tests;
''')

# ── turn: command ingress ──
ingress = TURN + "⌨️command-ingress-turn/🦀️.rs"
sub(ingress, "use super::*;\nuse semio_plugin_reactor_lifecycle::command_stall", '''use semio_framework::kernel::Effect;
use semio_plugin_reactor_core::{ReactorClosePeers, advance_command_cursor, terminal_command_ingress};
use semio_plugin_reactor_extension_ingress::*;
use semio_plugin_reactor_lifecycle::life_reactor_close::{native_close_key, reactor_close_fault};
#[cfg(test)]
use semio_plugin_reactor_lifecycle::instance_lifetime;
use semio_plugin_reactor_turn_exchange_output::{collect_original_publication_receipts, plugin_exchange_turn, retain_refused_publication, route_exchange_output};
use semio_plugin_reactor_turn_limits::{guest_turn_executing_us, quiet_slice_open};
use semio_plugin_reactor_lifecycle::command_stall''')
sub(ingress, "#[cfg(test)]\nuse semio_plugin_reactor_lifecycle::instance_lifetime;\n", "use semio_plugin_reactor_lifecycle::instance_lifetime;\n")
sub(ingress, " See [`super`].", "")
sub(ingress, "pub(super) fn retained_command_waits_for_maintenance", "pub fn retained_command_waits_for_maintenance")
sub(ingress, "pub(super) async fn drive_command_ingress", "pub async fn drive_command_ingress")
sub(ingress, "pub(super) struct CommandIngressTurn<'a>", "struct CommandIngressTurn<'a>")
sub(ingress, "/// ⌨️ The command ingress status, retained owner", "/// 📍️ Whether two cursors name the same page of the same command, whatever its index.\n" + cursor.replace("pub(super) ", "").rstrip() + "\n\n/// ⌨️ The command ingress status, retained owner")
sub(root, '#[path = "⌨️command-ingress-turn/🦀️.rs"]\nmod command_ingress_turn;\nuse command_ingress_turn::*;\n', "use semio_plugin_reactor_command_ingress_turn::{drive_command_ingress, retained_command_waits_for_maintenance};\n")
sub(root, '#[path = "⏱️quiet-slice-turn/🦀️.rs"]\nmod quiet_slice_turn;\n#[doc(hidden)]\npub use quiet_slice_turn::*;\n', "#[doc(hidden)]\npub use semio_plugin_reactor_turn_limits::{OpeningPacing, QUIET_TURN_SLICE_US, archive_maintenance_slice_open, archive_maintenance_slice_us, guest_turn_executing_us, intent_step_repeats, live_cleanup_pump_open, opening_slice_open, quiet_slice_open, with_turn_execution, with_turn_execution_clock};\n")

# native close key lives with the close registry
more = TURN + "🔦️more-work-sources-and-tracing/🦀️.rs"
text = read(more)
a = text.index("pub(super) fn native_close_key<")
b = text.index("\n}\n", a) + 3
function = text[a:b]
write(more, text[:a] + text[b:].lstrip("\n"))
sub(root, "use semio_plugin_reactor_lifecycle::life_reactor_close::reactor_close_fault;\n", "use semio_plugin_reactor_lifecycle::life_reactor_close::{native_close_key, reactor_close_fault};\n")
close = LIFE + "🔒️reactor-close/🦀️.rs"
function = function.replace("pub(super) ", "pub ").replace("semio_plugin_reactor_lifecycle::", "crate::").replace("instance_lifetime::NativeCloseKey", "crate::instance_lifetime::NativeCloseKey")
write(close, read(close).rstrip() + "\n\n/// 🪪️ The close identity of a live instance, with a busy lifecycle authority told apart from a missing lifetime.\n" + function)

turn_manifest = TURN + MARK + "/Cargo.toml"
sub(turn_manifest, "semio-plugin-reactor-receiving-source = ", f'semio-plugin-reactor-command-ingress-turn = {{ path = "{rel(TURN + MARK, TURN + "⌨️command-ingress-turn/" + MARK)}" }}\nsemio-plugin-reactor-turn-exchange-output = {{ path = "{rel(TURN + MARK, OUTPUT + MARK)}" }}\nsemio-plugin-reactor-receiving-source = ')

crate(OUTPUT, "semio-plugin-reactor-turn-exchange-output", "plugin-reactor-turn-exchange-output",
      "The publication receipts and output routing of one plugin exchange of the reactor turn",
      [path_dep("semio-framework", FRAMEWORK), path_dep("semio-framework-async", M + "⏳️async/" + MARK), path_dep("semio-framework-job", JOB),
       path_dep("semio-framework-value", VALUE), path_dep("semio-os-kernel", KERNEL), path_dep("semio-plugin-abi", ABI),
       path_dep("semio-plugin-operation", OPERATION), path_dep("semio-plugin-ownership", OWNERSHIP), path_dep("semio-plugin-reactor-app", APP),
       path_dep("semio-plugin-reactor-core", CORE), path_dep("semio-plugin-reactor-lifecycle", LIFE + MARK), path_dep("semio-plugin-reactor-tasks", TASKS),
       path_dep("semio-plugin-reactor-turn-limits", LIMITS), path_dep("semio-plugin-runtime-exchange", EXCHANGE), path_dep("semio-plugin-runtime-ops", OPS),
       path_dep("semio_ui_contract", UI_CONTRACT, package="semio-ui-contract"), 'serde_json = "1.0.140"'],
      dev=[path_dep("semio-framework-job", JOB, ["testkit"])])
crate(TURN + "⌨️command-ingress-turn/", "semio-plugin-reactor-command-ingress-turn", "plugin-reactor-command-ingress-turn",
      "The command ingress phase of the plugin reactor turn",
      [path_dep("semio-framework", FRAMEWORK), path_dep("semio-framework-diagnostic", M + "⚠️diagnostic/" + MARK), path_dep("semio-framework-job", JOB),
       path_dep("semio-framework-value", VALUE), path_dep("semio-os-kernel", KERNEL), path_dep("semio-plugin-actor-host", PL + "🌐host/" + MARK),
       path_dep("semio-plugin-ownership", OWNERSHIP), path_dep("semio-plugin-reactor-app", APP), path_dep("semio-plugin-reactor-core", CORE),
       path_dep("semio-plugin-reactor-extension-ingress", INGRESS), path_dep("semio-plugin-reactor-lifecycle", LIFE + MARK),
       path_dep("semio-plugin-reactor-turn-exchange-output", OUTPUT + MARK), path_dep("semio-plugin-reactor-turn-limits", LIMITS),
       path_dep("semio-plugin-runtime-exchange", EXCHANGE), path_dep("semio-plugin-runtime-ops", OPS)],
      dev=[path_dep("semio-framework-job", JOB, ["testkit"]), 'serde_json = "1.0.140"'],
      features='original-actor-context-testing = ["semio-plugin-reactor-extension-ingress/original-actor-context-testing"]\n', lib="../../🦀️.rs")
sub(turn_manifest, 'original-actor-context-testing = ["semio-plugin-reactor-extension-ingress/original-actor-context-testing"]', 'original-actor-context-testing = ["semio-plugin-reactor-extension-ingress/original-actor-context-testing", "semio-plugin-reactor-command-ingress-turn/original-actor-context-testing"]')

# ── tests that read the sources ──
def edit(p, old, new, count=1): sub(p, old, new, count)
edit(PL + "🧪️tests/🧪️reactor-contract-oracles/🟦️.ts", '"../../⚛️reactor/📨️pending/🦀️.rs"', '"../../⚛️reactor/📨️pending/🩹️authority/🦀️.rs"')
edit(PL + "🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6-x/🦀️.rs", '"/../../../../⚛️reactor/📨️pending/🦀️.rs"', '"/../../../../⚛️reactor/📨️pending/🩹️authority/🦀️.rs"')
edit(PL + "🧪️tests/🔬️app-typed-command-full-operation/🧾️source-rejection-anchors-and-host-lane/🦀️.rs", '"../../../../⚛️reactor/🏃️runtime/📮️publication/🦀️.rs"', '"../../../../⚛️reactor/🏃️runtime/📮️publication/📄️pages/🦀️.rs"')
edit(RE + "🏃️runtime/📖️source-text/🟦️.ts", '  "../../📨️pending/🦀️.rs",\n', '  "../../📨️pending/🦀️.rs",\n  "../../📨️pending/🩹️authority/🦀️.rs",\n  "../📮️publication/📄️pages/🦀️.rs",\n')
edit(RE + "🎟️context/🌉️call/⚖️failure-debit/🧪️tests/🟦️.ts", '"📨️pending/🦀️.rs",', '"📨️pending/🦀️.rs","📨️pending/🩹️authority/🦀️.rs","🔄️turn/⌨️command-ingress-turn/🦀️.rs","🔄️turn/🔀️exchange-output/🦀️.rs","🔄️turn/🧯️retirement-drivers-and-turn-limits/🦀️.rs",')
# ── imports that left with the moved code ──
edit(lib, "use semio_ui_contract::{self as ui_contract, UiPatch};\nuse semio_ui_runtime::{SurfaceReconcilePublishedAck, SurfaceReconcilePublishedPatch, SurfaceReconcileReadyPatch};\n", "")
def unuse(p, old, new): edit(p, old, new)
unuse(root, "advance_command_cursor, ", "")
unuse(root, ", terminal_command_ingress};", "};")
unuse(root, "TurnStatus, UiPatch};", "TurnStatus};")
unuse(root, "plugin_exchange_turn, ", "")
unuse(OUTPUT + "🦀️.rs", "parse_surface_instance, with_state as with_pending_patches", "with_state as with_pending_patches")
# ── dependency lock: the new manifests use serde_json ──
new = [d + MARK + "/Cargo.toml" for d in [AUTHORITY, PAGES, OUTPUT, TURN + "⌨️command-ingress-turn/"]]
lock = read("🔒️dependencies.json").split("\n")
anchor = LIFE + MARK + "/Cargo.toml"
hits = [i for i, line in enumerate(lock) if line.strip().rstrip(",") == f'"{anchor}"']
assert len(hits) == 1, hits
first = hits[0]
while lock[first - 1].strip().startswith('"🧰') or lock[first - 1].strip().startswith('"✏'):
    first -= 1
last = hits[0]
while lock[last].rstrip().endswith(","):
    last += 1
users = [line.strip().rstrip(",").strip('"') for line in lock[first:last + 1]]
for manifest in new:
    users.insert(next((i for i, u in enumerate(users) if u > manifest), len(users)), manifest)
indent = lock[hits[0]][: len(lock[hits[0]]) - len(lock[hits[0]].lstrip())]
lock[first:last + 1] = [f'{indent}"{u}",' for u in users[:-1]] + [f'{indent}"{users[-1]}"']
write("🔒️dependencies.json", "\n".join(lock))
print("split written")
