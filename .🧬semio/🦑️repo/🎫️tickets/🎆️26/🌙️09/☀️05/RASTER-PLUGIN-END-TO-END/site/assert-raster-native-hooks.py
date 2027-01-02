"""🧾 Check the retained Raster actor and editor source seams before a guest build."""
import re
from pathlib import Path
import sys

workspace = Path(sys.argv[1]).resolve(strict=True)
plugin = workspace / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
decl = plugin / "📜️declaration"


def read(base, name):
    return (base / name / "🦀️.rs").read_text(encoding="utf-8")


app = read(decl, "🧩️app/🎛️artifact-app-trait")
editor = read(decl, "🪟️surface/✏️artifact-editor-trait")
adapter = read(decl, "🪟️surface/🖊️editor-app")
continuation = read(plugin, "⚛️reactor/⏲️tasks/🔗️extension-continuation")
render = read(plugin, "🧵️instance/📄️docs/📥️staging/🖼️render")
window_owner = read(plugin, "🪟️window/🎚️config/🧭️owner-registry")
job_context = read(decl, "👷️job/🎯️completion-and-owned-context")
job_payload = (decl / "👷️job/📸️projection/📖️json-payload.rs").read_text(encoding="utf-8")
linked = (plugin / "🧵️instance/📄️docs/📥️staging/🖼️render/🔗️linked-input.rs").read_text(encoding="utf-8")

declarations = lambda text: set(re.findall(r"^\s*(?:async\s+)?(?:fn|const|type)\s+(\w+)", text, re.MULTILINE))
required = {"command_live_parent_requirement", "mounted_child_receipt", "mounted_child_receipt_enabled", "media_export_link"}
issues = []
implementation = adapter.split("impl<E: ArtifactEditor> ArtifactApp for EditorApp<E> {", 1)[1]
for name in sorted(declarations(implementation) - declarations(app)):
    issues.append(f"editor adapter implements undeclared app hook {name}")
for name in sorted(set(re.findall(r"\bE::(\w+)", implementation)) - declarations(editor)):
    issues.append(f"editor adapter calls undeclared editor hook {name}")
for title, text in (("app declaration", app), ("editor declaration", editor), ("editor adapter", adapter)):
    missing = required - declarations(text)
    issues.extend(f"{title} missing {name}" for name in sorted(missing))
if "semio_plugin_actor_host::blob_port" in continuation or "BlobTransfer" in linked:
    issues.append("linked export still names the unavailable actor blob port")
if "host.resolve_link_retained_funded(address, effect)" not in linked:
    issues.append("linked export loses the funded original host request")
if "linked_input.close_demand(original.key.app_instance_id,body)" not in render:
    issues.append("linked export retirement does not quote its exact actor instance")
if "window_config_store.borrow_media_window(id)" in render and not re.search(r"pub fn borrow_media_window\b", window_owner):
    issues.append("media export calls an undeclared window-registry lookup")
payload_hooks = set(re.findall(r"^\s*pub fn (\w+)", job_payload, re.MULTILINE))
for name in sorted(set(re.findall(r"CapturedPayloadJsonSource::(\w+)", job_context)) - payload_hooks):
    issues.append(f"command context calls undeclared captured JSON hook {name}")
if issues:
    raise SystemExit("\n".join(issues))
print(f"{workspace.name}: linked export, editor authority, and captured JSON hooks agree")
