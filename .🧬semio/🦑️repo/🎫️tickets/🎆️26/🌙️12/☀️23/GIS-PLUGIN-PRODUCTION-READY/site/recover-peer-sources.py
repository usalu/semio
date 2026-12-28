"""🪞️ Restore missing source files only when independent authorized replicas agree."""
from argparse import ArgumentParser
from base64 import b64decode
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess

origins = ("g1-m02", "g1-m03", "g1-m08", "g1-m14", "g1-m16", "g1-m18", "g1-m21")
parser = ArgumentParser()
parser.add_argument("paths", nargs="+", type=Path)
parser.add_argument("--sha256", help="An independently verified digest for a single source path")
arguments = parser.parse_args()
paths = arguments.paths
expected = arguments.sha256
if expected and len(paths) != 1:
    parser.error("--sha256 requires exactly one source path")
root = Path.cwd()
if not paths or any(
    p.is_absolute() or ".." in p.parts or root not in (root / p).resolve().parents
    for p in paths
):
    raise SystemExit("Pass specific relative source paths in the checkout")

def read_replica(origin):
    """🔎️ Read source bytes through the documented signed fleet mesh verb."""
    try:
        result = subprocess.run(
            ["repo", "fleet", "mesh", "call", origin, "read",
             "--input=" + json.dumps({"paths": [p.as_posix() for p in paths]}, ensure_ascii=False),
             "--json"],
            check=True, capture_output=True, text=True, timeout=150,
        )
        message = next(json.loads(line) for line in result.stdout.splitlines() if line.startswith("{"))
        return origin, message["result"]["rows"]
    except (subprocess.SubprocessError, StopIteration, KeyError, ValueError):
        return origin, []

with ThreadPoolExecutor(max_workers=len(origins)) as queries:
    replies = list(queries.map(read_replica, origins))

for path in paths:
    copies = {}
    for origin, rows in replies:
        for row in rows:
            if row.get("path") != path.as_posix() or "base64" not in row:
                continue
            content = b64decode(row["base64"], validate=True)
            if len(content) != row["bytes"] or sha256(content).hexdigest() != row["sha256"]:
                raise SystemExit(f"Invalid source witness for {path} at {origin}")
            if expected is None or row["sha256"] == expected:
                copies[origin] = content
    if len(copies) < 2 or len(set(copies.values())) != 1:
        raise SystemExit(f"Need matching source bytes from multiple replicas: {path} ({', '.join(copies)})")
    content = next(iter(copies.values()))
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        with path.open("xb") as destination:
            destination.write(content)
    except FileExistsError:
        if path.is_symlink() or path.read_bytes() != content:
            raise SystemExit(f"Existing source differs from the verified replicas: {path}")
    print(f"{path}: {len(content)} bytes, SHA-256 {sha256(content).hexdigest()}, {', '.join(copies)}")
