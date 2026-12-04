"""📥️ Stage an attested physical module fixture outside a stalled checkout."""

import argparse
import hashlib
import json
import os
import re
import tempfile
from pathlib import Path


MODULE = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*)?|\brequire\(\s*|\bnew URL\(\s*)["']([^"'\\\r\n]+)["']""")
DATA = re.compile(r"""["'\x60](\.{1,2}/[^"'\x60$\\\r\n]+\.json)["'\x60]""")


def digest(source):
    return hashlib.sha256(source).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("volume", type=Path)
    parser.add_argument("packages", type=Path)
    parser.add_argument("entries", nargs="+")
    parser.add_argument("--support", type=Path)
    parser.add_argument("--support-file", action="append", default=[])
    parser.add_argument("--fixture", action="append", default=[])
    parser.add_argument("--existing", type=Path)
    args = parser.parse_args()
    source = args.source.resolve(strict=True)
    volume = args.volume.resolve(strict=True)
    packages = args.packages.resolve(strict=True)
    stage = args.existing.resolve(strict=True) if args.existing else Path(tempfile.mkdtemp(prefix="rp-", dir=volume))
    if stage.parent != volume or not stage.name.startswith("rp-"):
        raise ValueError("Exact private stage root required")
    receipt_path = source / ".snapshot.json"
    receipt = json.loads(receipt_path.read_bytes()) if receipt_path.is_file() else None
    expected = None
    if receipt is not None:
        rows = (source / ".snapshot.rows").read_bytes()
        if digest(rows) != receipt["digest"]:
            raise ValueError("Selected Source receipt does not match its inventory")
        expected = {}
        for line in rows.decode().splitlines():
            kind, name, sha256, *_ = line.split("\t")
            if kind == "f":
                expected[name] = sha256

    witness_path = stage / ".proof-source.json"
    previous = json.loads(witness_path.read_bytes()) if args.existing else {}
    source_digest = receipt["digest"] if receipt else None
    if previous and (previous["root"] != str(stage) or previous["source"] != str(source) or previous["sourceDigest"] != source_digest):
        raise ValueError("Prior fixture is bound to another source")
    queue = list(args.entries)
    result = previous.get("files", {})
    unavailable = set(previous.get("unresolved", ()))
    external = set(previous.get("external", ()))
    links = set(previous.get("localPackages", ()))
    size = previous.get("bytes", 0)

    def stage_file(name, raw, expected_digest=None):
        nonlocal size
        path = (stage / name).resolve()
        if not path.is_relative_to(stage) or len(str(path)) > 256:
            raise ValueError(f"Outside the finite fixture path: {name}")
        witness = digest(raw)
        if expected_digest is not None and witness != expected_digest:
            raise ValueError(f"Source bytes changed: {name}")
        if name in result and result[name] == witness:
            if digest(path.read_bytes()) != witness:
                raise OSError("Staged source changed")
            return
        size += len(raw) - (path.stat().st_size if name in result else 0)
        if size > 200 * 1024 * 1024 or len(result) > 10_000:
            raise ValueError("Physical proof exceeds its source budget")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        if digest(path.read_bytes()) != witness:
            raise OSError("Fixture copy differs")
        result[name] = witness

    def append(candidate):
        candidate = Path(os.path.normpath(candidate))
        if candidate.is_absolute() or not candidate.parts or candidate.parts[0] == "..":
            return
        for path in (candidate, candidate.with_suffix(".ts"), candidate / "index.ts"):
            if (source / path).is_file() and not (source / path).is_symlink():
                queue.append(path.as_posix())
                return
        unavailable.add(candidate.as_posix())

    def package(name):
        package_name = "/".join(name.split("/")[:2])
        if package_name in links:
            return
        base = packages / package_name
        if not base.is_symlink() or not base.resolve().is_relative_to(packages.parent):
            external.add(package_name)
            return
        owner = base.resolve().relative_to(packages.parent)
        file = source / owner / "package.json"
        if not file.is_file():
            unavailable.add((owner / "package.json").as_posix())
            return
        links.add(package_name)
        queue.append((owner / "package.json").as_posix())
        package_link = stage / "node_modules" / package_name
        package_link.parent.mkdir(parents=True, exist_ok=True)
        package_link.symlink_to(stage / owner, target_is_directory=True)

        def exports(value):
            if isinstance(value, dict):
                for child in value.values():
                    exports(child)
            elif isinstance(value, list):
                for child in value:
                    exports(child)
            elif isinstance(value, str) and value.startswith("./") and "*" not in value:
                append(owner / value)

        data = json.loads(file.read_bytes())
        exports(data.get("exports"))
        for key in ("main", "module"):
            if isinstance(data.get(key), str):
                append(owner / data[key])

    def scan(name, raw):
        if Path(name).suffix not in {".ts", ".mts", ".tsx", ".js", ".mjs", ".cjs"}:
            return
        text = raw.decode()
        relative = Path(name).parent
        for item in MODULE.findall(text):
            if item.startswith(("./", "../")):
                append(relative / item)
            elif item.startswith("semio-root:"):
                append(Path(item.removeprefix("semio-root:")))
            elif item.startswith("@semio-tech/"):
                package(item)
            elif ":" not in item and not item.startswith("/"):
                external.add("/".join(item.split("/")[:2]) if item.startswith("@") else item.split("/")[0])
        for item in DATA.findall(text):
            append(relative / item)

    for path in args.fixture:
        name, origin = path.split("=", 1)
        stage_file(name, Path(origin).read_bytes())
    for name in args.support_file:
        if not args.support:
            raise ValueError("Support file root required")
        raw = (args.support / name).read_bytes()
        stage_file(name, raw)
        scan(name, raw)
    while queue:
        name = queue.pop()
        if name in result:
            continue
        path = (source / name).resolve(strict=True)
        if not path.is_relative_to(source) or path.relative_to(source).as_posix() != name:
            raise ValueError(f"Physical source file required: {name}")
        raw = path.read_bytes()
        stage_file(name, raw, expected[name] if expected is not None else None)
        unavailable.discard(name)
        scan(name, raw)

    witness = {
        "root": str(stage), "source": str(source), "sourceDigest": source_digest,
        "files": result, "bytes": size, "unresolved": sorted(unavailable), "external": sorted(external),
        "support": sorted({*previous.get("support", ()), *args.support_file}), "localPackages": sorted(links),
    }
    witness_path.write_text(json.dumps(witness, ensure_ascii=False))
    print(json.dumps({key: value for key, value in witness.items() if key != "files"}, ensure_ascii=False))


if __name__ == "__main__":
    main()
