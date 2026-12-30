"""⏱️ How late a file change reaches a watcher: opens one scratch folder per program, writes a file every half second and notes when it was reported. usage: watcher-latency.py <seconds> <name=binary>..."""
import json, os, shutil, subprocess, sys, threading, time
base = os.path.realpath(os.path.expanduser("~/.local/share/semio/watcher-latency-probe")); shutil.rmtree(base, ignore_errors=True); runs = {}
for item in sys.argv[2:]:
    name, binary = item.split("=", 1); root = f"{base}/{name}"; os.makedirs(root); p = subprocess.Popen([binary, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True); run = {"p": p, "root": root, "got": {}, "wrote": {}, "other": []}; runs[name] = run
    def read(run=run):
        for line in run["p"].stdout:
            f = json.loads(line); now = time.time()
            if f.get("t") == "batch":
                for r in f["c"]: run["got"].setdefault(r[2], now)
            elif f.get("t") in ("lost", "ready", "history-done"): run["other"].append((f["t"], f.get("reason", ""), round(now - began, 1)))
    began = time.time(); threading.Thread(target=read, daemon=True).start(); p.stdin.write("\t".join(["open", "r1", root, "5", "1", "", "", "", ""]) + "\n"); p.stdin.flush()
time.sleep(1); stop = time.time() + int(sys.argv[1]); i = 0
while time.time() < stop:
    for run in runs.values(): run["wrote"][f"f{i}"] = time.time(); open(f"{run['root']}/f{i}", "w").close()
    i += 1; time.sleep(.5)
time.sleep(45)
for name, run in runs.items():
    late = sorted(run["got"][k] - w for k, w in run["wrote"].items() if k in run["got"]); never = [k for k in run["wrote"] if k not in run["got"]]
    print(name, "| written", len(run["wrote"]), "| never reported", len(never), never[:6], "| seconds: median %.2f, 90 %% %.2f, latest %.2f" % (late[len(late) // 2], late[int(len(late) * .9)], late[-1]) if late else "| nothing reported", "|", run["other"][:6]); run["p"].stdin.close(); run["p"].wait(5)
shutil.rmtree(base, ignore_errors=True)
