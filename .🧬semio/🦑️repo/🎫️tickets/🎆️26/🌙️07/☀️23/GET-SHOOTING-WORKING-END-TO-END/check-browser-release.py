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

def main():
    products = Path(sys.argv[1])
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
    assert descriptor_equal(descriptor(member(browser, "🔣️.json")), descriptor(member(model, "🔣️.json")))
    assert bytes_receipt.read_bytes() == bytes_text, "Browser receipt changed during independent verification"
    assert document(models / "head.json") == head, "Component model changed during independent verification"
    print(json.dumps({"generation": head["generation"], "files": len(names), "bytes": total, "wasmOptimizedBytes": (browser / "semio_hub_shooting_component.core.wasm").stat().st_size, "browserReceiptSha256": digest(bytes_receipt), "sourceTreeDigest": provenance["sourceTreeDigest"]}, ensure_ascii=False))

if __name__ == "__main__":
    main()
