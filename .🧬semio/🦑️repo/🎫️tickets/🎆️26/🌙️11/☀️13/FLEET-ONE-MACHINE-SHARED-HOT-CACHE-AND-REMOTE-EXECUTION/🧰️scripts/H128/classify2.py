#!/usr/bin/env python3
"""H128: refine the runner rows into the four classes of the task. usage: classify2.py <true.jsonl> <out.json>
stale = the code or the fixture moved on (path/contract/Original custody the test no longer supplies); env = host, worker or overlay dependent;
bug = a product defect candidate (assertion about live product content); timeout; unrun = no worker took it (not a verdict)."""
import json, re, sys, collections
rows = {}
for line in open(sys.argv[1]):
    r = json.loads(line)
    if r["kind"] == "ran" or r["file"] not in rows: rows[r["file"]] = r
RULES = [
 ("timeout", r"timed out after \d+ms|this test timed out|deadline (refused|exhausted)"),
 ("stale:original-custody", r"Original [A-Za-z ]*required|Exact Original|custody required|resource admission control required|Reducing finite Source"),
 ("env:overlay-or-checkout", r"live repository store of the checkout|outside a checkout|not a git repository|scandir '/Users/ueli/Documents/semio/[^/']+'$|stray cache roots|rustup could not choose"),
 ("env:tooling", r"tectonic|latexmk|cargo metadata|toolchain .* is not installed|python.*not found"),
 ("bug:non-erasable-typescript", r"TS1294"),
 ("env:workspace-root", r"Registered actual Cargo profile workspace owner required|believes it's in a workspace|Dependency policy authority must not follow a link"),
 ("env:concurrent-edit", r"Another process kept editing .* while this command read it"),
 ("stale:removed-symbol", r"ReferenceError|is not defined|is not a function|is not a constructor"),
 ("stale:schema-ref", r'no schema with key or ref'),
 ("stale:missing-file", r"ENOENT: no such file or directory, (open|scandir|stat)"),
 ("stale:cannot-find-module", r"Cannot find module|Export named .* not found|is not exported"),
]
def sub(r):
    text = (r.get("error") or "") + "\n" + (r.get("tail") or "")
    for name, pat in RULES:
        if re.search(pat, text, re.I | re.M): return name
    if (r.get("pass") in (None, 0)) and (r.get("fail") in (None, 0)): return "unclassified:died-before-test"
    if re.search(r"^error: expect\(", text, re.M): return "unclassified:assertion"
    return "unclassified:needs-triage"
def area(f):
    f = f.replace("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/", "repo-lib/").replace("🧰️framework/🔨️modules/🏃️process/", "process/")
    p = f.split("/")
    return "/".join(p[:2]) if p[0] == "repo-lib" else p[0] + "/" + p[1]
out = {}
for f, r in rows.items():
    if r["kind"] != "ran": c = "unrun"
    elif r["status"] == "passed": c = "passed"
    elif r["status"] == "skipped": c = "skipped"
    else: c = sub(r)
    out[f] = {"class": c, "area": area(f), "origin": r.get("origin"), "seconds": r.get("seconds"), "pass": r.get("pass"), "fail": r.get("fail"), "error": (r.get("error") or "")[:200]}
json.dump(out, open(sys.argv[2], "w"), ensure_ascii=False, indent=1)
cnt = collections.Counter(v["class"] for v in out.values()); print(dict(cnt))
red = [v for v in out.values() if v["class"] not in ("passed", "skipped", "unrun")]
ar = collections.Counter(v["area"] for v in red); print(len(red), "reds"); [print(n, a) for a, n in ar.most_common(30)]
