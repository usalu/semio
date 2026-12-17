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
scope = sys.argv[1]
options = set(sys.argv[2:])
assert options <= {"--plan", "--abi"}
plan_only = "--plan" in options
abi_only = "--abi" in options
output = generated / ("cbtest-plan" if plan_only else "cbtest-" + scope.removeprefix("semio_plugin_"))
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

protected = "🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/"
with zipfile.ZipFile(generated / "png-production-closure-bases.zip") as source:
    evidence = json.loads(source.read("manifest.json"))
    rows = evidence["entries"].copy()
    for event in sorted(evidence["matches"], key=lambda row: row["hlc"]):
        rows[event["path"]] = event
    for name, item in rows.items():
        path = (checkout / name).resolve()
        if abi_only or path in staged or not name.startswith(protected):
            continue
        try:
            path.read_bytes()
        except PermissionError:
            body = source.read("peer/" + item["sha256"])
            assert item["operation"] == "put" and hashlib.sha256(body).hexdigest() == item["sha256"]
            staged[path] = body.decode()

canonical = {}
if not plan_only:
    authority = generated / ("m" + hashlib.sha256(scope.encode()).hexdigest()[:5])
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
    print(build(root["id"]), flush=True)''')
test_path = checkout / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs"
test_path = test_path.resolve()
for fixture in ("🔣️.json", "canvas.json"):
    token = "include_str!(" + json.dumps(fixture, ensure_ascii=False) + ")"
    actual = "include_str!(" + json.dumps(str(test_path.parent / fixture), ensure_ascii=False) + ")"
    assert token in staged[test_path]
    staged[test_path] = staged[test_path].replace(token, actual)
once('    response = output / f"{name}-{tag}.rsp"', """    if name == 'semio_plugin_window_transient':
        args = [arg for arg in args if arg != '--crate-type=lib' and not arg.startswith('--emit=')]
        args += ['--test', '--emit=link', '-o', str(output / 'canvas-window-test')]
        cache = checkout / '.cache/b/r/m/u/l/p43afb/debug/build'
        macro, = (cache / 'semio-framework-async-macros').glob('*/out/libsemio_framework_async_macros-*.dylib')
        trace, = (cache / 'semio-framework-trace').glob('*/out/libsemio_framework_trace-*.rlib')
        args += ['--extern', f'semio_framework_async_macros={macro}', '--extern', f'semio_framework_trace={trace.with_suffix(".rmeta")}', '--extern', f'semio_framework_trace={trace}']
    response = output / f"{name}-{tag}.rsp"
""")
os.environ["DRAW_GRAPH_LINK_ALL"] = "1"
sys.argv = [str(ticket / "check-staged-draw-graph.py"), str(generated / "draw-materialize-focused-graph.json"),
            str(checkout / ".cache/b/r/m/u/l/p43afb"), str(output), scope]
os.environ["DRAW_GRAPH_CURRENT_MANIFEST"] = "1"
exec(compile(source, str(ticket / "check-staged-draw-graph.py"), "exec"),
     {"probe_stage": staged, "plan_only": plan_only, "canonical_sources": canonical})

if not plan_only:
    import subprocess
    binary = output / "canvas-window-test"
    assert binary.is_file()
    for case in ("borrowed_canvas_two_lanes_bind_requests_and_preserve_matching_sources", "borrowed_canvas_pages_match_the_owned_reference_and_reject_bad_intervals", "addressed_raster_pages_keep_the_same_inline_layers_and_scene_manifest"):
        result = subprocess.run([str(binary), case, "--nocapture", "--test-threads=1"], text=True, capture_output=True, timeout=120, check=True)
        print(result.stdout, flush=True)
        assert "1 passed; 0 failed" in result.stdout, (case, result.stdout, result.stderr)
