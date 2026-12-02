import os, subprocess, sys, time, json
label, projects = sys.argv[1], sys.argv[2]
root = "/Users/ueli/Documents/semio"
out = os.path.join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H433")
os.makedirs(os.path.join(out, "heap"), exist_ok=True)
def load(): return os.getloadavg()[0]
if load() >= 40: open(os.path.join(out, label + ".txt"), "w").write("load %.1f >= 40, not measured\n" % load()); sys.exit(1)
control = os.path.join(os.environ.get("TMPDIR", "/tmp"), "semio-repo", str(os.getuid()), "slice-heap.json")
os.makedirs(os.path.dirname(control), exist_ok=True)
open(control, "w").write(json.dumps({"directory": os.path.join(out, "heap"), "thresholdMegabytes": 500}))
start = time.time()
p = subprocess.Popen(["nice", "-n", "10", "repo", "run-many", "--projects=" + projects, "--targets=build", "--dry-run"], cwd=root, stdout=open(os.path.join(out, label + ".out"), "w"), stderr=subprocess.STDOUT)
open(os.path.join(out, label + ".pid"), "w").write(str(p.pid))
peak = {"tree": 0, "largest": 0, "n": 0}
series = []
while p.poll() is None:
    rows = subprocess.run(["ps", "-axo", "pid=,ppid=,rss="], capture_output=True, text=True).stdout.split("\n")
    table = {}
    for r in rows:
        f = r.split()
        if len(f) == 3: table[int(f[0])] = (int(f[1]), int(f[2]) // 1024)
    tree = {p.pid}
    grown = True
    while grown:
        grown = False
        for pid, (pp, _) in table.items():
            if pid not in tree and pp in tree: tree.add(pid); grown = True
    sizes = [table[x][1] for x in tree if x in table]
    peak["tree"] = max(peak["tree"], sum(sizes)); peak["largest"] = max(peak["largest"], max(sizes, default=0)); peak["n"] = max(peak["n"], len(sizes))
    series.append((round(time.time() - start), sum(sizes), max(sizes, default=0), len(sizes)))
    time.sleep(2)
os.remove(control)
open(os.path.join(out, label + ".txt"), "w").write(json.dumps({"label": label, "projects": projects, "exit": p.returncode, "wallSeconds": round(time.time() - start), "peakTreeRssMegabytes": peak["tree"], "peakLargestRssMegabytes": peak["largest"], "peakProcesses": peak["n"], "series": series[::5]}) + "\n")
