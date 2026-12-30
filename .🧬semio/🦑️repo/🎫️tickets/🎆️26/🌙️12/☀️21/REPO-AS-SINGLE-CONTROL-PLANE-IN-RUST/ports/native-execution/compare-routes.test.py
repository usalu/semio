#!/usr/bin/env python3
"""🧪️ Runs compare-routes.py against a pretend repo in a scratch folder: python3 -I compare-routes.test.py"""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FAKE = '''#!/usr/bin/env python3
import json, os, sys, time
from pathlib import Path
words, mode = sys.argv[1:], os.environ.get("FAKE", "")
script = "SEMIO_OFFLOAD" in os.environ
bare = mode if not script else ""
if script and mode == "seals":
    Path(".cache/b/g/serving").mkdir(parents=True, exist_ok=True)
    Path(".cache/b/g/serving/current").write_text("{}")
if bare == "hands over":
    print("graph: the native read of the sealed generation declined (NoLocalGeneration); the command continues with the TypeScript reader", file=sys.stderr, flush=True)
    time.sleep(60)
if bare == "slow": time.sleep(0.5)
if bare == "large": block = b"x" * (400 * 2**20)
say = lambda line: print(line, file=sys.stderr, flush=True)
if "--dry-run" not in words: say('[script] {"owner":"repository:build","command":"native","stage":"running"}')
say("#repo-profile\\tversion=1\\tpid=1\\tunit=ms\\n1\\t0\\tdoor.runtime\\t0\\t0\\t0\\tthe script of a task")
say(f"#repo-profile\\tversion=1\\tpid={os.getpid()}\\tunit=ms")
say("1\\t0\\tdoor.runtime\\t0\\t0\\t0\\tbuild" if script or mode == "steps aside" else "1\\t0\\trun.native-current-plan.served\\t0\\t0\\t0\\t")
if "--dry-run" in words:
    edges = {"a:build": ["b:build"], "b:build": []}
    if script and mode == "other plan": edges["a:build"] = []
    print(json.dumps({"tasks": {"roots": ["b:build"], "tasks": {name: {"id": name, "target": {"project": name[0], "target": "build"}} for name in edges}, "dependencies": edges, "continuousDependencies": {}}, "selected": ["a:build"]}))
    sys.exit(0)
order = ["b", "a"] if not (mode == "wrong order" and not script) else ["a", "b"]
for name in order:
    if "--skip-cache" not in words:
        print(f"{name}:build: [semio] cache key " + ("e" if mode == "other key" and script else "f") * 64, flush=True)
    print(f"{name}:build: done in {time.time() % 9:.2f} ms", flush=True)
    out = Path(name) / "out"
    out.mkdir(exist_ok=True)
    (out / "file").write_text("script" if mode == "other output" and script else "made")
    (out / "extra").write_text("x")
sys.exit(3 if mode == "other code" and script else 0)
'''
EXPECTED = {
    "": [], "other plan": ["the plans differ"], "steps aside": ["the native route did not serve the plan"],
    "other key": ["with cache: keys differs"], "other output": ["without cache: outputs differs", "with cache: outputs differs"],
    "other code": ["without cache: exit code differs", "with cache: exit code differs"], "wrong order": ["without cache: order differs", "with cache: order differs"],
}

BARE = {"": [], "seals": [], "hands over": ["the native route did not serve the plan", "a plan is missing"], "slow": ["the native plan takes # ms, goal 300"], "large": ["the native plan takes # MB, goal 300"]}

for mode, faults, flag in [*((mode, faults, "--run") for mode, faults in EXPECTED.items()), *((mode, faults, "--without-graph") for mode, faults in BARE.items())]:
    with tempfile.TemporaryDirectory() as scratch:
        scratch = Path(scratch).resolve()
        root = scratch / "tree"
        for name in "ab":
            (root / name / "out").mkdir(parents=True)
            (root / name / "out" / "file").write_text("before")
            os.symlink("file", root / name / "out" / "link")
            (root / name / "project.json").write_text(json.dumps({"targets": {"build": {"outputs": ["{projectRoot}/out"]}}}))
        (root / "📋️build-owners.json").write_text(json.dumps({"owners": [{"name": name, "root": name, "manifest": f"{name}/project.json"} for name in "ab"]}))
        subprocess.run(["git", "init", "-q", str(root)], check=True)
        fake = scratch / "repo"
        fake.write_text(FAKE)
        fake.chmod(0o755)
        (scratch / "cases.json").write_text(json.dumps({"cases": [{"name": name, "words": ["--tool=semio", "run", "a:build"], "shows": "a pair", "run": True} for name in (["one", "two"] if mode == "seals" else ["one"])]}))
        look = lambda: sorted((str(path.relative_to(root)), os.readlink(path) if path.is_symlink() else path.read_text() if path.is_file() else "") for path in root.rglob("*") if ".git" not in path.parts)
        before = look()
        done = subprocess.run([sys.executable, "-I", str(HERE / "compare-routes.py"), str(root), str(scratch / "results"), flag, "--samples=1", f"--repo={fake}", f"--cases={scratch / 'cases.json'}"], capture_output=True, text=True, env={**os.environ, "FAKE": mode})
        assert not done.stderr, done.stderr
        found = [fault for line in done.stdout.split("\n") if line.startswith("- one: ") for fault in re.sub(r"takes \d+", "takes #", line[7:]).split("; ")]
        assert (found, done.returncode) == (faults, 1 if faults else 0), (mode, found, done.stdout)
        assert mode == "seals" or look() == before, mode
        if mode == "seals":
            again = subprocess.run([sys.executable, "-I", str(HERE / "compare-routes.py"), str(root), str(scratch / "again"), flag, f"--repo={fake}", f"--cases={scratch / 'cases.json'}"], capture_output=True, text=True)
            assert again.returncode == 1 and "a sealed graph exists" in again.stderr
        print("ok", flag, mode or "both routes agree")
