import json, os, subprocess, sys, time
label, projects, threshold = sys.argv[1], sys.argv[2], int(sys.argv[3])
waitMinutes = int(sys.argv[4]) if len(sys.argv) > 4 else 30
root = "/Users/ueli/Documents/semio"
out = os.path.join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H442")
heap = os.path.join(out, "heap-" + label)
os.makedirs(heap, exist_ok=True)
report = os.path.join(root, ".cache/f/slice-memory.json")
deadline = time.time() + waitMinutes * 60
while os.getloadavg()[0] >= 45 and time.time() < deadline: time.sleep(20)
if os.getloadavg()[0] >= 45:
    open(os.path.join(out, label + ".txt"), "w").write("load %.1f >= 45 for %d min, not measured\n" % (os.getloadavg()[0], waitMinutes)); sys.exit(1)
control = os.path.join(os.environ.get("TMPDIR", "/tmp"), "semio-repo", str(os.getuid()), "slice-heap.json")
os.makedirs(os.path.dirname(control), exist_ok=True)
open(control, "w").write(json.dumps({"directory": heap, "thresholdMegabytes": threshold}))
start = time.time()
p = subprocess.Popen(["nice", "-n", "10", "repo", "run-many", "--projects=" + projects, "--targets=build", "--dry-run"], cwd=root, stdout=open(os.path.join(out, label + ".out"), "w"), stderr=subprocess.STDOUT)
open(os.path.join(out, label + ".pid"), "w").write(str(p.pid))
series = open(os.path.join(out, label + ".jsonl"), "w")
try:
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
        row = {"t": round(time.time() - start), "load": round(os.getloadavg()[0], 1), "treeRss": sum(table[x][1] for x in tree if x in table), "procs": len(tree)}
        try:
            d = json.load(open(report))
            if d.get("pid") in tree:
                after = d.get("sources", {}).get("afterCollect", {})
                types = {t["type"]: t["count"] for t in d.get("heap", {}).get("types", [])}
                row.update({"pid": d["pid"], "phase": d["phase"], "heapUsed": d["memory"]["heapUsed"], "external": d["memory"]["external"], "objects": d["heap"].get("objectCount"), "strings": types.get("string"), "objectsObj": types.get("Object"), "arrays": types.get("Array"), "afterHeap": after.get("heapUsed"), "afterAt": after.get("seconds"), "collections": d["collections"][:8]})
        except Exception as error:
            row["reportError"] = str(error)[:80]
        series.write(json.dumps(row, ensure_ascii=False) + "\n"); series.flush()
        if os.getloadavg()[0] >= 70: p.send_signal(2); series.write(json.dumps({"stopped": "load"}) + "\n")
        time.sleep(5)
finally:
    series.close()
    try: os.remove(control)
    except OSError: pass
open(os.path.join(out, label + ".txt"), "w").write(json.dumps({"label": label, "projects": projects, "exit": p.returncode, "wallSeconds": round(time.time() - start)}) + "\n")
