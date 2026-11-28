#!/usr/bin/env python3
"""H128: classify the runner rows of offload-census.ts. usage: classify.py <true.jsonl> <out.json>
Classes: passed, timeout, env (host/environment dependent), never-ran (died before a test), stale-or-bug (assertion/ import: needs a human), infra (not run on a worker)."""
import json, re, sys, collections
rows = {}
for line in open(sys.argv[1]):
    r = json.loads(line)
    if r["kind"] == "ran" or r["file"] not in rows:
        rows[r["file"]] = r
ENV = [r"not a git repository", r"git: command not found", r"fatal: not a git", r"\.git['/]", r"SEMIO_TEST_ARTIFACT", r"ECONNREFUSED", r"EADDRINUSE", r"EMFILE", r"ENOSPC", r"out of memory", r"swap", r"no such file or directory, scandir '/Users/ueli/Documents/semio/[^/']+'$", r"tectonic|latexmk|xelatex", r"cargo metadata", r"toolchain .* is not installed", r"No space left", r"EPERM", r"SIGKILL", r"Operation not permitted", r"/dev/null", r"hdiutil", r"diskutil", r"hfs|apfs|\.dmg", r"python.*not found|managed Python", r"load average|host load|capacity|admission"]
TIME = [r"timed out", r"timeout", r"deadline (refused|exhausted)", r"exceeded"]
def classify(r):
    if r["kind"] != "ran": return "infra"
    if r["status"] == "passed": return "passed"
    if r["status"] == "skipped": return "skipped"
    text = (r.get("error") or "") + "\n" + (r.get("tail") or "")
    if re.search(r"deadline (refused|exhausted)|test budget", text, re.I) and not re.search(r"\(fail\)", text): return "timeout"
    if re.search(r"timed out after \d+ms|this test timed out", text, re.I): return "timeout"
    if (r.get("pass") in (None, 0)) and (r.get("fail") in (None, 0)): return "never-ran"
    for p in ENV:
        if re.search(p, text, re.I | re.M): return "env"
    return "stale-or-bug"
out = {f: {"class": classify(r), "origin": r.get("origin"), "seconds": r.get("seconds"), "pass": r.get("pass"), "fail": r.get("fail"), "error": (r.get("error") or "")[:300]} for f, r in rows.items()}
json.dump(out, open(sys.argv[2], "w"), ensure_ascii=False, indent=1)
c = collections.Counter(v["class"] for v in out.values())
print(dict(c))
