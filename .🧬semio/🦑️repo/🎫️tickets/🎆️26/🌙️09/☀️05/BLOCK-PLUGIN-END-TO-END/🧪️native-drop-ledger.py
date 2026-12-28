from pathlib import Path
import json
import os
import shutil
import subprocess

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
fixture = json.loads((ticket / "🧫️native-drop-ledger.json").read_text())
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    import pwd
    home = Path(pwd.getpwuid(os.getuid()).pw_dir)
except ImportError:
    home = Path.home()
rustc = next(iter(home.glob(".rustup/toolchains/nightly*/bin/rustc*")), None)
if rustc is None:
    raise SystemExit("nightly rustc unavailable")

shell = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🎞️original-picker.rs"
bridge = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎞️original-media/🦀️.rs"
text = shell.read_text()
methods = text[text.index("    /// 🛬 Arms one dropped path"):text.index("    /// 📂 Starts native selection")]
text = bridge.read_text()
request = text[text.index("pub struct NativeOriginalMediaRequest"):text.index("pub(super) struct NativeOriginalMediaTransfer")]

prefix = r'''
use std::{path::PathBuf, sync::atomic::{AtomicBool, Ordering}};
const ORIGINAL_MEDIA_COMMAND_KIND: u8 = 7;
const COMMAND_MAXIMUM_BYTES: usize = 4096;
#[derive(Clone, PartialEq, Eq)]
struct OriginalMediaWireLoan { operation_id: String, generation: String, instance_id: u32, document_id: String, base_revision: String }
#[derive(Clone)]
enum DslValue { Object(Vec<(String, DslValue)>), String(String), Number(u64) }
impl DslValue {
    fn get(&self, key: &str) -> Option<&Self> { match self { Self::Object(rows) => rows.iter().find(|(name, _)| name == key).map(|(_, value)| value), _ => None } }
    fn as_u64(&self) -> Option<u64> { if let Self::Number(value) = self { Some(*value) } else { None } }
    fn as_str(&self) -> Option<&str> { if let Self::String(value) = self { Some(value) } else { None } }
}
enum Effect { RequestFileOpen { args: Option<DslValue> }, Other }
#[derive(Default)]
struct CancelToken(AtomicBool);
impl CancelToken { fn cancel_now(&self) { self.0.store(true, Ordering::SeqCst); } }
struct NativeOriginalMediaTask { plugin_id: String, request: NativeOriginalMediaRequest, cancel: CancelToken }
#[derive(Default)]
struct OpeningState {
    native_drop_arm: Option<((String, u32), String, PathBuf)>,
    native_drop_loans: Vec<((String, u32), u64, u64, Option<PathBuf>)>,
    native_original_media: Vec<NativeOriginalMediaTask>,
}
fn object(rows: Vec<(&str, DslValue)>) -> DslValue { DslValue::Object(rows.into_iter().map(|(key, value)| (key.into(), value)).collect()) }
fn args(operation: u64, generation: u64, instance: u32) -> DslValue {
    let loan = object(vec![
        ("operationId", DslValue::String(format!("{operation:016x}"))),
        ("generation", DslValue::String(format!("{generation:016x}"))),
        ("instanceId", DslValue::Number(instance.into())),
        ("documentId", DslValue::String("doc".into())),
        ("baseRevision", DslValue::String("0".repeat(64))),
    ]);
    object(vec![("originalMedia", object(vec![
        ("loan", loan), ("kind", DslValue::Number(ORIGINAL_MEDIA_COMMAND_KIND.into())),
        ("maximumFileBytes", DslValue::Number(1024)),
    ]))])
}
fn loan(operation: u64, generation: u64, instance: u32) -> NativeOriginalMediaRequest {
    NativeOriginalMediaRequest::parse(&args(operation, generation, instance), instance).unwrap().unwrap()
}
'''

def rust_string(value):
    return json.dumps(value, ensure_ascii=True)

