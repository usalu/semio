from pathlib import Path
r=Path.cwd()/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
a=next(r.rglob("🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs")).read_text()
b=next(r.rglob("📨️dispatch-app-switch/🦀️.rs")).read_text()
c=next(r.rglob("🪝️window-actions/⚙️settings-and-dock-persistence/🎞️original-picker.rs")).read_text()
assert "capture_native_operation(session.instance_id, &session.app.id, *id, *generation).is_some()" in b
assert "queue_command_receipt_host_effects(controller_id, effects, action_owner, operation, None)" in a
for x in ["batch.operation, batch.command_receipt","following.operation, following.command_receipt","operation, command_receipt, session:","&owner, operation, command_receipt"]: assert x in a
assert "_command_receipt: Option<(u64, u64)>" in c
print("command receipt reaches picker boundary without granting authority")
