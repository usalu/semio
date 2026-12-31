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


def core_observation(value):
    require(type(value.get("bytes")) is int and value["bytes"] >= 8, "Invalid core length")
    require(re.fullmatch(r"[0-9a-f]{64}", value.get("sha256", "")), "Invalid core digest")
    return value["bytes"], value["sha256"]


def split_core_paths(prefix, rows, core, path, load, encoded):
    require(path not in rows and core["parts"], f"Expected a split core {path}")
    if encoded:
        require(core["type"] == "application/octet-stream" and core.get("encoding") == "identity",
                f"Expected an encoded split core {path}")
    else:
        require(core["type"] == "application/wasm" and not core.get("encoding"),
                f"Expected a legacy split Wasm core {path}")
    actual_load = core.get("load", "startup" if not encoded else None)
    require(actual_load == load, f"Expected {load} core {path}")
    seen = set()
    for part in core["parts"]:
        name = unquote(part["path"])
        match = re.fullmatch("/" + re.escape(prefix) + r"semio-parts/([0-9a-f]{64})\.gzpart", name)
        require(match and name[1:] in rows and name not in seen, f"Unexpected split part {name}")
        seen.add(name)
        row = rows[name[1:]]
        require(row["sha256"] == match[1] and row["bytes"] == part["bytes"] > 0,
                f"Split part differs from receipt {name}")
        yield name[1:]


def verify_core(root, paths, raw, encoded=None, source=None):
    raw_bytes, raw_digest = core_observation(raw)
    decoder = zlib.decompressobj(wbits=31)
    raw_hash = hashlib.sha256()
    encoded_hash = hashlib.sha256() if encoded is not None else None
    size = encoded_size = 0
    header = b""
    for path in paths:
        with (root / path).open("rb") as stream:
            while compressed := stream.read(65536):
                if encoded_hash is not None:
                    encoded_hash.update(compressed)
                    encoded_size += len(compressed)
                while compressed:
                    chunk = decoder.decompress(compressed, 1048576)
                    compressed = decoder.unconsumed_tail
                    header = (header + chunk[:8])[:8]
                    raw_hash.update(chunk)
                    size += len(chunk)
                    require(size <= raw_bytes and not decoder.unused_data, "Unexpected data after the Wasm core")
    require(decoder.eof and header == b"\x00asm\x01\x00\x00\x00", "Incomplete or invalid Wasm core")
    require((size, raw_hash.hexdigest()) == (raw_bytes, raw_digest), "Wasm core differs from recorded raw bytes")
    if encoded_hash is not None:
        require((encoded_size, encoded_hash.hexdigest()) == core_observation(encoded),
                "Encoded core differs from its manifest")
    if source:
        require(source.is_file() and source.stat().st_size == size and digest(source) == raw_digest,
                f"Wasm core differs from materialized guest {source.name}")
    return {"bytes": size, "sha256": raw_digest, "parts": len(paths)}


def release_core_observations(root, rows, directory, plugin, package_id, base):
    component_path = f"{directory}/🧾️receipt.json"
    transpile_path = f"{directory}/🧾️transpile.json"
    require({component_path, transpile_path} <= rows.keys(), f"Missing release core provenance {plugin}")
    component = json.loads((root / component_path).read_bytes())
    proof = json.loads((root / transpile_path).read_bytes())
    require((component.get("schema"), component.get("pluginId"), component.get("packageId"), component.get("profile"))
            == ("semio.plugin.component-receipt/v1", plugin, package_id, "release"),
            f"Wrong component receipt {plugin}")
    require(proof.get("version") == 1 and proof.get("profile") == "release"
            and proof.get("componentReceiptSha256") == rows[component_path]["sha256"]
            and re.fullmatch(r"[0-9a-f]{64}", component.get("wasmSha256", ""))
            and proof.get("rawComponentSha256") == component["wasmSha256"],
            f"Transpile evidence differs from its release component {plugin}")
    transpile = proof["transpile"]
    require(transpile["key"]["tools"]["base"] == base, f"Wrong transpile package {plugin}")
    pattern = re.compile(re.escape(base) + r"\.core[0-9]*\.wasm")
    selected = {}
    for row in transpile["files"]:
        if pattern.fullmatch(row["path"]):
            require(row["path"] not in selected, f"Duplicate transpile core {plugin}")
            core_observation(row)
            selected[row["path"]] = row
    require(f"{base}.core.wasm" in selected, f"Missing primary transpile core {plugin}")

    optimized = {}
    for row in proof["optimized"]:
        name, observation = row["core"], row["observation"]
        require(name in selected and name not in optimized and len(observation["files"]) == 1
                and observation["files"][0]["path"] == "core.wasm"
                and observation["key"]["inputs"]["core"] == selected[name]["sha256"],
                f"Wrong optimized core {plugin}")
        optimized[name] = observation["files"][0]
        core_observation(optimized[name])
    require((proof["optimization"] == "applied" and optimized.keys() == selected.keys())
            or (proof["optimization"] == "omitted" and not optimized),
            f"Wrong optimization coverage {plugin}")
    return optimized or selected


def verify_component_cores(root, prefix, rows, manifest, plugin, component, source, modules):
    extension = "extends" in component
    load = "on-demand" if extension else "startup"
    module_root = "🧩️extension-modules" if extension else "🔌️plugin-modules"
    directory = f"{prefix}{module_root}/{component['directory']}"
    base = component["package"].replace("-", "_")
    primary = f"{base}.core.wasm"
    expected = f"{directory}/{primary}"
    pattern = re.compile(re.escape(base) + r"\.core[0-9]*\.wasm(?:\.gz\.bin)?")
    routes = {route for route in rows.keys() | manifest.keys() if pattern.fullmatch(route.rsplit("/", 1)[-1])}
    materialized = modules / component["directory"] if modules else None

    if expected in manifest:
        require({route for route in routes if route.endswith("/" + primary)} == {expected}
                and not any(route.endswith(".gz.bin") for route in routes), f"Ambiguous core routes {plugin}")
        raw = manifest[expected]
        paths = list(split_core_paths(prefix, rows, raw, expected, load, False))
        return verify_core(root, paths, raw, source=materialized / primary if materialized else source)

    require(expected + ".gz.bin" in routes, f"Missing primary core route {plugin}")
    selected = release_core_observations(root, rows, directory, plugin, component["packageId"], base)
    required = {f"{directory}/{name}.gz.bin" for name in selected}
    require(routes == required, f"Unexpected release core routes {plugin}")
    evidence = {}
    for name, raw in selected.items():
        path = f"{directory}/{name}.gz.bin"
        if path in manifest:
            encoded = manifest[path]
            paths = list(split_core_paths(prefix, rows, encoded, path, load, True))
        else:
            require(load == "startup", f"Extension core must load on demand {plugin}")
            encoded = rows[path]
            paths = [path]
        exact_source = materialized / name if materialized else source if name == primary else None
        evidence[name] = verify_core(root, paths, raw, encoded, exact_source)
        if path not in manifest:
            evidence[name]["parts"] = 0
    return evidence[primary]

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
    manifest = {}
    for row in site["files"]:
        route = unquote(row["path"])
        require(route.startswith("/") and portable(route[1:]) and route[1:] not in manifest,
                f"Unexpected or duplicate core manifest route {route}")
        manifest[route[1:]] = row
    cores = {}
    for plugin, component in components.items():
        if "extends" not in component or modules or require_extensions:
            cores[plugin] = verify_component_cores(root, prefix, rows, manifest, plugin, component, source, modules)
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
