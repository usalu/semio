from argparse import ArgumentParser
import json
from pathlib import Path
import shutil
import subprocess
import time

parser = ArgumentParser()
parser.add_argument("cache", type=Path)
parser.add_argument("script", type=Path)
parser.add_argument("lane")
parser.add_argument("agent")
parser.add_argument("created", type=int)
options = parser.parse_args()
lane_dir = options.cache / "l" / options.lane
metadata = lane_dir / "lane.json"

def confirm_owner():
    owner = json.loads(metadata.read_text(encoding="utf-8"))
    if (owner["id"], owner["agent"], owner["createdMs"]) != (options.lane, options.agent, options.created):
        raise SystemExit("Obsolete lane ownership changed")
    return owner["holdUntilMs"] / 1000

def operator(action):
    command = ["repo", "tools", "exec", "--light", "bun", "--", str(options.script), "--semio-unit-cache",
               action, "--root", str(options.cache), "--lane", options.lane]
    result = subprocess.run(command, capture_output=True, check=True, text=True, encoding="utf-8")
    print(result.stdout.strip(), flush=True)
    evidence = next(json.loads(line) for line in result.stdout.splitlines() if line.startswith('{"lane":'))
    if evidence["lane"] != options.lane:
        raise SystemExit("Unexpected lane in operator result")
    return evidence["status"]

print("Available before", shutil.disk_usage(options.cache).free // (1024 * 1024), "MiB", flush=True)
initial_end = confirm_owner()
print("Restart hold ends", time.strftime("%Y-%m-%d %H:%M:%S UTC", time.gmtime(initial_end)), flush=True)
while time.time() < initial_end:
    time.sleep(min(20, initial_end - time.time() + 0.1))
for attempt in range(13):
    if not lane_dir.exists():
        print("The exact lane was already collected", flush=True)
        break
    if confirm_owner() > initial_end:
        raise SystemExit("The exact lane restart hold was renewed")
    if operator("plan") == "eligible" and operator("gc") == "removed":
        break
    time.sleep(5)
else:
    raise SystemExit("The exact old lane is still protected")
print("Available after", shutil.disk_usage(options.cache).free // (1024 * 1024), "MiB", flush=True)
