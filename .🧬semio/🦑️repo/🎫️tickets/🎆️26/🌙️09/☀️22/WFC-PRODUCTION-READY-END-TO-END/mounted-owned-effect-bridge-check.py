from pathlib import Path
import sys
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(".")
r=root/Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
s=(r/"🧵️instance/🔌️plugin-app-impl/🦀️.rs").read_text();components=(r/"🧵️instance/👷️jobs/📥️staging/🧱️components/🦀️.rs").read_text()
assert "pub use semio_framework::kernel::HostEffectOwner;" in components, "outbox must use canonical ownership"
part=s.split("fn take_owned_typed_operation_effect",1)[1].split("fn original_picker_effect",1)[0]
assert "pending_picker_effect(&owned.effect)" in part
assert "typed_effect_outbox.pop()" in part
assert "OwnedHostEffect" in part and "effect:owned.effect" in part.replace(" ","") and "owner:owned.owner" in part.replace(" ","")
assert "fn original_picker_custody" in s and ".mounted_action_custody()" in s
print("canonical owner survives the real gated outbox dequeue")
