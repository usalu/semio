import base64
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

workspace = Path.cwd().resolve()
held = {"🏛️ShellHost", "🐚️Shell", "⌨️editor-input", "🌐️World3dHost"}
claims = {row["path"]: row for row in json.loads(sys.argv[1])}
request = json.dumps({"paths": list(claims)}, ensure_ascii=False)
command = ["repo", "fleet", "mesh", "call", "g1-server", "read", "--input=" + request, "--json"]
process = subprocess.run(command, capture_output=True, text=True, timeout=45)
if process.returncode:
    raise RuntimeError(f"Fleet read returned {process.returncode}")
start = next((i for i in range(len(process.stdout)) if process.stdout.startswith("{", i) and (i == 0 or process.stdout[i - 1] == "\n")), -1)
if start < 0:
    raise RuntimeError("No structured fleet result")
answer = json.JSONDecoder().raw_decode(process.stdout[start:])[0]
result = answer["result"]
if not answer.get("ok") or result["rest"] or {row["path"] for row in result["rows"]} != claims.keys():
    raise RuntimeError("The fleet response differs from the requested file set")


def verified_present(path: Path, data: bytes) -> None:
    if path.is_symlink() or not path.is_file() or path.read_bytes() != data:
        raise RuntimeError(f"Local file has different contents: {path.relative_to(workspace)}")


pending = []
for row in result["rows"]:
    name = row["path"]
    relative = Path(name)
    if relative.is_absolute() or ".." in relative.parts or relative.parts[0] not in {"🧰️framework", "🌎️hub"} or held.intersection(relative.parts):
        raise RuntimeError(f"Path outside the recovery scope: {name}")
    target = workspace / relative
    if target.suffix not in (".tsx", ".ts", ".json", ".rs", ".toml") or len(str(target)) > 256 or target.resolve() != target:
        raise RuntimeError(f"Unexpected destination: {name}")
    if any(parent.is_symlink() for parent in target.parents if parent != workspace):
        raise RuntimeError(f"Symbolic ancestor: {name}")
    data = base64.b64decode(row["base64"], validate=True)
    data.decode("utf-8")
    if b"\x00" in data or hashlib.sha256(data).hexdigest() != claims[name]["sha256"] or row["sha256"] != claims[name]["sha256"] or len(data) != claims[name]["bytes"] or row["bytes"] != len(data):
        raise RuntimeError(f"Hub content differs from its verified inventory: {name}")
    if target.exists() or target.is_symlink():
        verified_present(target, data)
    else:
        pending.append((target, data))

created = 0
for destination, data in pending:
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.parent.resolve() != destination.parent:
        raise RuntimeError(f"Destination ancestry changed: {destination.relative_to(workspace)}")
    try:
        fd = os.open(destination, os.O_WRONLY | os.O_CREAT | os.O_EXCL | getattr(os, "O_NOFOLLOW", 0), 0o644)
    except FileExistsError:
        verified_present(destination, data)
        continue
    with os.fdopen(fd, "wb") as file:
        file.write(data)
    verified_present(destination, data)
    created += 1
    print(destination.relative_to(workspace))
print(f"Verified {len(claims)} exact hub files and filled {created} missing paths.")
