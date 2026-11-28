#!/usr/bin/env python3
"""H119: run bun test files under (or without) the observed-something preload, resumable, N workers, time budget.
Usage: census.py <preload|none> <out.jsonl> <budget-seconds> <workers> <per-file-timeout> < files"""
import json, os, re, signal, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
pre, out, budget, workers, limit = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
files = [l.strip() for l in sys.stdin if l.strip()]
done = set()
if os.path.exists(out):
    done = {json.loads(l)["file"] for l in open(out) if l.strip()}
todo = [f for f in files if f not in done]
t_end = time.time() + budget
def run(f):
    if time.time() > t_end: return None
    t0 = time.time()
    cmd = ["nice", "-n", "10", "bun", "test", "--timeout", "30000"] + (["--preload", pre] if pre != "none" else []) + ["./" + f]
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
    try:
        text, _ = p.communicate(timeout=limit); status = "ran"
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL); text = ""; p.wait(); status = "timeout"
    lines = text.splitlines()
    unobs = []
    for i, l in enumerate(lines):
        if "received 0 assertions" in l:
            for m in lines[i + 1:i + 4]:
                g = re.match(r"\(fail\) (.*?)( \[[\d.]+m?s\])?$", m)
                if g: unobs.append(g.group(1)); break
    fails = [re.sub(r" \[[\d.]+m?s\]$", "", l[7:]) for l in lines if l.startswith("(fail) ")]
    pas = re.search(r"^\s*(\d+) pass", text, re.M); fl = re.search(r"^\s*(\d+) fail", text, re.M)
    err = re.search(r"^\s*(\d+) error", text, re.M)
    row = {"file": f, "status": status, "exit": p.returncode, "pass": int(pas.group(1)) if pas else None,
           "fail": int(fl.group(1)) if fl else None, "errors": int(err.group(1)) if err else 0,
           "unobserved": unobs, "failed": fails, "seconds": round(time.time() - t0, 1),
           "tail": "\n".join(lines[-25:]) if (p.returncode or status != "ran") else ""}
    return row
with ThreadPoolExecutor(workers) as ex, open(out, "a") as fh:
    for row in ex.map(run, todo):
        if row is None: continue
        fh.write(json.dumps(row, ensure_ascii=False) + "\n"); fh.flush()
print("remaining", len(todo) - sum(1 for _ in open(out)) + len(done) if os.path.exists(out) else len(todo))
