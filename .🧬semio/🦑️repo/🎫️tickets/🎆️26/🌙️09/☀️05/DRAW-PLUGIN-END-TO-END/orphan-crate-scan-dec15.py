#!/usr/bin/env python3
"""🔎 Read-only scan: package Cargo.tomls not reachable from any workspace `members` (and not excluded-by-root workspaces)."""
import subprocess, sys, re, glob, os
root = subprocess.check_output(["git","rev-parse","--show-toplevel"],text=True).strip()
files = subprocess.check_output(["git","-c","core.quotepath=off","ls-files","-z","--","*Cargo.toml"],cwd=root).decode().split("\0")
TK = "🎫️tickets/"
files = [f for f in files if f and TK not in f and os.path.basename(f)=="Cargo.toml" and os.path.exists(os.path.join(root,f))]
def load(path):
    t = open(path, encoding="utf-8").read()
    d = {}
    if re.search(r"^\[package\]", t, re.M): d["package"] = {}
    if re.search(r"^\[workspace\]", t, re.M):
        w = d["workspace"] = {}
        for k in ("members", "exclude"):
            m = re.search(r"^" + k + r"\s*=\s*\[(.*?)\]", t, re.M | re.S)
            if m: w[k] = re.findall(r'"([^"]*)"', re.sub(r"#.*", "", m.group(1)))
    return d
data = {f: load(os.path.join(root, f)) for f in files}
members, excluded = set(), set()
roots = {f for f,d in data.items() if "workspace" in d}
for f in roots:
    base = os.path.dirname(f)
    for pat in data[f]["workspace"].get("members", []):
        for m in glob.glob(os.path.join(root, base, pat)): members.add(os.path.relpath(m, root))
    for pat in data[f]["workspace"].get("exclude", []):
        for m in glob.glob(os.path.join(root, base, pat)): excluded.add(os.path.relpath(m, root))
print("workspace roots (ticket scratch excluded):", *sorted(roots), sep="\n  ")
for f,d in sorted(data.items()):
    if "package" not in d: continue
    dr = os.path.dirname(f)
    if dr in members or f in roots: continue
    tests = any(os.path.isdir(os.path.join(root,dr,x)) for x in ("tests",)) or "#[cfg(test)]" in subprocess.run(["grep","-rl","--include=*.rs","-e","cfg(test)","-e","#\[test\]",os.path.join(root,dr)],capture_output=True,text=True).stdout
    print(("EXCLUDED " if dr in excluded else "ORPHAN ")+("[tests] " if tests else "")+f)
