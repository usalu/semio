"""🧪 Replay a bounded native graph against the composed Draw editor source."""

import hashlib
import json
import os
import re
import sys
import zipfile
from pathlib import Path


ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
checkout = Path.cwd()
archive = generated / "draw-mounted-editor-metadata-overlay-dec12.zip"
scope = os.environ.get("DRAW_PAIR_ROOT", "semio_s_artifact_draw_drawing_scene_mounted")
options = set(sys.argv[1:])
assert options <= {"--plan", "--abi"}
plan_only = "--plan" in options
abi_only = "--abi" in options
output = generated / ("cbabi-plan" if plan_only else "cbabi-" + scope.removeprefix("semio_plugin_"))
plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
actor_page = "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🦀️.rs"
store_dispatch = ("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/"
                  "🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs")
staged = {}
with zipfile.ZipFile(archive) as source:
    manifest = json.loads(source.read("manifest.json"))
    for name, info in manifest["files"].items():
        if abi_only and name not in (actor_page, store_dispatch) and not name.startswith((plugin, "🧰️framework/🔨️modules/🛂️manifest/🕹️actions/")):
            continue
        body = source.read("tree/" + name)
        assert hashlib.sha256(body).hexdigest() == info["sha256"]
        staged[(checkout / name).resolve()] = body.decode()

for identity, digest in (
    ("draw-retained-host-abi-dec12", "abc3a4d03fcb5f1c29e535538fe63b7e1bf28284adbd66217f9b625cc9374d23"),
    ("draw-selection-mutation-descriptor-dec12", "5a08fe20fef2d32ab9829bc472a2985d2d7320880aa59fcc2fad3166641e3d07"),
    ("draw-factory-execution-contract-dec12", "31d58d9c987724e342ab1a40956b961bb88ccedd11a159134196100896705e6f"),
    ("draw-archive-declaration-abi-dec12", "92a7f2ceb632010ec5b45db8bf522cec1120383748f3fcbda01c18eadd588070"),
    ("draw-retained-work-import-dec12", "5d1640ab0b3afb1f3c71139414febd68b39b3b4a3e05a57316f4f9e778dc5763"),
    ("draw-app-observer-exports-dec12", "caa42c8dcc63aeeef244973070ed0527cda0862bcf2ab04a277ebba58df1e9aa"),
    ("draw-operation-observer-life-dec12", "c6845e9788d468b9ad26ffc88bfbcfd8949c1c85a469317eef0356e124d4278a"),
    ("draw-dispatch-observer-r2-dec12", "62b861213c30d4c0e7c59a026705b71643b0c7cd4e0b5dae828226094a27fb7b"),
    ("draw-window-work-r2-dec12", "9a65e95b7d68e2be4a1ceb2e584ea9cc4c3331eaf5bd907406386c30d63d8caf"),
    ("draw-plugin-archive-frontier-r2-dec12", "5650d2c22ab9e4deb5c799c714a52d50169fe796fb405101239e1fd7a8ac7c70"),
):
    stage = generated / f"{identity}.zip"
    assert hashlib.sha256(stage.read_bytes()).hexdigest() == digest
    with zipfile.ZipFile(stage) as source:
        manifest = json.loads(source.read("stage.json"))
        for name in manifest["bases"]:
            staged[(checkout / name).resolve()] = source.read("tree/" + name).decode()

with zipfile.ZipFile(generated / "canvas-ui-scene-peer-dec12.zip") as source:
    assert hashlib.sha256((generated / "canvas-ui-scene-peer-dec12.zip").read_bytes()).hexdigest() == "43b3816302c1915985b3a2ef53a3538c20f3d15fc62e237b2787b643aea4eb69"
    evidence = json.loads(source.read("manifest.json"))
    heads = dict(evidence["entries"])
    for event in sorted(evidence["matches"], key=lambda row: row["hlc"]):
        heads[event["path"]] = event
    for name, local in evidence["live"].items():
        head = heads.get(name)
        digest = head.get("sha256") if head and head["operation"] == "put" else None
        if digest != local and digest:
            body = source.read("peer/" + digest)
            assert hashlib.sha256(body).hexdigest() == digest
            staged[(checkout / name).resolve()] = body.decode()
