"""🔎️ Verify a private native CAD Pages stage, its receipt, and its materialized core bytes."""

import argparse
import hashlib
import json
import re
import unicodedata
import zlib
from pathlib import Path, PurePosixPath
from urllib.parse import unquote


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def portable(path):
    parts = PurePosixPath(path).parts
    reserved = re.compile(r"(?:CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?", re.I)
    return (
        parts
        and not PurePosixPath(path).is_absolute()
        and "/".join(parts) == path
        and ".." not in parts
        and unicodedata.normalize("NFC", path) == path
        and not any(ord(char) < 32 or char in '<>:"\\|?*' for char in path)
        and all(part == part.strip() and not part.endswith(".") and not reserved.fullmatch(part) for part in parts)
        and len(path.encode("utf-16-le")) <= 512
        and all(len(part.encode("utf-8")) <= 255 for part in parts)
    )


def verify_core(root, prefix, rows, core, path, source):
    require(path not in rows and core["type"] == "application/wasm" and not core.get("encoding"), f"Expected a compressed split Wasm core {path}")
    require(core["parts"], f"No split core parts for {path}")
    decoder = zlib.decompressobj(wbits=31)
    whole_hash = hashlib.sha256()
    seen = set()
    size = 0
    header = b""
    for part in core["parts"]:
        path = unquote(part["path"]).lstrip("/")
        match = re.fullmatch(re.escape(prefix) + r"semio-parts/([0-9a-f]{64})\.gzpart", path)
        require(match and path in rows and path not in seen, f"Unexpected split part {path}")
        seen.add(path)
        require(rows[path]["sha256"] == match[1] and rows[path]["bytes"] == part["bytes"], f"Split part differs from receipt {path}")
        with (root / path).open("rb") as stream:
            while compressed := stream.read(65536):
                while compressed:
                    chunk = decoder.decompress(compressed, 1048576)
                    compressed = decoder.unconsumed_tail
                    header = (header + chunk[:8])[:8]
                    whole_hash.update(chunk)
                    size += len(chunk)
                    require(size <= core["bytes"] and not decoder.unused_data, "Unexpected data after the Wasm core")
    require(decoder.eof and header == b"\x00asm\x01\x00\x00\x00", "Incomplete or invalid Wasm core")
    require(size == core["bytes"] and whole_hash.hexdigest() == core["sha256"], "Wasm core differs from browser manifest")
    if source:
        require(source.is_file() and source.stat().st_size == size and digest(source) == core["sha256"], f"Wasm core differs from materialized guest {source.name}")
    return {"bytes": size, "sha256": whole_hash.hexdigest(), "parts": len(seen)}


def verify(root, source, modules=None, require_extensions=False):
    receipt = json.loads((root / ".static-site.json").read_bytes())
    site = json.loads((root / "semio-site.json").read_bytes())
    release = receipt["release"]
    require(receipt["version"] == site["version"] == 1 and receipt["host"] == "cad.semio-tech.com", "Unexpected native site receipt")
    require(re.fullmatch(r"[0-9a-f]{12}", release) and site["release"] == release, "Native manifests select different releases")
    require(site["documentStorage"] == "application", "CAD workspace storage must be application-scoped")
    prefix = f"r/{release}/"
    rows = {row["path"]: row for row in receipt["files"]}
    require(len(rows) == len(receipt["files"]), "Duplicate native receipt path")
    require({"index.html", "404.html", ".nojekyll", "semio-site.json"} <= rows.keys(), "Missing required site files")
    require((root / "CNAME").read_text().strip() == receipt["host"], "Wrong Pages host")

    actual = set()
    folded = set()
    for path in root.rglob("*"):
        relative = path.relative_to(root).as_posix()
        if relative == ".git" or relative.startswith(".git/"):
            continue
        require(portable(relative), f"Nonportable Pages path {relative}")
        require(relative.casefold() not in folded, f"Case collision {relative}")
        folded.add(relative.casefold())
        require(not path.is_symlink() and (path.is_dir() or path.is_file()), f"Unexpected file kind {relative}")
        if path.is_file():
            actual.add(relative)
    require(actual == rows.keys() | {".static-site.json", "CNAME"}, "Private stage files differ from native receipt")

    total = 0
    for relative, row in rows.items():
        path = root / relative
        require(path.stat().st_size == row["bytes"] and digest(path) == row["sha256"], f"Receipt mismatch {relative}")
        total += row["bytes"]
    index = (root / "index.html").read_text(encoding="utf-8")
    require(set(re.findall(r"/r/([0-9a-f]{12})/", index)) == {release}, "Landing page selects a different release")
    require(site["entries"] and all(entry.startswith("/" + prefix) and unquote(entry[1:]) in rows for entry in site["entries"]), "Missing release entry")
    components = json.loads(Path(__file__).with_name("cad-release-components.json").read_text(encoding="utf-8"))
    cores = {}
    for plugin, component in components.items():
        extension = "extends" in component
        if extension and not (modules or require_extensions):
            continue
        directory = component["directory"]
        filename = component["package"].replace("-", "_") + ".core.wasm"
        module_root = "🧩️extension-modules" if extension else "🔌️plugin-modules"
        expected = f"/{prefix}{module_root}/{directory}/{filename}"
        matches = [file for file in site["files"] if unquote(file["path"]).endswith("/" + filename)]
        require(len(matches) == 1 and unquote(matches[0]["path"]) == expected, f"Expected one split core at {expected}")
        if extension:
            require(matches[0].get("load") == "on-demand", f"Extension core must load on demand {plugin}")
        materialized = modules / directory / filename if modules else source
        cores[plugin] = verify_core(root, prefix, rows, matches[0], expected[1:], materialized)
    return {
        "release": release,
        "files": len(rows),
        "bytes": total,
        "indexSha256": rows["index.html"]["sha256"],
        "browserManifestSha256": rows["semio-site.json"]["sha256"],
        "core": cores.pop("cad"),
        "extensions": cores,
    }


