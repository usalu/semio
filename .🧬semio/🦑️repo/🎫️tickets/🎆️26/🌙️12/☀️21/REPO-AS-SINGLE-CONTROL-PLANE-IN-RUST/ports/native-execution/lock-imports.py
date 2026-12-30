#!/usr/bin/env python3
"""🔦️ Names every source file that mentions, as a module, a package that leaves the top level: python3 -I lock-imports.py <old lock> <new lock> <repository>"""
import json, os, re, sys

load = lambda path: json.loads(re.sub(r",(\s*[}\]])", r"\1", open(path, encoding="utf-8").read()))
old, new, root = load(sys.argv[1]), load(sys.argv[2]), sys.argv[3]
top = lambda lock: {key: entry[0] for key, entry in lock["packages"].items() if re.fullmatch(r"(@[^/]+/)?[^/]+", key)}
a, b = top(old), top(new)
gone = sorted(set(a) - set(b))
print("top level:", len(a), "->", len(b), "; gone", len(gone), "; new", sorted(set(b) - set(a)), "; other version", sorted(k for k in b if k in a and a[k] != b[k]))
skip = {"node_modules", ".cache", ".git", "dist", "target", ".nx", "🗑️generated", "generated", "__pycache__", ".venv", "🎫️tickets", ".next", "out"}
word = re.compile(r"""(?:from|import|require|require\.resolve|import\.meta\.resolve|resolve|mock|module)\s*\(?\s*["'`]((?:@[a-z0-9._~-]+/)?[a-z0-9._~-]+)(/[^"'`\s]*)?["'`]""", re.I)
names, hits, count = set(gone), {}, 0
for folder, folders, files in os.walk(root):
    folders[:] = [name for name in folders if name not in skip and not os.path.islink(os.path.join(folder, name))]
    for file in files:
        path = os.path.join(folder, file)
        if not re.search(r"\.(?:[cm]?[jt]sx?|vue|svelte|astro|mdx)$", file) or os.path.islink(path) or os.path.getsize(path) > 3_000_000:
            continue
        count += 1
        text = open(path, encoding="utf-8", errors="replace").read()
        for match in word.finditer(text):
            if match[1] in names:
                hits.setdefault(match[1], set()).add(f"{os.path.relpath(path, root)}:{text.count(chr(10), 0, match.start()) + 1}")
print(count, "source files read;", len(hits), "of the gone packages are named as a module")
for name in sorted(hits):
    rows = sorted(hits[name])
    print(f"  {name} ({len(rows)})")
    for row in rows[:12]:
        print("     ", row)
