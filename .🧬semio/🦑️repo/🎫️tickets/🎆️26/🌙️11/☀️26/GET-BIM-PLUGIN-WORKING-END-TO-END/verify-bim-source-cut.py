import hashlib
import json
import re
import sys
from pathlib import Path, PurePosixPath

HEX = re.compile(r"[0-9a-f]{64}")


def verify_snapshot(workspace, root, digest, pins):
    protocol_path = workspace / "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json"
    protocol = json.loads(protocol_path.read_bytes())["definitions"]["Protocol"]["const"]
    receipt = json.loads((root / protocol["receiptName"]).read_bytes())
    if not HEX.fullmatch(digest) or receipt["digest"] != digest or root.name != digest[:protocol["idCharacters"]]:
        raise ValueError("The root and receipt must identify the requested source digest")
    if Path(receipt["origin"]).resolve() != workspace or receipt["version"] != protocol["version"]:
        raise ValueError("The receipt has a different origin or protocol")

    expected = {}
    for name, value in pins:
        path = PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts or path.as_posix() != name or name in expected or not HEX.fullmatch(value):
            raise ValueError(f"Invalid source pin: {name}")
        expected[name] = value

    rows_digest = hashlib.sha256()
    observed = {}
    counts = {b"f": 0, b"l": 0}
    with (root / protocol["rowsName"]).open("rb") as rows:
        for raw in rows:
            rows_digest.update(raw)
            record, name, value, *_ = raw.rstrip(b"\n").split(b"\t")
            counts[record] += 1
            name = name.decode()
            if name in expected:
                if record != b"f" or name in observed:
                    raise ValueError(f"Source pin has no unique file row: {name}")
                observed[name] = value.decode()
    if rows_digest.hexdigest() != digest or counts != {b"f": receipt["files"], b"l": receipt["links"]}:
        raise ValueError("The source rows do not match the digest and counts of the receipt")

    for name, value in expected.items():
        path = root / name
        if observed.get(name) != value or not path.is_file() or path.is_symlink() or not path.resolve().is_relative_to(root):
            raise ValueError(f"Source pin drift in receipt rows: {name}")
        with path.open("rb") as source:
            if hashlib.file_digest(source, "sha256").hexdigest() != value:
                raise ValueError(f"Source pin drift in held file: {name}")
    return {"root": str(root), "digest": digest, "files": counts[b"f"], "links": counts[b"l"], "pins": len(expected)}


if __name__ == "__main__":
    root, digest, pin_file = sys.argv[1:]
    try:
        result = verify_snapshot(Path.cwd().resolve(), Path(root).resolve(), digest, json.loads(Path(pin_file).read_bytes()))
    except (OSError, ValueError, KeyError) as error:
        raise SystemExit(str(error)) from error
    print(json.dumps(result, ensure_ascii=False))
