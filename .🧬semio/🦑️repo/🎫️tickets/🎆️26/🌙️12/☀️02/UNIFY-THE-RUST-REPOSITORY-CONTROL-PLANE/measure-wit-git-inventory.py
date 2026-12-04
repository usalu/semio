"""🧪 Measure the real read-only Git unit inventory by classification phase."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

root = Path.cwd()
artifacts = Path(sys.argv[1])
artifacts.mkdir(parents=True, exist_ok=True)
variants = {
    "tracked": ["-c"],
    "deleted": ["-d"],
    "untracked": ["-o", "--exclude-standard"],
    "untracked-directories": ["-o", "--directory", "--exclude-standard"],
    "combined": ["-c", "-o", "-d", "--exclude-standard"],
    "directory-inventory": ["-o", "--directory", "--exclude-standard"],
}
for name, options in variants.items():
    command = ["repo", "tools", "exec", "--light", "git", "--", "ls-files", "-z", "-t", *options]
    if name != "directory-inventory":
        command.extend(["--", ":(glob)**/*.wit"])
    began = time.monotonic()
    try:
        result = subprocess.run(command, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0", "GIT_TRACE_PERFORMANCE": "1"},
                                cwd=root, capture_output=True, timeout=70, check=False)
    except subprocess.TimeoutExpired:
        print(json.dumps({"variant": name, "timeout": True}), flush=True)
        continue
    (artifacts / (name + ".stdout")).write_bytes(result.stdout)
    (artifacts / (name + ".stderr")).write_bytes(result.stderr)
    print(json.dumps({"variant": name, "seconds": round(time.monotonic()-began, 3),
                      "status": result.returncode, "rows": result.stdout.count(b"\0")}), flush=True)
