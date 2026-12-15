"""📊 Summarises every non-trivial row of `🗑️generated/merge-plan.json`: lines the local version changed against its base, lines the fleet changed against the same base, and the conflict hunks of the staged merge, so each conflict can be judged by size before it is resolved."""
import difflib, json, os, subprocess, sys

worktree = "/Users/ueli/Documents/semio"
ticket = sys.argv[1]
generated = os.path.join(ticket, "🗑️generated")
plan = json.load(open(os.path.join(generated, "merge-plan.json")))
env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")


def blob(spec):
    if spec and spec.startswith("git:"):
        full = subprocess.run(["git", "--no-optional-locks", "rev-parse", spec[4:]], capture_output=True, cwd=worktree, env=env).stdout.strip()
        out = subprocess.run(["git", "--no-optional-locks", "cat-file", "blob", full], capture_output=True, cwd=worktree, env=env)
        return out.stdout if out.returncode == 0 else b""
    return b""


def changed(a, b):
    return sum(1 for line in difflib.unified_diff(a.decode(errors="replace").splitlines(), b.decode(errors="replace").splitlines(), lineterm="", n=0) if line[:1] in "+-" and line[:3] not in ("+++", "---"))


def local_bytes(row):
    staged = os.path.join(generated, "merge-local", row["path"])
    return open(staged, "rb").read() if os.path.exists(staged) else None


for row in plan:
    if row["action"] not in ("conflict", "merged", "review-fleet-absent", "review-no-base", "keep-fleet"): continue
    base = blob(row.get("base"))
    target = os.path.join(worktree, row["path"])
    fleet = open(target, "rb").read() if os.path.exists(target) else b""
    staged = os.path.join(generated, "merge", row["path"])
    merged = open(staged, "rb").read() if os.path.exists(staged) else b""
    hunks = merged.count(b"\n<<<<<<< ") + merged.startswith(b"<<<<<<< ")
    local = row.get("local_file")
    print(f'{row["action"]:<19} fleetΔ={changed(base, fleet):<5} hunks={hunks:<3} {row["path"]}')
