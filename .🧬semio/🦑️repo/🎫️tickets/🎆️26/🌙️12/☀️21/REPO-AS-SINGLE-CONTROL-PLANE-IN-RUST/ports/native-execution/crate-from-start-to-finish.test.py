#!/usr/bin/env python3
"""🧪️ Runs crate-from-start-to-finish.py against a pretend repo in a scratch folder: python3 -I crate-from-start-to-finish.test.py"""
import subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FAKE = '''#!%s
import json, subprocess, sys, time
from pathlib import Path
words, mode, task = sys.argv[1:], MODE, sys.argv[2]
say = lambda line: print(line, file=sys.stderr, flush=True)
store = Path(".cache") / task.replace(":", "-")
if "--dry-run" in words:
    if mode == "refuses":
        say("[repo-tool] native-inputs-incomplete; the TypeScript route takes over")
        time.sleep(60)
    if mode != "live plan": say("graph: generation 7 is current")
    print(json.dumps({"selected": [task], "tasks": {"tasks": {task: {}}, "dependencies": {}, "continuousDependencies": {}}}))
    sys.exit(0)
if mode == "hands over":
    say("[repo-tool] semio steps aside: executor; the TypeScript route takes over")
    time.sleep(60)
hit = store.exists() and "--skip-cache" not in words
if hit:
    if mode == "starts a process": subprocess.run(["/usr/bin/true"], check=True)
    if mode == "misses": hit = False
if not hit:
    subprocess.run(["/bin/sleep", "0.4"], check=True)
    if mode == "red": say("error: broken"); sys.exit(1)
if "--skip-cache" not in words: print("[semio] cache key " + "a" * 64)
if hit: print("[semio] replaying output from the local cache")
say('[script] {"owner":"repository:build","command":"native","stage":"running"}')
print("ok 3 tests")
if not hit and "--skip-cache" not in words: store.write_text("")
print(f"[semio] {'restored' if hit else 'executed'} {task} (1/1)")
'''
EXPECTED = {
    "": None, "held already": None, "refuses": "no native plan: [repo-tool] native-inputs-incomplete", "live plan": "did not come from a sealed graph",
    "hands over": "TypeScript took over: [repo-tool] semio steps aside", "red": "the first run failed: error: broken",
    "misses": "run from the cache: not from the cache: crate:check", "starts a process": "the same, no process allowed: failed",
}

if not Path("/usr/bin/sandbox-exec").exists():
    raise SystemExit("this test needs sandbox-exec of macOS")
bad = 0
for mode, fault in EXPECTED.items():
    with tempfile.TemporaryDirectory() as scratch:
        scratch = Path(scratch).resolve()
        root = scratch / "tree"
        (root / ".cache/b/g/serving").mkdir(parents=True)
        (root / ".cache/b/g/serving/current").write_text("{}")
        if mode == "held already":
            (root / ".cache/crate-check").write_text("")
        fake = scratch / "repo"
        fake.write_text(FAKE.replace("MODE", repr(mode), 1) % sys.executable)
        fake.chmod(0o755)
        done = subprocess.run([sys.executable, "-I", str(HERE / "crate-from-start-to-finish.py"), str(root), str(scratch / "results"), "--crate=crate", "--targets=check", f"--repo={fake}"], capture_output=True, text=True, timeout=50)
        held = done.returncode == (0 if fault is None else 1) and (("All held." if fault is None else fault) in done.stdout) and (mode != "held already" or "| run without the cache |" in done.stdout)
        bad += not held
        print("ok" if held else "FAILED", mode or "all well")
        if not held or not mode:
            print(done.stdout, done.stderr)
sys.exit(1 if bad else 0)
