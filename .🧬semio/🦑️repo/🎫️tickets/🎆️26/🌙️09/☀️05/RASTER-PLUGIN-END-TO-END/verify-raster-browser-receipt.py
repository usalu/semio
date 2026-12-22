import argparse
from pathlib import Path
import hashlib
import json
import re
import urllib.parse
import urllib.request

parser = argparse.ArgumentParser()
parser.add_argument("port", type=int, nargs="?")
parser.add_argument("--generation")
parser.add_argument("--held-source", type=Path, help="Verify against a held checkout and its cut-scoped browser publication")
parser.add_argument("--verify-current-owners", action="store_true")
parser.add_argument("--verify-staged", action="store_true")
parser.add_argument("--expect-wasm-sha256", help="Verify an explicitly pinned historical generation without comparing workspace sources")
arguments = parser.parse_args()
historical = arguments.expect_wasm_sha256 is not None
if historical and (not arguments.generation or arguments.verify_current_owners):
    parser.error("A pinned historical SHA-256 requires --generation and is incompatible with --verify-current-owners")

def file_sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


workspace = Path.cwd()
products = workspace / ".cache/b/p/m"
source_workspace = workspace
source_cut_digest = None
if arguments.held_source is not None:
    source_workspace = arguments.held_source.resolve()
    snapshot = json.loads((source_workspace / ".snapshot.json").read_bytes())
    source_cut_digest = snapshot["digest"]
    assert snapshot["version"] == 1 and re.fullmatch(r"[a-f0-9]{64}", source_cut_digest)
    assert source_workspace.name == source_cut_digest[:12]
    assert file_sha256(source_workspace / ".snapshot.rows") == source_cut_digest
    products = products / "c" / source_cut_digest

browser = products / "browser/prototype"
model_root = browser / "component-models/76f9c4358ca90be0d3e5e166"
generation = arguments.generation or json.loads((model_root / "head.json").read_bytes())["generation"]
assert len(generation) == 24 and all(digit in "0123456789abcdef" for digit in generation), generation
assert generation != "afdf553345bfc768f11610bb", "The published Raster guest is still the earlier generation"
root = model_root / generation
receipt = json.loads((root / "🧾️receipt.json").read_bytes())
sources = json.loads((root / "🧾️sources.json").read_bytes())
assert receipt["pluginId"] == "raster" and receipt["target"] == "wasm32-wasip2"
source_rows = sources["rows"]
ordered_rows = sorted(source_rows, key=lambda row: "\0".join("" if field is None else field for field in row).encode())
encoded_rows = json.dumps(ordered_rows, ensure_ascii=False, separators=(",", ":")).encode()
assert hashlib.sha256(encoded_rows).hexdigest() == sources["sourceTreeDigest"] == receipt["sourceTreeDigest"]
recorded = dict(source_rows)
assert len(recorded) == len(source_rows), "The receipt contains duplicate source paths"
if arguments.verify_current_owners:
    assert not any(path.startswith(".cache/w/") for path in recorded), "The receipt identifies projected Cargo paths"
if historical:
    assert receipt["wasmSha256"] == arguments.expect_wasm_sha256

plugin = source_workspace / "✏️s/🔌️plugins/🖨️raster"
required = (
    "🖌️repaint-canvas/🦀️.rs",
    "🌲️layer-tree-apply/🦀️.rs",
    "🔲write-pixel-region/🦀️.rs",
    "✏️editor/📤️export/🦀️.rs",
    "✏️editor/🧰️scene-helpers/🦀️.rs",
    "📦️coverage/🧵️builder/🦀️.rs",
)
if arguments.verify_current_owners:
    required += (
        "🔲write-pixel-region/🧬️schema/🔣️.json",
        "🥞️flatten-layers/🦀️.rs",
        "🧩️mutation-candidate/🦀️.rs",
        "🎭️mask-from-selection/🦀️.rs",
        "🎭️mask-from-selection/🧵️work/🦀️.rs",
        "✏️editor/🧵️retained-commands/🦀️.rs",
        "✏️editor/🖥️app/🦀️.rs",
        "🚪️io/💾️binary/🧬️mutations/borrowed.rs",
        "🚪️io/💾️binary/🧬️mutations/original.rs",
        "🚪️io/💾️binary/🧬️mutations/selection.rs",
        "🚪️io/📝️text/🧬️mutations/🦀️.rs",
    )
