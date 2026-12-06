"""🛰️ Verify native tool and task capabilities across public locale and root spellings."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

binary, root = (Path(arg).resolve(strict=True) for arg in sys.argv[1:3])
expected = sys.argv[3]
with binary.open("rb") as stream:
    assert hashlib.file_digest(stream, "sha256").hexdigest() == expected
corpus = json.loads(next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/⌨*cli/🧪*/🚪*public-process/mcp-port.json")).read_bytes())
wire = json.dumps({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"public-port","version":"1"}}}) + chr(10)
for vector in corpus["arguments"]:
    argv = [word.replace("{root}", str(root)) for word in vector]
    child = subprocess.run([binary, *argv], input=wire, text=True, capture_output=True, timeout=15,
                           cwd=root, env=dict(os.environ, SEMIO_LANGUAGE="en"))
    replies = [json.loads(line) for line in child.stdout.splitlines()]
    result = next((msg["result"] for msg in replies if msg.get("id") == 1), {})
    capabilities = set(result.get("capabilities", {}))
    missing = set(corpus["capabilities"]) - capabilities
    print(json.dumps({"argv":vector,"exit":child.returncode,"missing":sorted(missing)}), flush=True)
    if "--historical" in sys.argv[4:] and vector != ["mcp"]:
        assert child.returncode != 0 or missing, vector
    else:
        assert child.returncode == 0 and not missing, (vector, child.stderr)

if "--historical" not in sys.argv[4:]:
    for vector in corpus["invalidArguments"]:
        argv = [word.replace("{root}", str(root)) for word in vector]
        child = subprocess.run([binary, *argv], input=wire, text=True, capture_output=True, timeout=15, cwd=root)
        marker = "--repo" if "--repo" in vector else "Unknown language"
        assert child.returncode > 0 and not child.stdout and marker in child.stderr, (vector, child)
        print(json.dumps({"argv":vector,"exit":child.returncode,"rejected":marker}), flush=True)
