"""🦀 Qualify the overlapping Cargo test through a source-attested public frontend."""
from pathlib import Path
import json
import os
import subprocess
import sys
import time

from release_subject import identify

binary, capture, reference = map(Path, sys.argv[1:])
ticket = Path(__file__).resolve().parent
routes = ticket / "🗑️generated/routes"
root = Path.cwd()
subject = identify(binary)
seal = json.loads(capture.read_bytes())
assert subject["sourceDigest"] == seal["rowsSha256"]
expected = json.loads(reference.read_bytes())
file = expected["files"][0]["file"]
assert expected["files"][0]["mode"] == "cargo"
sealed = Path(seal.get("physicalSource", str(root / ".cache/s" / seal["cut"])))
assert json.loads((sealed / ".snapshot.json").read_bytes())["digest"] == subject["sourceDigest"]
for name, checkout, locale in (("sealed", sealed, "en"), ("sealed", sealed, "de"), ("live", root, "en"), ("live", root, "de")):
    started = time.monotonic()
    result = subprocess.run([binary, "--repo", checkout, "--lang="+locale, "test-file", "--dry-run", "--json", "--", file],
        cwd=checkout, env={**os.environ, "SEMIO_REPO_PROFILE": "1", "SEMIO_TOOL_REPO": str(binary)},
        capture_output=True, timeout=140)
    prefix = f"{seal['cut']}-overlap-{name}-{locale}"
    (routes / (prefix+".json")).write_bytes(result.stdout)
    (routes / (prefix+".log")).write_bytes(result.stderr)
    assert result.returncode == 0 and b"cli.native.served" in result.stderr, (locale, result.stderr[-1400:])
    assert json.loads(result.stdout) == expected, locale
    print(json.dumps(dict(checkout=name, locale=locale, seconds=round(time.monotonic()-started, 3), subject=subject)), flush=True)
