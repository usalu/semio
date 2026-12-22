"""🧪 Runs every declared Shooting TypeScript test entry directly through Bun."""

import json
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
project = root / "✏️s/🔌️plugins/🎥️shooting/📦️packages/🟦️typescript/📋️project.json"
entries = json.loads(project.read_text(encoding="utf-8"))["metadata"]["semio"]["runtimeSourceEntries"]
missing = [entry for entry in entries if not (root / entry).is_file()]
if missing:
    sys.exit("Missing test entries: " + ", ".join(missing))
sys.exit(subprocess.run(
    ["repo", "--language=en", "tools", "exec", "--light", "bun", "--", "test",
     *("./" + entry for entry in entries)], check=False).returncode)