owner, other = fixture["owner"], fixture["otherOwner"]
first, second, failed = fixture["first"], fixture["second"], fixture["failed"]
body = r'''
fn main() {
    let owner = (OWNER.to_owned(), INSTANCE);
    let other = (OTHER.to_owned(), OTHER_INSTANCE);
    let mut state = OpeningState::default();
    assert!(state.arm_native_drop(owner.clone(), ACTION.into(), "unbound.sbrep".into()));
    state.bind_native_drop(&owner, ACTION, None);
    let mut unbound = vec![Effect::RequestFileOpen { args: Some(args(FIRST_OP, FIRST_GEN, INSTANCE)) }, Effect::Other];
    state.filter_native_drop_effects(&owner, None, &mut unbound);
    assert_eq!(unbound.len(), 1);
    assert!(state.take_native_drop(&owner, &loan(FIRST_OP, FIRST_GEN, INSTANCE), Some(FIRST_OP)).is_err());
    state.cancel_native_drop(&owner);
    assert!(state.native_drop_arm.is_none());
    assert!(state.arm_native_drop(owner.clone(), ACTION.into(), FIRST_PATH.into()));
    state.bind_native_drop(&other, ACTION, Some((FIRST_OP, FIRST_GEN)));
    state.bind_native_drop(&owner, "wrong", Some((FIRST_OP, FIRST_GEN)));
    assert!(state.native_drop_loans.is_empty());
    state.bind_native_drop(&owner, ACTION, Some((FIRST_OP, FIRST_GEN)));
    assert!(state.take_native_drop(&owner, &loan(FIRST_OP, FIRST_GEN, INSTANCE), Some(SECOND_OP)).is_err());
    assert!(state.take_native_drop(&other, &loan(FIRST_OP, FIRST_GEN, INSTANCE), Some(FIRST_OP)).unwrap().is_none());
    assert!(state.take_native_drop(&owner, &loan(FIRST_OP, SECOND_GEN, INSTANCE), Some(FIRST_OP)).unwrap().is_none());
    let mut effects = vec![Effect::RequestFileOpen { args: Some(args(FIRST_OP, FIRST_GEN, INSTANCE)) }, Effect::RequestFileOpen { args: Some(args(FIRST_OP, SECOND_GEN, INSTANCE)) }, Effect::Other];
    state.filter_native_drop_effects(&owner, Some(FIRST_OP), &mut effects);
    assert_eq!(effects.len(), 2);
    state.native_original_media.push(NativeOriginalMediaTask { plugin_id: owner.0.clone(), request: loan(FIRST_OP, FIRST_GEN, INSTANCE), cancel: CancelToken::default() });
    assert!(state.arm_native_drop(owner.clone(), ACTION.into(), SECOND_PATH.into()));
    assert!(state.native_original_media[0].cancel.0.load(Ordering::SeqCst));
    state.bind_native_drop(&owner, ACTION, Some((SECOND_OP, SECOND_GEN)));
    assert_eq!(state.take_native_drop(&owner, &loan(FIRST_OP, FIRST_GEN, INSTANCE), Some(FIRST_OP)).unwrap(), Some(None));
    assert_eq!(state.take_native_drop(&owner, &loan(SECOND_OP, SECOND_GEN, INSTANCE), Some(SECOND_OP)).unwrap(), Some(Some(PathBuf::from(SECOND_PATH))));
    assert_eq!(state.take_native_drop(&owner, &loan(SECOND_OP, SECOND_GEN, INSTANCE), Some(SECOND_OP)).unwrap(), Some(None));
    assert!(state.arm_native_drop(owner.clone(), ACTION.into(), FAILED_PATH.into()));
    state.bind_native_drop(&owner, ACTION, Some((FAILED_OP, FAILED_GEN)));
    state.cancel_native_drop_operation(&owner, FAILED_OP);
    assert_eq!(state.take_native_drop(&owner, &loan(FAILED_OP, FAILED_GEN, INSTANCE), Some(FAILED_OP)).unwrap(), Some(None));
    assert!(state.arm_native_drop(other.clone(), ACTION.into(), "other.sbrep".into()));
    state.bind_native_drop(&other, ACTION, Some((100, 1)));
    state.native_original_media.push(NativeOriginalMediaTask { plugin_id: other.0.clone(), request: loan(100, 1, OTHER_INSTANCE), cancel: CancelToken::default() });
    state.cancel_native_drop(&owner);
    assert!(!state.native_original_media[1].cancel.0.load(Ordering::SeqCst));
    assert_eq!(state.take_native_drop(&other, &loan(100, 1, OTHER_INSTANCE), Some(100)).unwrap(), Some(Some(PathBuf::from("other.sbrep"))));
    while state.native_drop_loans.iter().filter(|(candidate, _, _, _)| candidate == &owner).count() < CAPACITY { state.native_drop_loans.push((owner.clone(), 1000 + state.native_drop_loans.len() as u64, 1, None)); }
    assert!(!state.arm_native_drop(owner, ACTION.into(), "over-limit.sbrep".into()));
    println!("live native drop ledger fixture passed");
}
'''
values = {
    "OWNER": rust_string(owner[0]), "INSTANCE": str(owner[1]),
    "OTHER": rust_string(other[0]), "OTHER_INSTANCE": str(other[1]),
    "ACTION": rust_string(fixture["action"]), "CAPACITY": str(fixture["capacity"]),
}
for name, entry in [("FIRST", first), ("SECOND", second), ("FAILED", failed)]:
    values.update({f"{name}_OP": str(entry["operation"]), f"{name}_GEN": str(entry["generation"]), f"{name}_PATH": rust_string(entry["path"])})
import re
body = re.sub(r"\b(?:OTHER_INSTANCE|FIRST_PATH|SECOND_PATH|FAILED_PATH|FIRST_OP|SECOND_OP|FAILED_OP|FIRST_GEN|SECOND_GEN|FAILED_GEN|INSTANCE|OWNER|OTHER|ACTION|CAPACITY)\b", lambda match: values[match.group()], body)

source = generated / "native-drop-ledger.rs"
binary = generated / ("native-drop-ledger.exe" if os.name == "nt" else "native-drop-ledger")
try:
    source.write_text(prefix + request + "\nimpl OpeningState {\n" + methods + "\n}\n" + body)
    subprocess.run([str(rustc), "--edition=2024", "-o", str(binary), str(source)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    source.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
    if not any(generated.iterdir()):
        generated.rmdir()
