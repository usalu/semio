"""🧬️ Runs drawing-identity.ts per scene, four at a time: `python3 drawing-identity.py write|check <folder> [scene ...]`."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess
import sys

SCENES = ["crossing-12000", "sphere-100000", "boxes-100000", "pins-100000", "crossing-3000", "field-10000", "glass-3000", "house", "pins-3000", "boxes-3000", "sphere-3000", "components", "metabolism", "slabs-0"]
here = Path(__file__).resolve().parent
root = next(parent for parent in here.parents if (parent / "AGENTS.md").is_file())
mode, folder, *only = sys.argv[1:]

def run(scene):
    done = subprocess.run(["repo", "--language=en", "tools", "exec", "--light", "bun", "--", str(here / "drawing-identity.ts"), mode, folder, scene], cwd=root, capture_output=True, text=True)
    lines = done.stdout.strip().splitlines()
    complete = bool(lines) and lines[-1].endswith("failures")
    return scene, done.returncode == 0 and complete, lines if complete else [*lines, "incomplete", done.stderr[-600:]]

with ThreadPoolExecutor(4) as pool:
    results = list(pool.map(run, only or SCENES))
for scene, passed, lines in results:
    print("pass" if passed else "FAIL", scene, *(["; ".join(lines[-8:])]))
sys.exit(not all(passed for _, passed, _ in results))
