"""🔏 Bind the expected release materials to the physically held checkout and its sealed inventory."""

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import subprocess
import sys
import tempfile


def sha(path):
    descriptor = os.open(path, os.O_RDONLY | getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0))
    with os.fdopen(descriptor, "rb") as stream:
        before = os.fstat(stream.fileno())
        if not stat.S_ISREG(before.st_mode):
            raise ValueError(f"Expected a regular release input: {path}")
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
        after = os.fstat(stream.fileno())
    fields = lambda value: (value.st_dev, value.st_ino, value.st_size, value.st_mtime_ns, value.st_ctime_ns)
    if fields(before) != fields(after) or fields(before) != fields(path.lstat()):
        raise ValueError(f"Changed physical release input: {path}")
    return digest


def selections(data, expected):
    sealed = {}
    for line in data.decode().split("\n"):
        if not line:
            continue
        kind, name, *facts = line.split("\t")
        if name not in expected:
            continue
        if name in sealed or kind != "f" or len(facts) != 2 or facts[1] not in {"x", "-"}:
            raise ValueError(f"Invalid selected release row: {name}")
        sealed[name] = facts[0]
    return sealed


def main():
    root, holder_file, forecast, output = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
    holder = json.loads(holder_file.read_bytes())
    digest = holder["source"]
    if not re.fullmatch(r"[a-f0-9]{64}", digest):
        raise ValueError("An exact held release digest is required")
    cut = root / ".cache/s" / digest[:12]
    identity = subprocess.check_output(["/bin/ps", "-p", str(holder["pid"]), "-o", "command="], text=True, timeout=10).strip()
    if "hold-qualifying-cut.ts" not in identity or not identity.endswith(f" {root} {digest[:12]}"):
        raise ValueError("The checkout holder is not the recorded Source owner")
    receipt = json.loads((cut/".snapshot.json").read_bytes())
    rows = (cut/".snapshot.rows").read_bytes()
    if cut.resolve(strict=True) != cut or receipt["digest"] != digest or receipt["origin"] != str(root) or hashlib.sha256(rows).hexdigest() != digest:
        raise ValueError("The physical release closure does not match the held checkout")
    materials = json.loads(forecast.read_bytes())
    if "Cargo.lock" not in materials or not all(re.fullmatch(r"[a-f0-9]{64}", digest) for digest in materials.values()):
        raise ValueError("A source-bound release material roster is required")
    actual = selections(rows, materials)
    mismatches = []
    for name, expected in materials.items():
        relative = PurePosixPath(name)
        if relative.is_absolute() or "." in relative.parts or ".." in relative.parts or name != relative.as_posix():
            raise ValueError(f"Invalid relative release material: {name}")
        member = cut.joinpath(*relative.parts)
        try:
            physical = sha(member) if member.resolve(strict=True) == member else None
        except FileNotFoundError:
            physical = None
        if physical != expected or actual.get(name) != expected:
            mismatches.append({"path": name, "expected": expected, "physical": physical, "inventory": actual.get(name)})
    if mismatches:
        print(json.dumps({"cut": str(cut), "mismatches": mismatches}, ensure_ascii=False))
        raise SystemExit(1)
    os.kill(holder["pid"], 0)
    result = output / (cut.name + "-cross-source-materials.json")
    fd, temporary = tempfile.mkstemp(dir=output, prefix=".cross-source-")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as out:
            json.dump({"cut": str(cut), "receipt": receipt, "materials": materials}, out, ensure_ascii=False)
            out.write("\n")
        os.replace(temporary, result)
    finally:
        Path(temporary).unlink(missing_ok=True)
    print(json.dumps({"cut": str(cut), "source": digest, "materials": len(materials), "normalizedSeal": str(result)}))


if __name__ == "__main__":
    main()
