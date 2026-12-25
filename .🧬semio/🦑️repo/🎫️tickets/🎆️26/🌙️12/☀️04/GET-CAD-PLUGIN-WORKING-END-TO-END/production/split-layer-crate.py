"""Moves the eight layer mutation leaves of `semio-s-artifact-cad-cad-mut-nodes` into `semio-s-artifact-cad-cad-mut-layers`. Run once from the repository root."""
import json, re
from pathlib import Path

CAD = Path("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad")
ANY = CAD / "🏅️standards/🔖️1/🪆️subsets/✳️any"
MUTATIONS = ANY / "🧬️schema/🧬️mutations"
NODES, LAYERS = "semio-s-artifact-cad-cad-mut-nodes", "semio-s-artifact-cad-cad-mut-layers"
MODULES = ("create_layer", "delete_layer", "rename_layer", "reorder_layer", "change_layer_hidden", "change_layer_locked", "change_layer_color", "change_layer_material")

def read(path):
    return path.read_text("utf-8")

def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, "utf-8")

def replace(path, old, new, count=1):
    text = read(path)
    assert text.count(old) == count, (path, old, text.count(old))
    write(path, text.replace(old, new))

nodes = read(MUTATIONS / "🕸️nodes/🦀️.rs")
blocks = re.findall(r'#\[path = "\."\]\npub mod (?:%s) \{\n.*?\n\}\n' % "|".join(MODULES), nodes, re.S)
assert len(blocks) == len(MODULES), len(blocks)
for block in blocks:
    nodes = nodes.replace(block, "")
nodes = re.sub(r"//! 🕸️ CAD organisation mutations:[^\n]*", "//! 🕸️ CAD scene-graph node mutations: create, delete and rename nodes.", nodes)
write(MUTATIONS / "🕸️nodes/🦀️.rs", nodes)
write(MUTATIONS / "📚️layers/🦀️.rs", "//! 📚️ CAD layer mutations: create, delete, rename, reorder, hide, lock, colour and re-material layers.\n\nextern crate semio_os_kernel as dsl;\nextern crate semio_os_kernel as protocol;\n\n//#region 🧩️Modules\n" + "".join(blocks) + "//#endregion 🧩️Modules\n")
manifest = read(MUTATIONS / "🕸️nodes/📦️packages/🦀️rust/Cargo.toml")
manifest = manifest.replace(f'name = "{NODES}"', f'name = "{LAYERS}"').replace('description = "cad node mutation leaves"', 'description = "cad layer mutation leaves"')
write(MUTATIONS / "📚️layers/📦️packages/🦀️rust/Cargo.toml", manifest)

workspace = CAD / "Cargo.toml"
member = '"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/%s/📦️packages/🦀️rust",\n'
replace(workspace, "    " + member % "🕸️nodes", "    " + member % "📚️layers" + "    " + member % "🕸️nodes")
table = '[workspace.dependencies.%s]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/%s/📦️packages/🦀️rust"\n\n'
replace(workspace, table % (NODES, "🕸️nodes"), table % (LAYERS, "📚️layers") + table % (NODES, "🕸️nodes"))

# consumers: every source naming a layer module of the node crate, and the manifest of its crate
consumers = [
    MUTATIONS / "🦀️.rs",
    MUTATIONS / "🧪️tests/🔬️unit/🦀️.rs",
    ANY / "✏️editor/🎮️commands/🗂️layer/🦀️.rs",
    ANY / "✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs",
]
pattern = re.compile(r"semio_s_artifact_cad_cad_mut_nodes::(?=(?:%s)\b)" % "|".join(MODULES))
for path in consumers:
    text, count = pattern.subn("semio_s_artifact_cad_cad_mut_layers::", read(path))
    assert count, path
    write(path, text)
leftover = [str(path) for path in Path("✏️s").rglob("*.rs") if pattern.search(read(path))]
assert not leftover, leftover

manifests = [MUTATIONS / "📦️packages/🦀️rust/Cargo.toml", ANY / "✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml", ANY / "✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/📦️packages/🦀️rust/Cargo.toml"]
dependents = []
for path in manifests:
    text = read(path)
    line = re.search(r"^%s = [^\n]*\n" % NODES, text, re.M)
    assert line, path
    write(path, text[: line.start()] + line.group(0).replace(NODES, LAYERS) + text[line.start() :])
    dependents.append(re.search(r'^name = "([^"]+)"', text, re.M).group(1))

for lock in (CAD / "Cargo.lock", Path("✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/Cargo.lock"), Path("✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock"), Path("🌎️hub/Cargo.lock")):
    head, *packages = read(lock).split("[[package]]\n")
    names = [re.match(r'name = "([^"]+)"', package).group(1) for package in packages]
    if NODES not in names:
        continue
    for index, name in enumerate(names):
        if name in dependents:
            packages[index] = packages[index].replace(f' "{NODES}",\n', f' "{LAYERS}",\n "{NODES}",\n')
            assert LAYERS in packages[index], (lock, name)
    at = names.index(NODES)
    packages.insert(at, packages[at].replace(NODES, LAYERS))
    write(lock, head + "".join("[[package]]\n" + package for package in packages))
    print(lock, [name for name in names if name in dependents])

owners = Path("📋️build-owners.json")
root = str(MUTATIONS / "%s/📦️packages/🦀️rust")
text = read(owners)
start = text.index('    {\n      "name": "%s",' % NODES)
end = text.index("    },\n", start) + len("    },\n")
entry = text[start:end].replace(NODES, LAYERS).replace("🕸️nodes", "📚️layers")
previous = text.index('    {\n      "name": "semio-s-artifact-cad-cad-mut-documents",')
following = text.index("    },\n", previous) + len("    },\n")
write(owners, text[:following] + entry + text[following:])
