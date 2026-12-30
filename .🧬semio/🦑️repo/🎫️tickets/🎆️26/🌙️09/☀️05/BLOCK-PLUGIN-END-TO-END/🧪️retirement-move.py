from pathlib import Path
import hashlib, json
root = Path.cwd()/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
source = next(root.rglob("🧵️retained-command/🔄️full-operation/🧱️owner/retirement-run.rs")).read_text()
start = source.index("        let (grant, mut spent) = owner.original_retirement_receipt.take()")
end = source.index("\n        Ok(spent != before)", start) + len("\n        Ok(spent != before)")
fixture = json.loads((Path(__file__).parent/"🧫️retirement-body.json").read_text())
assert hashlib.sha256(source[start:end].encode()).hexdigest() == fixture["sha256"]
caller = next(root.rglob("🧾️typed-operations/📥️staging/♻️retirement/🦀️.rs")).read_text()
assert "retirement_run::retire_granted_typed_operation_run(owner, cx, started_us, authority, direct, remaining_plugin_turn_grant)" in caller
print("retirement body and call boundary preserved")
