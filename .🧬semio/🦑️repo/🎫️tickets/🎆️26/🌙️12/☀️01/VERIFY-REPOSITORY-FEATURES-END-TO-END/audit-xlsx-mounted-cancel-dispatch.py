from pathlib import Path
import json
import os
import tempfile
import shutil
import subprocess

ticket = Path(__file__).resolve().parent
repo = next(p for p in ticket.parents if (p / "🧰️framework").is_dir())
source = (ticket / "xlsx-mounted-cancel-dispatch.rs").read_text()
root = repo / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
decoder = (root / "⏳️operation-progress/🦀️.rs").read_text()
dispatch = (root / "🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs").read_text()
fixture = json.loads((ticket / "xlsx-array-cancel-case.json").read_text())
assert 0 < fixture["requiredLookupTurns"] < fixture["maxTurns"]
for required in (
    'text.len() != 16',
    'u64::from_str_radix(text, 16)',
    'read("operationId")',
    'read("generation")',
):
    assert required in decoder, required
for required in (
    'operation.meta.instance_id != meta.instance_id',
    'operation.meta.actor != meta.actor',
    'operation.operation.generation.0 != generation',
    'operation.user_cancel_requested = true',
):
    assert required in dispatch, required
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="ac-", dir=generated) as work:
    staged = Path(work) / "dispatch.rs"
    staged.write_text(source)
    subprocess.run(
        [shutil.which("rustc"), "--edition=2024", "-Zunpretty=ast-tree", str(staged)],
        env={**os.environ, "RUSTC_BOOTSTRAP": "1"},
        stdout=subprocess.DEVNULL,
        check=True,
        timeout=30,
    )
    begin = decoder.index("pub fn decode_operation_cancellation(")
    end = decoder.index("\npub fn ", begin + 1)
    live_decoder = decoder[begin:end]
    harness = Path(work) / "wire.rs"
    harness.write_text("""
pub enum DslValue { Object(Vec<(String, DslValue)>), Text(String) }
impl DslValue {
    fn as_str(&self) -> Option<&str> {
        match self { Self::Text(value) => Some(value), _ => None }
    }
}
""" + live_decoder + """
#[test]
fn registered_cancellation_requires_lossless_integer_identities() {
    fn object(id: String, generation: String) -> DslValue {
        DslValue::Object(vec![
            ("operationId".into(), DslValue::Text(id)),
            ("generation".into(), DslValue::Text(generation)),
        ])
    }
    for (id, generation) in [(0_u64, 0_u64), (u64::MAX, (1 << 53) + 1)] {
        assert_eq!(
            decode_operation_cancellation(&object(format!("{id:016x}"), format!("{generation:016x}"))),
            Some((id, generation)),
        );
    }
    assert_eq!(decode_operation_cancellation(&object("1".into(), "0000000000000000".into())), None);
    assert_eq!(
        decode_operation_cancellation(&object("000000000000000A".into(), "0000000000000000".into())),
        None,
    );
}
""")
    binary = Path(work) / "wire"
    subprocess.run(
        [shutil.which("rustc"), "--edition=2024", "--test", str(harness), "-o", str(binary)],
        check=True,
        timeout=30,
    )
    subprocess.run([str(binary)], check=True, timeout=30)
print("Mounted cancellation driver parsed and live dispatch contract anchors matched.")