def verify_install(stage, checkout, baseline_path, deployed_release=None):
    checkout = checkout.resolve()
    candidate = json.loads((stage / ".static-site.json").read_bytes())
    installed = json.loads((checkout / ".static-site.json").read_bytes())
    baseline = json.loads(baseline_path.read_bytes())
    require(candidate["version"] == installed["version"] == baseline["version"] == 1, "Unexpected receipt version")
    require(candidate["host"] == installed["host"] == baseline["host"], "Installed receipt names a different host")
    require((checkout / "CNAME").read_text().strip() == installed["host"], "Wrong installed Pages host")
    deployed = deployed_release or baseline.get("deployedRelease")
    require(installed["release"] == candidate["release"] and installed.get("deployedRelease") == deployed, "Installed release identity differs")
    if deployed:
        require(re.fullmatch(r"[0-9a-f]{12}", deployed) and any(row["path"].startswith(f"r/{deployed}/") for row in baseline["files"]), "Deployed release is absent from the baseline receipt")
    releases = {release for release in (baseline.get("release"), deployed) if release}
    prefixes = ("cad-assets/", *(f"r/{release}/" for release in releases))
    retained = {row["path"]: row for row in baseline["files"] if row["path"].startswith(prefixes)}
    current = {row["path"]: row for row in candidate["files"]}
    require(all(retained[path] == current[path] for path in retained.keys() & current.keys()), "A candidate stable URL changes retained bytes")
    expected = retained | current
    rows = {row["path"]: row for row in installed["files"]}
    require(len(rows) == len(installed["files"]) and rows == expected, "Installed file roster differs from qualification and retention receipts")
    for relative, row in expected.items():
        require(portable(relative), f"Nonportable receipt path {relative}")
        path = checkout / relative
        require(path.resolve() == path and path.is_file(), f"Unexpected installed file kind {relative}")
        require(path.stat().st_size == row["bytes"] and digest(path) == row["sha256"], f"Installed file differs {relative}")
    return {"files": len(rows), "retainedFiles": len(retained), "deployedRelease": deployed, "receiptSha256": digest(checkout / ".static-site.json")}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    materialized = parser.add_mutually_exclusive_group()
    materialized.add_argument("--core", type=Path)
    materialized.add_argument("--modules", type=Path)
    parser.add_argument("--require-extensions", action="store_true")
    parser.add_argument("--installed", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--deployed-release")
    args = parser.parse_args()
    if bool(args.installed) != bool(args.baseline):
        parser.error("--installed and --baseline must be supplied together")
    if args.deployed_release and not args.installed:
        parser.error("--deployed-release requires --installed and --baseline")
    if args.core and args.require_extensions:
        parser.error("--require-extensions can be used with --modules or without a materialized input")
    proof = verify(args.stage, args.core, args.modules, args.require_extensions)
    if args.installed:
        proof["installed"] = verify_install(args.stage, args.installed, args.baseline, args.deployed_release)
    print(json.dumps(proof, sort_keys=True))
