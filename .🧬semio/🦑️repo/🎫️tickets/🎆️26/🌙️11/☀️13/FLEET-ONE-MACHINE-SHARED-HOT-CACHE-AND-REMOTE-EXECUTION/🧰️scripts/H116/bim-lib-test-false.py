#!/usr/bin/env python3
"""H116: set `test = false` in `[lib]` of every carved bim member that reaches no test, so `cargo test` links no empty unit-test binary.
Usage: bim-lib-test-false.py <model-root> <stage-dir> <lane> <report.json>   (stages through `repo land checkout`; edits only the stage tree)"""
import json, os, re, subprocess, sys
root, stage, lane, report = sys.argv[1:]
PATH = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
TEST = re.compile(r'#\[(?:\w+::)*(?:test|test_case|rstest)\b|proptest!\s*\{|quickcheck!\s*\{')
def reach(entry):
    seen, stack = set(), [entry]
    while stack:
        p = stack.pop()
        if p in seen or not os.path.isfile(p): continue
        seen.add(p)
        t = open(p, encoding="utf8").read()
        for m in PATH.finditer(t):
            if m.group(1) != ".": stack.append(os.path.normpath(os.path.join(os.path.dirname(p), m.group(1))))
        for m in re.finditer(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', t, re.M):
            d = os.path.dirname(p)
            for c in (os.path.join(d, m.group(1) + ".rs"), os.path.join(d, m.group(1), "mod.rs")):
                if os.path.isfile(c): stack.append(c)
    return seen
ws = open(os.path.join(root, "Cargo.toml"), encoding="utf8").read()
members = re.findall(r'^\s*"([^"]+)",?\s*$', ws.split("members = [")[1].split("]")[0], re.M)
bearing, empty = [], []
for m in members:
    d = os.path.join(root, m); manifest = os.path.join(d, "Cargo.toml")
    text = open(manifest, encoding="utf8").read()
    lib = re.search(r'^\[lib\]\s*\npath\s*=\s*"([^"]+)"', text, re.M)
    entry = os.path.normpath(os.path.join(d, lib.group(1))) if lib else os.path.join(d, "src/lib.rs")
    carries = any(TEST.search(open(f, encoding="utf8").read()) for f in reach(entry))
    (bearing if carries else empty).append(manifest)
rel = lambda p: os.path.relpath(p, os.getcwd())
todo = [p for p in empty if not re.search(r'^\[lib\][^\[]*\btest\s*=', open(p, encoding="utf8").read(), re.M | re.S)]
for i in range(0, len(todo), 40):
    subprocess.run(["repo", "land", "--lane", lane, "--title", "Observed-something law for bun tests", "checkout", stage, *[rel(p) for p in todo[i:i + 40]]], check=True, stdout=subprocess.DEVNULL)
for p in todo:
    q = os.path.join(stage, "tree", rel(p)); t = open(q, encoding="utf8").read()
    t2, n = re.subn(r'^(\[lib\]\s*\npath\s*=\s*"[^"]+"\n)', r'\1test = false\n', t, count=1, flags=re.M)
    assert n == 1, q
    open(q, "w", encoding="utf8").write(t2)
json.dump({"members": len(members), "carryTests": len(bearing), "withoutTests": len(empty), "edited": len(todo), "bearing": [rel(p) for p in bearing]}, open(report, "w"), ensure_ascii=False, indent=1)
print(json.dumps({"members": len(members), "carryTests": len(bearing), "withoutTests": len(empty), "edited": len(todo)}))
