"""🪪 Execute exact staged Draw activation methods against finite custody laws."""

import json
import os
import subprocess
import sys
import weakref
import zipfile
from pathlib import Path


ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
cases = json.loads((ticket / "draw-mounted-activation-cases-dec12.json").read_text())
with zipfile.ZipFile(generated / "draw-mounted-activation-custody-dec12.zip") as stage:
    assert stage.testzip() is None
    files = {path[5:]: stage.read(path).decode() for path in stage.namelist() if path.startswith("tree/")}
    manifest = json.loads(stage.read("stage.json"))
assert set(files) == set(manifest["bases"]) and len(files) == 12


def by_suffix(suffix):
    matches = [body for path, body in files.items() if path.endswith(suffix)]
    assert len(matches) == 1, suffix
    return matches[0]


def between(source, first, last):
    start = source.index(first)
    return source[start:source.index(last, start)]


host = by_suffix("🌐host/📮️requests/🦀️.rs")
pending = by_suffix("👁️view/🔭️artifact-view/🦀️.rs")
cell = by_suffix("♻️reactor-lifecycle/🛎️app-cell/🦀️.rs")
opening = by_suffix("📦️instances/🚪️opening/🦀️.rs")
closing = by_suffix("♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs")
projection = by_suffix("🖼️render/📥️staging/🪟️projections/🦀️.rs")
assert opening.count("cell.bind_activation();") == 2
assert opening.index("cell.bind_activation();") < opening.index("instances.insert_admitted(instance_id,cell)")
resume = opening[opening.index("pub async fn plugin_create_app_with_id"):]
assert resume.index("cell.bind_activation();") < resume.index("list.insert_admitted(id, cell)")
assert "cell.revoke_activation();" in closing and "activation_live: AtomicBool::new(true)" in cell
assert projection.index("activation_progress.fits(cx.retained_grant())") < projection.index("A::pending_effects(")
assert projection.index("snapshot_activation_was_taken()") < projection.index("cx.consume_retained(activation_progress)")
assert "self.tools.mounted_activation_lease = Some(lease);" in by_suffix("🔌️plugin-app-impl/🦀️.rs")
assert "PluginApp::bind_activation_lease(" in by_suffix("🧱️construction/📦️original/🦀️.rs")

start = host.index("/// 🪪️ A live mounted allocation")
close = host.index("\n}\n", host.index("impl ActivationLease", start))
lease = host[start:close + len("\n}\n")]
methods = between(pending, " pub fn take_snapshot_read(&self)", "\n }\n")
methods = methods.replace("semio_plugin_actor_host::requests::", "").replace("store::os_store::snapshot_read::SnapshotRead<P>", "P")
rust = lease + """
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::cell::Cell;
type Fault = &'static str;
fn plugin_sdk_fault(reason: &'static str) -> Fault { reason }
struct Owner(AtomicBool);
impl ActivationOwner for Owner {
    fn activation_is_live(&self) -> bool { self.0.load(Ordering::Acquire) }
}
struct ArtifactPendingView<'a,P> {
    snapshot_read: Mutex<Option<P>>,
    activation: Option<&'a ActivationLease>,
    activation_taken: Cell<bool>,
}
impl<'a,P> ArtifactPendingView<'a,P> {
""" + methods + """
}
fn owner() -> Arc<Owner> { Arc::new(Owner(AtomicBool::new(true))) }
fn pending<'a>() -> ArtifactPendingView<'a,usize> {
    ArtifactPendingView { snapshot_read: Mutex::new(Some(37)), activation: None, activation_taken: Cell::new(false) }
}
fn main() {
    let a = owner();
    let b = owner();
    let exact = ActivationLease::from_owner(&a);
    let sibling = ActivationLease::from_owner(&a);
    let foreign = ActivationLease::from_owner(&b);
    println!("exact-live {} {}", exact.same_owner(&sibling), exact.matches(&sibling));
    println!("foreign-live {} {}", exact.same_owner(&foreign), exact.matches(&foreign));
    let frame = pending().with_snapshot_activation(Some(&exact));
    let busy = frame.snapshot_read.lock().unwrap();
    assert!(frame.take_snapshot_read_with_activation().is_err());
    assert!(!frame.snapshot_activation_was_taken());
    drop(busy);
    let (read, activation) = frame.take_snapshot_read_with_activation().unwrap();
    assert_eq!(read, 37);
    assert!(activation.unwrap().matches(&exact) && frame.snapshot_activation_was_taken());
    assert!(frame.take_snapshot_read().is_err() && frame.take_snapshot_read_with_activation().is_err());
    let plain = pending();
    let (read, activation) = plain.take_snapshot_read_with_activation().unwrap();
    assert!(read == 37 && activation.is_none() && !plain.snapshot_activation_was_taken());
    a.0.store(false, Ordering::Release);
    println!("exact-revoked {} {}", exact.same_owner(&sibling), exact.matches(&sibling));
    assert_eq!(Arc::strong_count(&a), 1);
    drop(a);
    println!("exact-dropped {} {}", exact.same_owner(&sibling), exact.matches(&sibling));
}
"""


class State:
    live = True


a, b = State(), State()
exact, sibling, foreign = weakref.ref(a), weakref.ref(a), weakref.ref(b)
identity = {key: key != "foreign-live" for key in ("exact-live", "foreign-live", "exact-revoked", "exact-dropped")}
live = {"exact-live": exact() is sibling() and a.live, "foreign-live": exact() is foreign() and a.live}
a.live = False
live["exact-revoked"] = exact() is sibling() and a.live
del a
live["exact-dropped"] = exact() is not None
assert cases == [[key, identity[key], live[key]] for key in identity]
expected = "\n".join(f"{key} {str(same).lower()} {str(valid).lower()}" for key, same, valid in cases)

build = generated / "draw-mounted-custody-native"
build.mkdir()
source = build / "main.rs"
source.write_text(rust)
rustc = Path(sys.argv[1])
binary = build / "witness"
subprocess.run([str(rustc), "--edition=2021", "-o", str(binary), str(source)], check=True,
               env={**os.environ, "TMPDIR": str(build.resolve())})
actual = subprocess.check_output([str(binary)], text=True).strip()
assert actual == expected, actual
print(actual)
print("Snapshot read denial, transfer, one-shot recovery and activation custody matched")
with (generated / "draw-mounted-activation-parse-dec12.json").open("x") as stream:
    json.dump(files, stream, ensure_ascii=False)