with zipfile.ZipFile(generated / "canvas-borrowed-lanes-r2-dec12.zip") as source:
    assert hashlib.sha256((generated / "canvas-borrowed-lanes-r2-dec12.zip").read_bytes()).hexdigest() == "af8a48620538622a8159898f688a075dbcaa503971dd8963a43cebd93c2dbbb1"
    manifest = json.loads(source.read("stage.json"))
    for name in manifest["bases"]:
        staged[(checkout / name).resolve()] = source.read("tree/" + name).decode()

pair = generated / "draw-mounted-fully-reconciled-dec13.zip"
assert hashlib.sha256(pair.read_bytes()).hexdigest() == "bdaafb07b9260b46e18e7eb161432929a4fcfb9973b5e51424ff5e5f3cd13ce3"
with zipfile.ZipFile(pair) as source:
    manifest = json.loads(source.read("stage.json"))
    for name in manifest["bases"]:
        staged[(checkout / name).resolve()] = source.read("tree/" + name).decode()
import runpy
close = runpy.run_path(str(ticket / "stage-draw-snapshot-close-idle-scope-r2-dec12.py"))
staged[(checkout / close["packet_path"]).resolve()] = close["packet"]
staged[(checkout / close["emitter_path"]).resolve()] = close["emitter"]
output = generated / os.environ.get("DRAW_PAIR_ABI", "vpair")

peer = generated / "viewer-2d-manifest-peer-dec13.zip"
assert hashlib.sha256(peer.read_bytes()).hexdigest() == "4a5b48426a518e74f6fb06293d29dba69fade4254529ecca766db196c2e553da"
with zipfile.ZipFile(peer) as source:
    body = source.read("peer/cff9e32ee63584139bb0516d294c94a5b68d43a956e6e83e14ad1b284083410f")
    assert hashlib.sha256(body).hexdigest() == "cff9e32ee63584139bb0516d294c94a5b68d43a956e6e83e14ad1b284083410f"
    staged[(checkout / "🧰️framework/🔨️modules/◻️2d/📦️packages/🦀️rust/Cargo.toml").resolve()] = body.decode()

protected = "🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/"
with zipfile.ZipFile(generated / "png-production-closure-bases.zip") as source:
    evidence = json.loads(source.read("manifest.json"))
    rows = evidence["entries"].copy()
    for event in sorted(evidence["matches"], key=lambda row: row["hlc"]):
        rows[event["path"]] = event
    for name, item in rows.items():
        path = (checkout / name).resolve()
        if path in staged or not name.startswith(protected):
            continue
        try:
            path.read_bytes()
        except PermissionError:
            body = source.read("peer/" + item["sha256"])
            assert item["operation"] == "put" and hashlib.sha256(body).hexdigest() == item["sha256"]
            staged[path] = body.decode()

pixels_manifest = generated / "draw-pixels-manifest-peer-dec12.zip"
assert hashlib.sha256(pixels_manifest.read_bytes()).hexdigest() == "931ceab4c34b9d62552ac5b3def32ea1ae48cb04bf454b096b123554c28c74ea"
with zipfile.ZipFile(pixels_manifest) as evidence:
    path = "🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/Cargo.toml"
    digest = "4f03895ef30b8a8931ea99f40d56ad75da16a2f89b246f6290e0abf972bf0b3e"
    body = evidence.read("peer/" + digest)
    assert hashlib.sha256(body).hexdigest() == digest
    staged[(checkout / path).resolve()] = body.decode()

