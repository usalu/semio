"""📦 Attach a pinned component candidate, without asserting release readiness."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import tempfile

HEX = re.compile(r"^[0-9a-f]{64}$")
RECEIPT = "🧾️receipt.json"
SOURCES = "🧾️sources.json"
TRANSPILE = "🧾️transpile.json"
OWNER = ".semio-artifact.json"
DESTINATION = ".cache/b/p/m/browser/release/modules/🖨️raster"

def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as file:
        for chunk in iter(lambda: file.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()

def safe_path(root, value):
    if not isinstance(value, str) or "\\" in value:
        raise ValueError("invalid path")
    parts = PurePosixPath(value)
    if parts.is_absolute() or any(p in ("", ".", "..") for p in parts.parts):
        raise ValueError("invalid path")
    result = root.joinpath(*parts.parts)
    if any(root.joinpath(*parts.parts[:i]).is_symlink() for i in range(1, len(parts.parts) + 1)) or root not in result.resolve().parents:
        raise ValueError("unowned file")
    return result

def snapshot_rows(snapshot, expected):
    rows_file = snapshot / ".snapshot.rows"
    if sha(rows_file) != expected or json.loads((snapshot / ".snapshot.json").read_text()).get("digest") != expected:
        raise ValueError("snapshot custody mismatch")
    rows = {}
    with rows_file.open() as file:
        for line in file:
            fields = line.rstrip("\n").split("\t")
            if len(fields) >= 3:
                rows[fields[1]] = fields[2] if fields[0] == "f" else "non-file"
    return rows

def validate(snapshot, source, raw, roster_file, roster_digest, snapshot_digest):
    snapshot = snapshot.resolve(strict=True)
    source = source.resolve(strict=True)
    if not HEX.fullmatch(roster_digest) or sha(roster_file) != roster_digest:
        raise ValueError("artifact roster mismatch")
    roster = json.loads(roster_file.read_text())
    if roster.get("version") != 1 or roster.get("kind") != "raster-component" or not isinstance(roster.get("files"), dict):
        raise ValueError("unsupported artifact kind")
    files = roster["files"]
    if not {RECEIPT, SOURCES, TRANSPILE, OWNER}.issubset(files) or not all(isinstance(v, str) and HEX.fullmatch(v) for v in files.values()):
        raise ValueError("incomplete artifact roster")
    for path, digest in files.items():
        if sha(safe_path(source, path)) != digest:
            raise ValueError("artifact content mismatch")
    owner = json.loads((source / OWNER).read_text())
    if owner.get("version") != 1 or owner.get("owner") != "🌎️hub/🧩️compositions/🖨️raster/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser" or not isinstance(owner.get("files"), list) or set(owner["files"]) | {OWNER} != set(files):
        raise ValueError("component owner roster mismatch")
    receipt_text = (source / RECEIPT).read_text()
    receipt = json.loads(receipt_text)
    keys = ["schema", "pluginId", "packageId", "profile", "target", "wasmSha256", "wasmBytes", "semanticDescriptorSha256", "toolchain", "sourceTreeDigest", "provenanceSha256"]
    if list(receipt) != keys or receipt_text != json.dumps(receipt, ensure_ascii=False, indent=2) + "\n" or receipt.get("schema") != "semio.plugin.component-receipt/v1" or receipt.get("pluginId") != "raster" or receipt.get("packageId") != "semio:raster" or receipt.get("profile") != "release" or receipt.get("target") != "wasm32-wasip2":
        raise ValueError("invalid component receipt")
    if any(not isinstance(receipt.get(k), str) or not HEX.fullmatch(receipt[k]) for k in ("wasmSha256", "semanticDescriptorSha256", "sourceTreeDigest", "provenanceSha256")) or not isinstance(receipt.get("wasmBytes"), int) or receipt["wasmBytes"] < 8 or receipt["wasmBytes"] > 1073741824 or not isinstance(receipt.get("toolchain"), str) or not re.fullmatch(r"rustc .+ \([0-9a-f]+\)", receipt["toolchain"]):
        raise ValueError("invalid component receipt fields")
    if raw.is_symlink() or raw.stat().st_size != receipt["wasmBytes"] or sha(raw) != receipt["wasmSha256"]:
        raise ValueError("raw component mismatch")
    provenance = json.loads((source / SOURCES).read_text())
    rows = provenance.get("rows")
    if provenance.get("schema") != "semio.plugin.component-sources/v1" or not isinstance(rows, list) or not rows or any(not isinstance(row, list) or len(row) != 2 or not isinstance(row[0], str) or (row[1] is not None and (not isinstance(row[1], str) or not HEX.fullmatch(row[1]))) for row in rows):
        raise ValueError("invalid component source rows")
    ordered = sorted(rows, key=lambda row: (row[0] + "\0" + (row[1] or "")).encode())
    digest = hashlib.sha256(json.dumps(ordered, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
    if rows != ordered or len({row[0] for row in rows}) != len(rows) or digest != provenance.get("sourceTreeDigest") or digest != receipt["sourceTreeDigest"]:
        raise ValueError("component source digest mismatch")
    recorded = snapshot_rows(snapshot, snapshot_digest)
    if any(recorded.get(path) != digest for path, digest in rows):
        raise ValueError("component source differs from snapshot")
    transpile = json.loads((source / TRANSPILE).read_text())
    if transpile.get("version") != 1 or transpile.get("profile") != "release" or transpile.get("componentReceiptSha256") != sha(source / RECEIPT) or transpile.get("rawComponentSha256") != receipt["wasmSha256"]:
        raise ValueError("transpile receipt mismatch")
    optimized = {row["core"]: row["observation"]["files"][0] for row in transpile.get("optimized", [])}
    for row in transpile["transpile"]["files"]:
        expected = optimized.get(row["path"], row)
        path = safe_path(source, row["path"])
        if row["path"] not in files or sha(path) != expected["sha256"] or path.stat().st_size != expected["bytes"]:
            raise ValueError("transpiled output mismatch")
    return files

def attach(tree, source, files):
    tree = tree.resolve(strict=True)
    source = source.resolve(strict=True)
    target = tree / DESTINATION
    parent = tree
    for part in PurePosixPath(DESTINATION).parts[:-1]:
        parent = parent / part
        if parent.is_symlink():
            raise ValueError("symlink in attachment path")
        parent.mkdir(exist_ok=True)
    if tree not in target.parent.resolve().parents or target.exists() or target.is_symlink():
        raise ValueError("unsafe or occupied attachment")
    lock = target.with_name(target.name + ".lock")
    lock.mkdir()
    temporary = None
    try:
        if target.exists() or target.is_symlink():
            raise ValueError("occupied attachment")
        temporary = Path(tempfile.mkdtemp(prefix=".component-", dir=target.parent))
        for relative, expected in files.items():
            origin = safe_path(source, relative)
            output = safe_path(temporary, relative)
            output.parent.mkdir(parents=True, exist_ok=True)
            with origin.open("rb") as src, output.open("xb") as dst:
                shutil.copyfileobj(src, dst, 1024 * 1024)
            if sha(output) != expected:
                raise ValueError("artifact changed during copy")
        os.rename(temporary, target)
        temporary = None
    finally:
        if temporary is not None:
            shutil.rmtree(temporary)
        lock.rmdir()

def main():
    parser = argparse.ArgumentParser()
    for name in ("tree", "snapshot", "source", "raw", "roster", "frontend-manifest"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--snapshot-digest", required=True)
    parser.add_argument("--roster-digest", required=True)
    parser.add_argument("--interface-digest", required=True)
    parser.add_argument("--interface-count", type=int, required=True)
    args = parser.parse_args()
    tree = args.tree.resolve(strict=True)
    snapshot = args.snapshot.resolve(strict=True)
    source = args.source.resolve(strict=True)
    workspace = Path.cwd().resolve()
    if tree == snapshot or snapshot in tree.parents or tree in snapshot.parents or tree == source or source in tree.parents or tree in source.parents or tree == workspace or workspace in tree.parents:
        raise ValueError("tree must be separate from source and workspace")
    spec = importlib.util.spec_from_file_location("frozen_tree", Path(__file__).with_name("frozen-tree.py"))
    frozen = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(frozen)
    seal = json.loads(args.frontend_manifest.read_text())
    if seal.get("source") != str(snapshot) or seal.get("sourceDigest") != args.snapshot_digest or seal.get("snapshotRowsDigest") != args.snapshot_digest or seal.get("interfaceDigest") != args.interface_digest or seal.get("interfaceCount") != args.interface_count or len(seal.get("rows", {})) != args.interface_count or frozen.aggregate(seal["rows"]) != args.interface_digest:
        raise ValueError("frontend manifest mismatch")
    if json.loads((tree / ".frozen-tree.json").read_text()) != {"sourceDigest": args.snapshot_digest, "interfaceDigest": args.interface_digest, "interfaceCount": args.interface_count}:
        raise ValueError("tree preparation marker mismatch")
    frozen.verify(tree, seal)
    files = validate(snapshot, args.source, args.raw, args.roster, args.roster_digest, args.snapshot_digest)
    attach(tree, args.source, files)
    frozen.verify(tree, seal)
    print("component candidate attached; release and remaining artifacts unverified")

if __name__ == "__main__":
    main()
