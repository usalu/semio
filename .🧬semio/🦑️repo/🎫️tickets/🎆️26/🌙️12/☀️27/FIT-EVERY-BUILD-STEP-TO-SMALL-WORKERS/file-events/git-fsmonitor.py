"""🐙️ Does `git status` with the file monitor miss a change on this machine? A scratch repository of its own; changes files one by one and asks git with and without the monitor. Ends its own monitor and removes everything. usage: git-fsmonitor.py <changes>"""
import os, shutil, subprocess, sys, time, uuid
root = os.path.realpath(os.path.expanduser("~/.local/share/semio/git-monitor-probe-" + uuid.uuid4().hex[:6])); os.makedirs(root); n = int(sys.argv[1])
env = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_OPTIONAL_LOCKS": "1"}
def git(*a): return subprocess.run(["git", "-C", root, *a], capture_output=True, text=True, env=env, timeout=200)
try:
    git("init", "-q"); [open(f"{root}/f{i}", "w").write("a") for i in range(n)]; git("add", "."); git("-c", "user.name=probe", "-c", "user.email=probe@invalid", "commit", "-qm", "base")
    git("config", "core.fsmonitor", "true"); git("config", "core.untrackedCache", "true"); print("monitor:", git("fsmonitor--daemon", "start").stderr.strip()[-80:] or "started", "|", git("fsmonitor--daemon", "status").stdout.strip()[-60:]); git("status", "--porcelain"); time.sleep(3); git("status", "--porcelain"); wrong = []
    for i in range(n):
        open(f"{root}/f{i}", "w").write("changed"); began = time.time(); said = {l[3:] for l in git("status", "--porcelain").stdout.splitlines()}
        if f"f{i}" not in said: wrong.append(i)
    time.sleep(6); late = {l[3:] for l in git("status", "--porcelain").stdout.splitlines()}; true = {l[3:] for l in git("-c", "core.fsmonitor=false", "-c", "core.untrackedCache=false", "status", "--porcelain").stdout.splitlines()}
    print(f"changed {n} | not shown by `git status` right after the change: {len(wrong)} | still not shown 6 s after the last: {len(true - late)} | without the monitor git sees {len(true)}")
finally: git("fsmonitor--daemon", "stop"); time.sleep(.5); shutil.rmtree(root, ignore_errors=True)
