from pathlib import Path
import json
root=Path.cwd()
ticket=Path(__file__).parent
rows=json.loads((ticket/"🧪️native-range-scheduler-binding.json").read_text())["cases"]
for row in rows:
 registration=row["registration"]
 accepted=bool(row["operationLive"] and registration is not None and registration==row["effect"])
 assert accepted is row["expected"], row["name"]
host=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/📨️original-ingress/🦀️.rs"
instance=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance"
ingress=host.read_text()
start=ingress.index("    pub(crate) fn issue_range(")
end=ingress.index("\n    pub(crate) fn cancel_receiver_demand()",start)
body=ingress[start:end]
assert "let identity = OriginalOpenIdentity" in body
assert "let effect = Effect::CurrentByteRange" in body
assert "inbox.outgoing.push_back((self.instance, effect))" in body
producer=next(instance.rglob("🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs")).read_text()
assert "HostEffectIssuance{sequence:token.sequence,attempt:token.attempt}" in producer
assert "operation:token.operation,generation:token.generation,instance:token.receiver" in producer
bound=("HostEffectIssuance" in body and "OwnedHostEffect" in body)
if not bound:
 raise SystemExit("RED: parked range enqueue has no scheduler-owned publication binding; neutral positive is not yet realizable")
