"""📋 Count a bounded sample of ordinary registered Bun test invocations and runtime evidence."""
from collections import Counter
import json
from pathlib import Path
import sys

runs = Path(sys.argv[1])
result = Counter()
for folder in sorted(runs.iterdir(), key=lambda row: row.name, reverse=True)[:3500]:
    try:
        command = json.loads((folder / "run.json").read_bytes())["command"]
        category = command.split(" ", 3)
        if command.startswith("repo tools exec --light bun -- test "):
            result["bun test light"] += 1
            result["bun test light with visible relative file"] += any(
                word.startswith(("./", "../")) and word.endswith((".ts", ".tsx", ".mts", ".js", ".jsx", ".mjs"))
                for word in command.split()[7:]
            )
        elif category[1] in ("run", "run-many", "test-file"):
            result[category[1]] += 1
        elif command.startswith("repo tools exec --light python "):
            with (folder / "output.log").open("rb") as output:
                sample = output.read(16000)
            result["Python light with script runtime profile"] += b"door.script" in sample or b"spawn.bun" in sample
    except (OSError, ValueError, KeyError, IndexError):
        continue
print(json.dumps(result, indent=2, sort_keys=True))
