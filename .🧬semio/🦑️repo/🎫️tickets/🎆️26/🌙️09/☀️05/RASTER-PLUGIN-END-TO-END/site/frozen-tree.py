"""🌳 Prepare and check a source-only tree from one managed source cut."""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil

ROOTS = ("🧰️framework/🛍️products/💻️os/🔨️modules", "🧰️framework/🔨️modules", "🧰️framework/📦️packages", "✏️s/🧑‍💻dev/🎭️variants/🖨️raster", "✏️s/🧑‍💻dev/🚀️entry")
SKIP = {"node_modules", "target", "dist", ".cache", "🤖️generated"}

def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()

def roster(root):
    rows = {}
    for base in ROOTS:
        start = root / base
        if start.is_symlink():
            raise ValueError("symlink in interface source tree")
        if not start.exists():
            continue
        for folder, dirs, files in os.walk(start, followlinks=False):
            rel = Path(folder).relative_to(root).as_posix()
            dirs[:] = [d for d in dirs if d not in SKIP and not d.startswith("🧪") and not (rel + "/" + d).endswith("📤️distribution/release")]
            if any((Path(folder) / d).is_symlink() for d in dirs):
                raise ValueError("symlink in interface source tree")
            for name in files:
                path = Path(folder) / name
                if ".test." in name or path.suffix not in (".ts", ".tsx", ".json", ".css"):
                    continue
                if path.is_symlink():
                    raise ValueError("symlink in interface source tree")
                rows[path.relative_to(root).as_posix()] = sha(path)
    return rows

def aggregate(rows):
    ordered = sorted(rows, key=lambda x: x.encode("utf-16-be"))
    return hashlib.sha256("".join(f"{rows[p]} {p}\n" for p in ordered).encode()).hexdigest()

def attest(source, source_digest, count, interface_digest):
    source = source.resolve(strict=True)
    metadata = json.loads((source / ".snapshot.json").read_text())
    if metadata.get("digest") != source_digest or sha(source / ".snapshot.rows") != source_digest:
        raise ValueError("snapshot digest mismatch")
    rows = roster(source)
    if len(rows) != count or aggregate(rows) != interface_digest:
        raise ValueError("snapshot interface mismatch")
    return {"version": 1, "source": str(source), "sourceDigest": source_digest, "snapshotRowsDigest": sha(source / ".snapshot.rows"), "interfaceDigest": interface_digest, "interfaceCount": count, "rows": rows, "artifacts": "unattached"}

def verify(tree, seal):
    rows = roster(tree)
    if rows != seal["rows"] or len(rows) != seal["interfaceCount"] or aggregate(rows) != seal["interfaceDigest"]:
        raise ValueError("tree interface mismatch")

def prepare(source, tree, seal):
    source = source.resolve(strict=True)
    tree = tree.absolute()
    parent = tree.parent.resolve(strict=True)
    tree = parent / tree.name
    if source != Path(seal["source"]) or source == tree or source in tree.parents or tree in source.parents or tree.exists() or tree.is_symlink():
        raise ValueError("unsafe source or tree")
    if sha(source / ".snapshot.rows") != seal["snapshotRowsDigest"] or json.loads((source / ".snapshot.json").read_text()).get("digest") != seal["sourceDigest"]:
        raise ValueError("source custody changed")
    verify(source, seal)
    tree.mkdir(mode=0o700)
    with (source / ".snapshot.rows").open() as records:
        for line in records:
            fields = line.rstrip("\n").split("\t")
            if fields[0] != "f":
                continue
            relative = PurePosixPath(fields[1])
            if relative.is_absolute() or any(p in ("", ".", "..") for p in relative.parts):
                raise ValueError("unsafe snapshot path")
            if any(part in SKIP for part in relative.parts) or "📤️distribution/release" in relative.as_posix():
                continue
            origin = source.joinpath(*relative.parts)
            if origin.is_symlink() or not origin.is_file() or source not in origin.resolve().parents:
                raise ValueError("unsafe snapshot file")
            target = tree.joinpath(*relative.parts)
            target.parent.mkdir(parents=True, exist_ok=True)
            with origin.open("rb") as src, target.open("xb") as dst:
                shutil.copyfileobj(src, dst, 1024 * 1024)
            if sha(target) != fields[2]:
                raise ValueError("snapshot content mismatch: " + str(relative))
    verify(tree, seal)
    with (tree / ".frozen-tree.json").open("x") as marker:
        json.dump({"sourceDigest": seal["sourceDigest"], "interfaceDigest": seal["interfaceDigest"], "interfaceCount": seal["interfaceCount"]}, marker, sort_keys=True)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=("attest", "prepare", "verify"))
    parser.add_argument("--source", type=Path)
    parser.add_argument("--tree", type=Path)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--source-digest")
    parser.add_argument("--interface-digest")
    parser.add_argument("--count", type=int)
    args = parser.parse_args()
    if not all((args.source_digest, args.interface_digest, args.count)):
        parser.error("explicit source digest, interface digest and count required")
    if args.operation == "attest":
        if not args.source:
            parser.error("attest needs source")
        source = args.source.resolve(strict=True)
        manifest = args.manifest.parent.resolve(strict=True) / args.manifest.name
        if source == manifest or source in manifest.parents:
            parser.error("manifest must be outside source")
        seal = attest(args.source, args.source_digest, args.count, args.interface_digest)
        with args.manifest.open("x") as out:
            json.dump(seal, out, ensure_ascii=False, sort_keys=True)
    else:
        seal = json.loads(args.manifest.read_text())
        if seal.get("sourceDigest") != args.source_digest or seal.get("snapshotRowsDigest") != args.source_digest or seal.get("interfaceDigest") != args.interface_digest or seal.get("interfaceCount") != args.count or len(seal.get("rows", {})) != args.count or aggregate(seal["rows"]) != args.interface_digest or seal.get("artifacts") != "unattached":
            raise ValueError("manifest does not match explicit custody pins")
        if args.tree is None:
            parser.error("tree required")
        if args.operation == "prepare":
            if args.source is None:
                parser.error("source required")
            tree = args.tree.parent.resolve(strict=True) / args.tree.name
            workspace = Path.cwd().resolve()
            if workspace == tree or workspace in tree.parents:
                parser.error("tree must be outside the live workspace")
            prepare(args.source, args.tree, seal)
        else:
            verify(args.tree, seal)
    print(args.operation + " complete; artifacts unattached")

if __name__ == "__main__":
    main()
