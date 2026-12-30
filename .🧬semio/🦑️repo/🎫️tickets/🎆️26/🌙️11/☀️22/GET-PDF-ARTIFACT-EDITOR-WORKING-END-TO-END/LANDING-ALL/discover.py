#!/usr/bin/env python3
"""🔭️ Finds the TypeScript tests that reach a file changed by the rehearsed patches: `python3 -I discover.py [--work <folder>]`.

Reads `base` and `all`, writes `<work>/discovery.json`: for each test file its distance (1 = a patched test or a direct importer) and the changed file that reaches it.
"""
import json, os, re, sys
from collections import deque
from pathlib import Path

WORK = Path(sys.argv[sys.argv.index("--work") + 1] if "--work" in sys.argv else "/private/tmp/claude-501/s/646697236898/scratchpad/rehearsal")
ROOTS = ["🧰️framework", "✏️s", "🌎️hub", "🧪️tests"]
SOURCE = (".ts", ".tsx", ".mts", ".js", ".mjs")
SPECIFIER = re.compile(r"""(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|\brequire\s*\(\s*|new URL\(\s*)(["'`])([^"'`\n]+?)\1""")
LITERAL = re.compile(r"""(["'`])([^"'`\n]{3,300}?(?:\.(?:ts|tsx|json)|🟦️\.tsx?|🔣️\.json))\1""")
TESTCALL = re.compile(r"""(?m)^\s*(?:test|it|describe)(?:\.\w+)*\s*(?:\(|\.each)""")


def walk(root):
    for top in ROOTS:
        for folder, directories, names in os.walk(root / top):
            directories[:] = [d for d in directories if d not in ("node_modules", "🗑️generated", "dist", "target") and not os.path.islink(os.path.join(folder, d))]
            for name in names:
                if name.endswith(SOURCE) and not name.endswith(".d.ts"):
                    yield os.path.join(folder, name)


def packages(root):
    found = {}
    for top in ROOTS:
        for folder, directories, names in os.walk(root / top):
            directories[:] = [d for d in directories if d != "node_modules" and not os.path.islink(os.path.join(folder, d))]
            if "package.json" in names:
                try:
                    data = json.loads(Path(folder, "package.json").read_text())
                except ValueError:
                    continue
                if data.get("name"):
                    found[data["name"]] = (folder, data)
    return found


def candidates(path):
    path = os.path.normpath(path)
    yield path
    for suffix in (".ts", ".tsx", "/🟦️.ts", "/🟦️.tsx", "/index.ts", "/index.tsx", "/📜️script.ts"):
        yield path + suffix
    if path.endswith(".js"):
        yield path[:-3] + ".ts"
        yield path[:-3] + ".tsx"


def target_of(entry):
    if isinstance(entry, str):
        return entry
    if isinstance(entry, dict):
        for key in ("bun", "import", "browser", "default", "node", "types"):
            if key in entry and (found := target_of(entry[key])):
                return found
    return None


def bare(specifier, known):
    parts = specifier.split("/")
    name = "/".join(parts[:2]) if specifier.startswith("@") else parts[0]
    if name not in known:
        return []
    folder, data = known[name]
    sub = "." + specifier[len(name):]
    exports = data.get("exports")
    if isinstance(exports, dict) and any(k.startswith(".") for k in exports):
        if sub in exports:
            target = target_of(exports[sub])
            return [os.path.join(folder, target)] if target else []
        for key, value in exports.items():
            if "*" in key:
                head, tail = key.split("*", 1)
                if sub.startswith(head) and sub.endswith(tail) and (target := target_of(value)):
                    return [os.path.join(folder, target.replace("*", sub[len(head):len(sub) - len(tail)]))]
        return []
    if sub == ".":
        return [os.path.join(folder, target_of(exports) or data.get("module") or data.get("main") or "index.ts")]
    return [os.path.join(folder, sub)]


def is_test(path, text):
    name = os.path.basename(path)
    marked = ".test." in name or ".spec." in name or "/🧪️tests/" in path or "/🧪️testing/" in path or "bun:test" in text or 'from "vitest"' in text
    return marked and (bool(TESTCALL.search(text)) or ".test." in name or "import.meta.vitest" in text or re.search(r"export (?:async )?function register\w+", text) is not None)


def graph(root, changed):
    """🕸️ Reverse dependencies of one copy: imported or named file -> files that import or name it."""
    known, files, reverse, tests = packages(root), {}, {}, {}
    for path in walk(root):
        files[path] = Path(path).read_text(encoding="utf-8", errors="replace")
    wanted = {str(root / c) for c in changed}
    tails = {}
    for c in changed:
        parts = c.split("/")
        tails.setdefault("/".join(parts[-2:]), []).append(str(root / c))
    for path, text in files.items():
        folder = os.path.dirname(path)
        for match in SPECIFIER.finditer(text):
            specifier = match.group(2).split("?")[0]
            paths = [os.path.join(folder, specifier)] if specifier.startswith(".") else bare(specifier, known)
            for start in paths:
                hit = next((c for c in candidates(start) if c in files or c in wanted or os.path.isfile(c)), None)
                if hit:
                    reverse.setdefault(hit, set()).add(path)
                    break
        for match in LITERAL.finditer(text):
            literal = match.group(2)
            hit = os.path.normpath(os.path.join(folder, literal))
            if hit not in wanted:
                hit = os.path.normpath(os.path.join(str(root), literal))
            if hit in wanted:
                reverse.setdefault(hit, set()).add(path)
                continue
            for tail, owners in tails.items():
                if literal.endswith(tail):
                    for owner in owners:
                        if os.path.commonpath([owner, path]).count("/") >= str(root).count("/") + 5:
                            reverse.setdefault(owner, set()).add(path)
        if is_test(path, text):
            tests[path] = text
    return files, reverse, tests


def main():
    records = json.loads((WORK / "apply.json").read_text())
    changed = sorted({name for r in records if not r.get("checkOnly") and r["status"] == "applied" for _, name in r["files"] if name.endswith((".ts", ".tsx", ".json"))})
    result = {"changed": changed, "tests": {}}
    for label in ("base", "all"):
        root = WORK / label
        files, reverse, tests = graph(root, changed)
        seen = {str(root / c): (0, c) for c in changed}
        queue = deque(seen)
        while queue:
            node = queue.popleft()
            depth, origin = seen[node]
            for user in reverse.get(node, ()):
                if user not in seen:
                    seen[user] = (depth + 1, origin)
                    queue.append(user)
        for path in tests:
            if path in seen:
                relative = os.path.relpath(path, root)
                depth, origin = seen[path]
                entry = result["tests"].setdefault(relative, {"in": [], "depth": max(depth, 1), "via": origin})
                entry["in"].append(label)
                entry["depth"] = min(entry["depth"], max(depth, 1))
    (WORK / "discovery.json").write_text(json.dumps(result, ensure_ascii=False, indent=1))
    by = {}
    for entry in result["tests"].values():
        by[entry["depth"]] = by.get(entry["depth"], 0) + 1
    print(f"changed files {len(changed)}; tests reached {len(result['tests'])}; by distance {dict(sorted(by.items()))}")


main()
