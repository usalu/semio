from pathlib import Path
import sys
root = Path(sys.argv[1])
r = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
a = (r / "📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs").read_text()
parent = (r / "📜️declaration/🧩️app/🦀️.rs").read_text()
e = (r / "📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs").read_text()
d = (r / "📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs").read_text()
c = (r / "🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs").read_text()
t = (r / "🧪️tests/🧬️mutation-fixtures-surface/🦀️.rs").read_text()
assert "use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle;" in parent
for s in (a, e):
 assert "fn mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32) -> Option<&'static str>" in s
 assert "fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel: &'static str) -> bool" in s
assert "E::mounted_ui_refresh_panel(owner, instance_id)" in d
assert "E::take_mounted_ui_refresh_panel(owner, instance_id, panel)" in d
assert "A::mounted_ui_refresh_panel(owner, render_operation.app_instance_id)" in c
assert "A::take_mounted_ui_refresh_panel(owner, render_operation.app_instance_id, panel)" in c
assert "App::mounted_ui_refresh_panel(&owner, other), None" in t
assert "!App::take_mounted_ui_refresh_panel(&owner, instance, other_panel)" in t
assert "App::take_mounted_ui_refresh_panel(&owner, instance, panel)" in t
print("owner-aware refresh declaration, editor delegation, consumer and wrong-instance/panel fixture are connected")
