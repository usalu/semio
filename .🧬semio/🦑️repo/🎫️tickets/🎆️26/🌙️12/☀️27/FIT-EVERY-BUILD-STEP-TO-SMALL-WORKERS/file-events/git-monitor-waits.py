"""🐌️ How long does `git status` take with and without git's file monitor on this machine? A scratch repository of 60 files; each call may take at most 12 s. Ends its own monitor and removes everything. usage: git-monitor-waits.py <calls>"""
import os, shutil, signal, subprocess, sys, time, uuid
root = os.path.realpath(os.path.expanduser("~/.local/share/semio/git-monitor-probe-" + uuid.uuid4().hex[:6])); os.makedirs(root); env = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null"}
def git(*a, t=12):
    began = time.time(); p = subprocess.Popen(["git", "-C", root, *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env, start_new_session=True)
    try: out, _ = p.communicate(timeout=t); return time.time() - began, out
    except subprocess.TimeoutExpired: p.kill(); p.wait(); return None, ""
try:
    git("init", "-q", t=30); [open(f"{root}/f{i}", "w").write("a") for i in range(60)]; git("add", ".", t=30); git("-c", "user.name=probe", "-c", "user.email=probe@invalid", "commit", "-qm", "base", t=30)
    off = [git("-c", "core.fsmonitor=false", "status", "--porcelain")[0] for _ in range(3)]; print("without the monitor:", ["%.2f" % x if x else "over 12 s" for x in off], flush=True)
    git("config", "core.fsmonitor", "true"); print("monitor started in", git("fsmonitor--daemon", "start", t=30)[0], flush=True); missed = 0
    for i in range(int(sys.argv[1])):
        open(f"{root}/f{i}", "w").write("changed"); took, out = git("status", "--porcelain"); shown = f"f{i}" in {l[3:] for l in out.splitlines()}; missed += took is not None and not shown; print(f"with the monitor {i}: " + ("over 12 s, ended" if took is None else "%.2f s, change %s" % (took, "shown" if shown else "NOT SHOWN")), flush=True)
finally: git("fsmonitor--daemon", "stop", t=8); time.sleep(.3); shutil.rmtree(root, ignore_errors=True); print("left:", subprocess.run("pgrep -f git-monitor-probe", shell=True, capture_output=True, text=True).stdout.strip() or "nothing")
