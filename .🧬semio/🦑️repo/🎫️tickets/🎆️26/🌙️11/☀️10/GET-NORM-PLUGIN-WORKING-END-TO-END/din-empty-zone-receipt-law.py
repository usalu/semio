import json
import re
import sqlite3
from pathlib import Path

layer = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode")
retirement = layer / "♻️retirement/🦀️.rs"
inferences = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences")
zone = inferences / "🧮️units/zones-none.rs"
fixture = zone.with_suffix(".json").read_bytes()
assert json.loads(fixture)
source = zone.read_text()
test = (inferences / "🧪️tests/🔬️compliance-report/🦀️.rs").read_text()
control = retirement.read_text()
fn = re.search(r"pub fn receive_settled_receipt_effect_preserving<E,P>\((.+?)\n \}", control, re.DOTALL)
wrapper = fn[1] if fn else ""
proof = "original.settled_receipt_proof(recipient,work,binding)"
preserve = "self.receive_original_effect_preserving_receipt_with"
pass_actual = "invoke(control,effect,owner,action,&proof,actual)"
measured = "maximum_bytes: SOURCE.len() as u64" in source and "maximum_bytes:source.len() as u64" in test
preserved = all(token in wrapper for token in [proof, preserve, pass_actual, "decoding::NativeReceivingEffectState"])
db = sqlite3.connect(":memory:")
byte_count, law = db.execute("select length(cast(? as blob)), instr(?,?)>0 and instr(?,?)>instr(?,?) and instr(?,?)>0",
                             (fixture, wrapper, pass_actual, wrapper, preserve, wrapper, proof, wrapper, "NativeReceivingEffectState")).fetchone()
assert byte_count == len(fixture) and len(fixture) < 1 << 64
assert bool(law) == preserved
assert measured and preserved, {"byteLimitUsesU64": measured, "retirementPreservesNewReceiptWithPriorProof": preserved}
print(json.dumps({"jsonByteLimit": byte_count, "priorPostProof": True, "newPostRetained": True}))
