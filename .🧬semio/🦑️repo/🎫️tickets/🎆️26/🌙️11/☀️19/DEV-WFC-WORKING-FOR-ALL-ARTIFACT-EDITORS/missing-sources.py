"""🧩️ Lists Rust modules and relative TypeScript imports that a set of crates or folders refers to but the tree lacks."""
import json
import os
import re
import sys


def rust(metadata, needle):
    packages = {p["id"]: p for p in metadata["packages"]}
    edges = {n["id"]: n["dependencies"] for n in metadata["resolve"]["nodes"]}
    stack = [i for i, p in packages.items() if needle in p["name"] and not p["source"]]
    seen = set(stack)
    while stack:
        for target in edges.get(stack.pop(), []):
            if target not in seen:
                seen.add(target)
                stack.append(target)
    own = [packages[i] for i in seen if not packages[i]["source"]]
    files, missing = set(), {}
    queue = [(t["src_path"], p["name"]) for p in own for t in p["targets"]]
    while queue:
        path, origin = queue.pop()
        if path in files:
            continue
        files.add(path)
        if not os.path.exists(path):
            missing[path] = origin
            continue
        text = open(path, encoding="utf-8").read()
        references = re.findall(r'#\[path\s*=\s*"([^"]+\.rs)"\]\s*(?:#\[[^\n\]]*(?:\[[^\]]*\][^\n\]]*)*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;', text)
        references += re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)', text)
        for reference in references:
            target = os.path.normpath(os.path.join(os.path.dirname(path), reference))
            if target.endswith(".rs"):
                queue.append((target, path))
            elif not os.path.exists(target):
                missing[target] = path
    return len(own), len(files), missing


def typescript(root):
    files, missing = 0, {}
    for folder, folders, names in os.walk(root):
        folders[:] = [f for f in folders if f not in ("node_modules", "dist")]
        for name in names:
            if not name.endswith((".ts", ".tsx")):
                continue
            files += 1
            path = os.path.join(folder, name)
            text = open(path, encoding="utf-8").read()
            for reference in re.findall(r'(?:from|import)\s*\(?\s*"(\.{1,2}/[^"]+)"', text):
                target = os.path.normpath(os.path.join(folder, reference.split("?")[0]))
                if os.path.splitext(target)[1] and not os.path.exists(target):
                    missing[target] = path
    return files, missing


crates, sources, gaps = rust(json.load(open(sys.argv[1])), sys.argv[2])
print(f"rust: {crates} crates, {sources} files, {len(gaps)} missing")
for target, user in sorted(gaps.items()):
    print("  ", os.path.relpath(target), "<-", os.path.relpath(user) if os.path.isabs(user) else user)
for root in sys.argv[3:]:
    count, gaps = typescript(root)
    print(f"typescript: {count} files under {root[-40:]}, {len(gaps)} missing")
    for target, user in sorted(gaps.items()):
        print("  ", target, "<-", user)
