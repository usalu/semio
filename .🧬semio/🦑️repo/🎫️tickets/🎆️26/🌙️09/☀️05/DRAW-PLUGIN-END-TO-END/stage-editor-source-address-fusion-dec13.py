"""🪢 Fuse editor canvas source-address collection into its existing ordered scan."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root = Path(__file__).parent / "🗑️generated"
source = root / "draw-editor-shared-frame-parser-dec13.zip"
assert sha256(source.read_bytes()).hexdigest() == "55ec7bb95d280ecee6004122c560fccde1723417603af209f491653d09f80a4f"
with ZipFile(source) as archive:
    entries = {name: archive.read(name) for name in archive.namelist()}
path, = (name for name in entries if "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs" in name)
body = entries[path].decode()
def replace(old, new):
    global body
    assert body.count(old) == 1, old
    body = body.replace(old, new)
replace("    let mut scene_nodes = Vec::new();\n", "    let mut scene_nodes = Vec::new();\n    let mut source_addresses = BTreeMap::new();\n")
replace("            let id = source.id.as_str();\n", "            let id = source.id.as_str();\n            if edit_ids.contains(id) { source_addresses.insert(id, source.source_path.as_slice()); }\n")
replace("""        let selected_ids = &edit_ids;
        let source_addresses = plan.nodes.iter()
            .filter(|node| selected_ids.contains(node.id.as_str()))
            .map(|node| (node.id.as_str(), node.source_path.as_slice()))
            .collect::<BTreeMap<_, _>>();
""", "")
replace('    if let Some(plan) = plan.filter(|_| active_utility == "editNodes" && !selection.is_empty()) {', '    if plan.is_some() && active_utility == "editNodes" && !selection.is_empty() {')
assert body.index("source_addresses.insert(id, source.source_path.as_slice())") < body.index("let Some(mut node) = scene_view::view(plan, source)")
assert body.count("for source in &plan.nodes") == 1
entries[path] = body.encode()
stage = json.loads(entries["stage.json"])
stage["id"] = "draw-editor-source-address-fusion-dec13"
stage["title"] = "Fuse Canvas Selected Source Address Scan"
entries["stage.json"] = json.dumps(stage, ensure_ascii=False).encode()
out = root / (stage["id"] + ".zip")
with ZipFile(out, "w", ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
print(json.dumps({"archive": str(out), "sha256": sha256(out.read_bytes()).hexdigest(), "paths": len(stage["bases"])}))
