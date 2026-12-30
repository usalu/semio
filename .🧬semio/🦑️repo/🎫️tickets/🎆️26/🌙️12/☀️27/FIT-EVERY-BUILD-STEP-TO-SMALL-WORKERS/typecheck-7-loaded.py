#!/usr/bin/env python3
"""🧮️ How many source files the type check of a stage would load, by the import walk alone (no compiler): the checked files are the stage's TypeScript files and their importers as `repo typecheck --dry-run` names them; the walk follows relative and workspace-package imports, type imports and path references over the stage's text on live. The compiler adds its library and type package files on top. Usage: typecheck-7-loaded.py <stage name>... (run from the repository root)."""
import json, os, re, subprocess, sys, time
R = os.getcwd() + "/"; S = os.path.expanduser("~/.local/share/semio/")
SPECIFIER = re.compile(r'(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|\brequire\s*\(\s*)["\']([^"\'\n]+)["\']|///\s*<reference\s+path\s*=\s*["\']([^"\']+)["\']')
SUFFIXES = (".ts", ".tsx", ".mts", ".d.ts", ".d.mts", ".json")
os.environ.update({"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "core.fsmonitor", "GIT_CONFIG_VALUE_0": "false", "SEMIO_REPO_SELF_REINSTALL": "off", "SEMIO_REPO_CHANGES": "off"})
def declared(path):
    for script, declaration in ((".mjs", ".d.mts"), (".js", ".d.ts"), (".cjs", ".d.cts")):
        if path.endswith(script) and os.path.isfile(R + path[: -len(script)] + declaration): return path[: -len(script)] + declaration
    return path
def target(value):
    if isinstance(value, str): return value
    if isinstance(value, dict):
        for key in ("types", "import", "bun", "node", "default"):
            if key in value and target(value[key]): return target(value[key])
def package(name, overlay):
    parts = name.split("/"); head = "/".join(parts[:2] if name.startswith("@") else parts[:1]); folder = R + "node_modules/" + head
    if not os.path.islink(folder) or "/node_modules/" in os.path.realpath(folder) + "/": return None
    base = os.path.relpath(os.path.realpath(folder), os.path.realpath(R))
    manifest = json.load(open(R + base + "/package.json", encoding="utf8")); sub = "." + name[len(head):]
    exports = manifest.get("exports"); found = None
    if isinstance(exports, str): found = exports if sub == "." else None
    elif isinstance(exports, dict): found = target(exports.get(sub)) if any(k.startswith(".") for k in exports) else (target(exports) if sub == "." else None)
    found = found or (manifest.get("types") or manifest.get("main") if sub == "." else sub)
    return os.path.normpath(os.path.join(base, found)) if found else None
def walk(roots, overlay, stop=10**9):
    text = lambda path: open(overlay.get(path, R + path), encoding="utf8", errors="replace").read()
    exists = lambda path: path in overlay or os.path.isfile(R + path)
    seen = set(); queue = [path for path in roots if exists(path)]
    while queue and len(seen) <= stop:
        at = queue.pop()
        if at in seen: continue
        seen.add(at)
        if not at.endswith((".ts", ".tsx", ".mts", ".cts")): continue
        for match in SPECIFIER.finditer(text(at)):
            name = match[1] or match[2]
            path = os.path.normpath(os.path.join(os.path.dirname(at), name)) if name.startswith(".") or match[2] else (None if ":" in name else package(name, overlay))
            if path is None: continue
            path = declared(path)
            if not exists(path): path = next((path + end for end in SUFFIXES if exists(path + end)), path)
            if exists(path) and path.endswith(SUFFIXES) and path not in seen: queue.append(path)
    return seen
if __name__ == "__main__":
    for name in sys.argv[1:]:
        tree = S + name + "/tree/"; overlay = {os.path.relpath(os.path.join(d, f), tree): os.path.join(d, f) for d, _, fs in os.walk(tree) for f in fs if not f.startswith("._")}
        changed = sorted(p for p in overlay if p.endswith((".ts", ".tsx", ".mts")) and not p.endswith((".d.ts", ".d.mts")))
        known = sorted(p for p in overlay if p.endswith((".ts", ".tsx", ".mts", ".mjs")) and os.path.isfile(R + p))
        importers, note = [], ""
        if known:
            plan = subprocess.run(["repo", "typecheck", "--dry-run", "--language=en", "--", *known], capture_output=True, text=True, timeout=600)
            if plan.returncode: note = " IMPORTERS NOT READ: " + " ".join(plan.stderr.split())[:200]
            importers = [line[len("importer  "):] for line in plan.stdout.splitlines() if line.startswith("importer  ") and line.endswith((".ts", ".tsx", ".mts")) and not line.endswith((".d.ts", ".d.mts"))]
        began = time.time(); own = walk(changed, overlay); checked = walk(sorted({*changed, *importers}), overlay)
        print(f"{name}: changed {len(changed)} files load {len(own)}; with {len(importers)} importers {len({*changed, *importers})} checked files load {len(checked)} (walk {time.time() - began:.1f} s){note}", flush=True)
