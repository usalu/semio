import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time

launcher, artifacts, input_file = map(Path, sys.argv[1:4])
fixture = json.loads(input_file.read_text())

def index_entry(root, path):
    name = path.encode()
    entry = bytearray((62 + len(name) + 1 + 7) // 8 * 8)
    source = root / path
    data = source.read_bytes() if source.exists() else b"removed fixture"
    struct.pack_into(">I", entry, 24, 0o100644)
    struct.pack_into(">I", entry, 36, len(data))
    entry[40:60] = hashlib.sha1(f"blob {len(data)}\0".encode() + data).digest()
    struct.pack_into(">H", entry, 60, len(name))
    entry[62:62 + len(name)] = name
    return entry

with tempfile.TemporaryDirectory(prefix="indexed-py-", dir=artifacts) as temporary:
    root = Path(temporary)
    files = {**fixture["files"], fixture["ignored"]: "import irrelevant\n"}
    for path, text in files.items():
        target = root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
    git = root / ".git"
    (git / "objects").mkdir(parents=True)
    (git / "refs" / "heads").mkdir(parents=True)
    (git / "HEAD").write_text("ref: refs/heads/main\n")
    paths = sorted(fixture["indexed"])
    entries = b"DIRC" + struct.pack(">II", 2, len(paths)) + b"".join(index_entry(root,path) for path in paths)
    (git / "index").write_bytes(entries + hashlib.sha1(entries).digest())
    results = {}
    for name in ("native", "retained"):
        env = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1", GIT_OPTIONAL_LOCKS="0")
        if name == "retained":
            env["SEMIO_BUILD_WORKERS"] = "off"
        else:
            env.pop("SEMIO_BUILD_WORKERS", None)
        path = root / f"{name}.json"
        began = time.monotonic()
        outcome = subprocess.run([launcher,"units","plan","--for=python","--root",root,"--json","--file",path], env=env, capture_output=True, timeout=90)
        elapsed = time.monotonic() - began
        (artifacts / f"units-direct-python-{name}-timing.log").write_bytes(outcome.stderr)
        assert outcome.returncode == 0, outcome.stderr.decode()[-4000:]
        native = b"units.native-coordinator.served" in outcome.stderr
        assert native == (name == "native"), outcome.stderr.decode()[-4000:]
        results[name] = (outcome.stdout, path.read_bytes())
        print(name, f"{elapsed:.3f}s", hashlib.sha256(outcome.stdout).hexdigest())
    assert results["native"] == results["retained"]