if not historical:
    for pattern in required:
        [file] = list(plugin.rglob(pattern))
        relative = file.relative_to(source_workspace).as_posix()
        assert recorded[relative] == hashlib.sha256(file.read_bytes()).hexdigest(), relative

if arguments.verify_current_owners:
    descriptor = json.loads((root / "🔣️.json").read_bytes())
    [mask_command] = [
        command
        for app in descriptor["manifest"]["apps"]
        for command in app["commands"]
        if command["id"] == "maskFromSelection"
    ]
    execution = mask_command["semantics"]["execution"]
    assert execution["cancellable"] and execution["undo"]["kind"] == "inverse"
    [mask_schema] = list(plugin.rglob("🎭️mask-from-selection/🧬️schema/🔣️.json"))
    authored_execution = json.loads(mask_schema.read_bytes())["x-semio-execution"]
    assert authored_execution["shape"] == "resumable"
    assert authored_execution["maximumWorkUnitsPerStep"] == 3

shared_sources = {
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs":
        "5a84ab67e9ce662b4e514cdcbf138ae8384f5c5b18ccf4b6c35dc83a10e7aa36",
    "🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs":
        "b6c01012ab091270935b358eefbacdf55e84be27a51a0f89903afa54ac8c37b5",
}
if arguments.verify_current_owners:
    shared_sources.update(dict.fromkeys((
        "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs",
        "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs",
        "🧰️framework/🔨️modules/🗜️deflate/🚰️inflater/🦀️.rs",
        "🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🦀️.rs",
        "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🗄️store-state/🦀️.rs",
        "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/♻️retirement/🦀️.rs",
        "🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs",
        "🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs",
        "🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs",
        "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🦀️.rs",
        "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs",
    )))
if not historical:
    for path, expected in shared_sources.items():
        if arguments.verify_current_owners:
            expected = file_sha256(source_workspace / path)
        assert recorded[path] == expected, path


wasm = root / "📦️component.wasm"
assert wasm.stat().st_size == receipt["wasmBytes"]
assert file_sha256(wasm) == receipt["wasmSha256"]

if arguments.verify_staged:
    staged = browser / "modules/🖨️raster"
    staged_receipt = staged / "🧾️receipt.json"
    assert staged_receipt.read_bytes() == (root / "🧾️receipt.json").read_bytes()
    transpile = json.loads((staged / "🧾️transpile.json").read_bytes())
    assert transpile["profile"] == receipt["profile"]
    assert transpile["componentReceiptSha256"] == file_sha256(staged_receipt)
    assert transpile["rawComponentSha256"] == receipt["wasmSha256"]
    assert transpile["transpile"]["key"]["inputs"]["component"] == transpile["strippedComponentSha256"]
    outputs = transpile["transpile"]["files"]
    assert any(row["path"].endswith(".core.wasm") for row in outputs)
    assert not transpile["optimized"], "This verifier expects the unoptimized prototype cores"
    vendor = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/"
    relocated_import = re.compile(rb"""(from\s+['"])""" + re.escape(vendor.encode()) + rb"""([\w-]+)\.js(['"])""")
    entry = transpile["transpile"]["key"]["tools"]["base"] + ".js"
    for row in outputs:
        path = (staged / row["path"]).resolve()
        path.relative_to(staged.resolve())
        if row["path"] == entry:
            original = relocated_import.sub(rb"\1@bytecodealliance/preview2-shim/\2\3", path.read_bytes())
            assert len(original) == row["bytes"], path
            assert hashlib.sha256(original).hexdigest() == row["sha256"], path
        else:
            assert path.stat().st_size == row["bytes"], path
            assert file_sha256(path) == row["sha256"], path
    print(f"Verified {len(outputs)} transpiled outputs bound to the exact staged receipt")

if arguments.port is not None:
    port = arguments.port
    path = urllib.parse.quote("/🔌️plugin-modules/🖨️raster/🧾️receipt.json", safe="/")
    with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=15) as result:
        assert result.read() == (root / "🧾️receipt.json").read_bytes(), "The browser server returned a different component receipt"

print(json.dumps({"generation": generation, **({"sourceCutDigest": source_cut_digest} if source_cut_digest else {}), **receipt}))