root_sdk = (checkout / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🦀️.rs").resolve()
if os.environ.get("DRAW_PAIR_LOCAL_SDK") == "1":
    assert hashlib.sha256(staged[root_sdk].encode()).hexdigest() == "62172e4df7cffb8f507503e575962a79d95aa777032932be659b5277137d8222"
    body = root_sdk.read_bytes()
    assert hashlib.sha256(body).hexdigest() == "62f119164178875a5ed5a02a27367f8a43d8962bb0487f5b4546d75c67def02a"
    staged[root_sdk] = body.decode()

canonical = {}
if not plan_only:
    authority = generated / ("q" + hashlib.sha256(scope.encode()).hexdigest()[:5])
    collection = checkout / plugin / "🕹️interaction/🧬️mutations"
    authorities = [checkout / name for name in (
        "📋️build-owners.json", "📋️project.json",
        "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json",
        "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin.json",
    )]
    inventory = {path: path.read_bytes() for path in authorities}
    for path in sorted(collection.rglob("*")):
        if "🧪️tests" not in path.relative_to(collection).parts and path.is_file() and path.suffix in (".rs", ".json"):
            original = staged.get(path)
            inventory[path] = path.read_bytes() if original is None else original.encode()
    for path, body in staged.items():
        if path.is_relative_to(collection) and "🧪️tests" not in path.relative_to(collection).parts:
            inventory[path] = body.encode()
    dependencies = [path for path in inventory if path.suffix == ".rs"]
    while dependencies:
        parent = dependencies.pop()
        for filename in re.findall(rb'#\[path\s*=\s*"([^"]+)"\]', inventory[parent]):
            neighbor = (parent.parent / filename.decode()).resolve()
            if "🧪️tests" in neighbor.parts or neighbor in inventory:
                continue
            assert neighbor.is_relative_to(collection.parent) and (neighbor in staged or neighbor.is_file()), neighbor
            original = staged.get(neighbor)
            inventory[neighbor] = neighbor.read_bytes() if original is None else original.encode()
            dependencies.append(neighbor)
    for path, body in inventory.items():
        relative = path.relative_to(checkout)
        target = authority / relative
        assert len(str(target).encode("utf-16-le")) // 2 <= 256, relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(body)
        if path.suffix == ".rs":
            canonical[path] = target

source = (ticket / "check-staged-draw-graph.py").read_text()


def once(old, new):
    global source
    assert source.count(old) == 1, old
    source = source.replace(old, new)


once("staged = {}", "staged = dict(probe_stage)")
once("target.is_file() and target.suffix == \".rs\" and edited_path(target)",
     "(target in staged or target.is_file()) and target.suffix == \".rs\" and edited_path(target)")
once(r'\]\s*((?:pub(?:\([^)]*\))?\s+)?mod\s+\w+);',
     r'\]\s*(?P<attrs>(?:#\[[^\r\n]*\]\s*)*)((?:pub(?:\([^)]*\))?\s+)?mod\s+\w+);')
once('return f"{header}{m[2]} {{\\n{value}\\n}}"', 'return f"{m[\'attrs\']}{header}{m[3]} {{\\n{value}\\n}}"')
once('{m[2]};"', '{m[\'attrs\']}{m[3]};"')
once('    def replace_module(m):\n        target = (path.parent / m[1]).resolve()',
     """    def replace_module(m):
        target = (path.parent / m[1]).resolve()
        if target in canonical_sources:
            return f"#[path = {json.dumps(str(canonical_sources[target]), ensure_ascii=False)}] {m['attrs']}{m[3]};" """)
once('rustc = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()',
     'rustc = ["repo", "tools", "exec", "--light", "rustc", "--"]')
once("by_name = {}", """pack_name = "semio_framework_pack_json"
pack_variant = pack_name + "_unselected"
if pack_variant not in metadata and pack_name in metadata:
    decoder_fingerprints = metadata.get("semio_draw_member_decode", ())
    variant_markers = {mark for fingerprint, _, _ in decoder_fingerprints
                       for _, reference, _, mark in json.loads(fingerprint.read_text())["deps"]
                       if reference == pack_name}
    if len(variant_markers) == 1:
        matched = [entry for entry in metadata[pack_name] if entry[2] in variant_markers]
        assert len(matched) == 1
        metadata[pack_variant] = matched

by_name = {}""")
once('args = [rustc, "--cap-lints=allow", ', 'args = ["--cap-lints=allow", ')
once('"--crate-name", name,', '"--crate-name", pack_name if name == pack_variant else name,')
once('f"-Cmetadata=draw_staged{tag}"', 'f"-Cmetadata=draw_staged{tag}" + ("_unselected" if name == pack_variant else "")')
once('    print(f"Checking {name}", flush=True)',
     '''    if name == pack_variant:
        dest = output / f"lib{pack_name}-draw_unselected{tag}.rmeta"
    print(f"Checking {name}", flush=True)''')
once('    use_stdin = edited_path(entry)',
     """    changed_source = edited_path(entry)
    if changed_source:
        physical = output / f"{name}-{tag}.rs"
        physical.write_text(rewritten(entry))
        entry = physical""")
once('"-" if use_stdin else str(entry)', 'str(entry)')
once('    result = subprocess.run(args, input=rewritten(entry) if use_stdin else None, text=True, env=env)',
     """    response = output / f"{name}-{tag}.rsp"
    response.write_text(chr(10).join([*args, "--out-dir", str(output)]) + chr(10))
    result = subprocess.run([*rustc, "@" + str(response)], text=True, env=env)""")
once('print(build(root["id"]), flush=True)', '''reachable = set()
pending = [root["id"]]
while pending:
    next_id = pending.pop()
    if next_id in reachable:
        continue
    reachable.add(next_id)
    pending.extend(dep["unit"] for dep in units[next_id]["dependencies"] if dep["unit"] in units
                   and units[dep["unit"]]["kind"] == "library")
affected = sorted(units[identity]["name"] for identity in reachable if overlay_needed(identity))
print(json.dumps({"root": root_name, "inputs": len(staged), "reachable": len(reachable),
                  "affected": len(affected), "unitsWithoutCachedMetadata": sorted(set(affected) - set(metadata))}), flush=True)
if not plan_only:
    scene = Path.cwd() / "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene"
    for label, path in (("scene", scene / "🦀️.rs"), ("mounted", scene / "🧵️mounted/🦀️.rs")):
        (output / (label + ".rs")).write_text(rewritten(path.resolve()))
        print("materialized",label,flush=True)''')
source = source.replace("manifest.read_text()", "source(manifest)")
once('    print(f"Checking {name}", flush=True)',"""    if dest.name in reuse:
        assert hashlib.sha256(dest.read_bytes()).hexdigest() == reuse[dest.name]
        return dest
    print(f"Checking {name}", flush=True)""")
once("    externs = []", '''    externs = []
    if name == "semio_s_artifact_draw_drawing_model":
        raster = Path.cwd() / ".cache/b/r/m/u/l/p43afb/debug/build/semio-s-artifact-draw-drawing-raster-blob/100424178adfa21a/out/libsemio_s_artifact_draw_drawing_raster_blob-100424178adfa21a.rmeta"
        assert raster.is_file()
        externs.extend(("--extern",f"semio_s_artifact_draw_drawing_raster_blob={raster}"))''')
once('    name = unit["name"]\n    entries =', '''    name = unit["name"]
    pinned = output / f"lib{name}.rmeta"
    if pinned.name in reuse:
        assert hashlib.sha256(pinned.read_bytes()).hexdigest() == reuse[pinned.name]
        return pinned
    entries =''')
reuse = json.loads((generated / os.environ.get("DRAW_PAIR_PINS", "vpair-resume-pins.json")).read_text())
sys.argv = [str(ticket / "check-staged-draw-graph.py"), str(generated / "draw-materialize-focused-graph.json"),
            str(checkout / ".cache/b/r/m/u/l/p43afb"), str(output), scope]
os.environ["DRAW_GRAPH_CURRENT_MANIFEST"] = "1"
exec(compile(source, str(ticket / "check-staged-draw-graph.py"), "exec"),
     {"probe_stage": staged, "plan_only": plan_only, "canonical_sources": canonical, "reuse": reuse,"hashlib":hashlib})
