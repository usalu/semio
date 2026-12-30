import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import sys
from decimal import Decimal

def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()

def document(path):
    return json.loads(path.read_bytes())

def unique_object(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("Duplicate descriptor field")
    return result

def descriptor_equal(a, b):
    if type(a) is not type(b):
        return False
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(descriptor_equal(a[key], b[key]) for key in a)
    if isinstance(a, list):
        return len(a) == len(b) and all(descriptor_equal(left, right) for left, right in zip(a, b))
    return a == b

def descriptor(path):
    return json.loads(path.read_bytes(), parse_float=Decimal, parse_int=Decimal, object_pairs_hook=unique_object)

def member(root, name):
    key = PurePosixPath(name)
    if key.is_absolute() or ".." in key.parts or key.as_posix() != name:
        raise ValueError(f"Unmanaged artifact path {name}")
    file = root.joinpath(*key.parts)
    if not file.resolve().is_relative_to(root.resolve()) or file.is_symlink() or not file.is_file():
        raise ValueError(f"Expected a physical artifact file {name}")
    return file

def verify_live_product_sources(root, rows):
    """🔏️ Checks the occupied and absent source paths in the two Shooting source trees."""
    scopes = ("✏️s/🔌️plugins/🎥️shooting/", "🌎️hub/🧩️compositions/🎥️shooting/")
    root = root.resolve(strict=True)
    found_scopes = set()
    seen = set()
    for name, expected in rows:
        scope = next((prefix for prefix in scopes if name.startswith(prefix)), None)
        if scope is None:
            continue
        if name in seen:
            raise ValueError(f"Shooting provenance contains a duplicate source row: {name}")
        seen.add(name)
        key = PurePosixPath(name)
        if ".." in key.parts or key.as_posix() != name:
            raise ValueError(f"Unmanaged Shooting source path: {name}")
        path = root.joinpath(*key.parts)
        if path.resolve() != path or (path.exists() and not path.is_file()):
            raise ValueError(f"Expected a physical Shooting source path: {name}")
        actual = digest(path) if path.is_file() else None
        if actual != expected:
            raise ValueError(f"The native component does not match the live Shooting source: {name}")
        if expected is not None:
            found_scopes.add(scope)
    if found_scopes != set(scopes):
        raise ValueError("Shooting provenance is missing source tree evidence")
    return len(seen)


def main():
    parser = argparse.ArgumentParser(description="Check the managed Shooting browser component.")
    parser.add_argument("products", type=Path)
    parser.add_argument("--copy-icon")
    parser.add_argument("--source-root", type=Path)
    parser.add_argument("--live-product-source-root", type=Path)
    parser.add_argument("--source-pin", nargs=2, action="append", default=[], metavar=("PATH", "SHA256"))
    options = parser.parse_args()
    products = options.products
    release = products / "browser/release"
    models = release / "component-models/b84891a5a8031bba4c6fd7d9"
    head = document(models / "head.json")
    model = models / head["generation"]
    modules = release / "modules"
    browser = modules / "🎥️shooting"
    bytes_receipt = modules / ".r/🎥️shooting/receipt.json"
    bytes_text = bytes_receipt.read_bytes()
    bytes_index = json.loads(bytes_text)
    provenance = document(browser / "🧾️receipt.json")
    transpile = document(browser / "🧾️transpile.json")
    names = {row["path"] for row in bytes_index["files"]}
    assert len(names) == len(bytes_index["files"])
    total = 0
    for row in bytes_index["files"]:
        file = member(browser, row["path"])
        assert file.stat().st_size == row["bytes"], file
        assert digest(file) == row["sha256"], file
        total += row["bytes"]
    for key in ("sourceTreeDigest", "provenanceSha256"):
        assert bytes_index["identity"][key] == provenance[key]
    assert transpile["rawComponentSha256"] == provenance["wasmSha256"]
    assert transpile["componentReceiptSha256"] == digest(browser / "🧾️receipt.json")
    assert bytes_index["identity"]["profile"] == provenance["profile"] == transpile["profile"] == "release"
    assert transpile["optimization"] == "applied"
    for filename in ("🧾️receipt.json", "🧾️sources.json", "🛂️.descriptor.semio"):
        assert digest(member(browser, filename)) == digest(member(model, filename)), filename
    browser_descriptor = descriptor(member(browser, "🔣️.json"))
    assert descriptor_equal(browser_descriptor, descriptor(member(model, "🔣️.json")))
    if options.copy_icon:
        icons = [
            command.get("iconId")
            for app in browser_descriptor["manifest"]["apps"]
            for command in app["commands"]
            if command.get("id") == "copyActiveShot"
        ]
        assert icons == [options.copy_icon], f"Unexpected Copy Drawing icon: {icons}"
    pins = list(options.source_pin)
    if options.source_root:
        relative = "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs"
        pins.append((relative, digest(options.source_root / relative)))
    live_sources = None
    if pins or options.live_product_source_root:
        sources = document(member(browser, "🧾️sources.json"))
        for relative, expected in pins:
            matches = [sha256 for path, sha256 in sources["rows"] if path == relative]
            assert matches == [expected], f"Provenance does not identify the accepted source: {relative}"
        assert sources["sourceTreeDigest"] == provenance["sourceTreeDigest"]
        if options.live_product_source_root:
            live_sources = verify_live_product_sources(options.live_product_source_root, sources["rows"])
    assert bytes_receipt.read_bytes() == bytes_text, "Browser receipt changed during independent verification"
    assert document(models / "head.json") == head, "Component model changed during independent verification"
    print(json.dumps({"generation": head["generation"], "files": len(names), "bytes": total, "wasmOptimizedBytes": (browser / "semio_hub_shooting_component.core.wasm").stat().st_size, "browserReceiptSha256": digest(bytes_receipt), "sourceTreeDigest": provenance["sourceTreeDigest"], "liveProductSourceRows": live_sources}, ensure_ascii=False))

if __name__ == "__main__":
    main()
