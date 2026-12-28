from pathlib import Path
import os, re, sys
source = Path(sys.argv[1]).resolve()
scopes = (
 "🧰️framework/🔨️modules",
 "🧰️framework/🛍️products/💻️os/🔨️modules",
 "✏️s/🔌️plugins/🧱️block",
 "✏️s/🔌️plugins/🧩️puzzle",
 "✏️s/🔌️plugins/🗄️stdio",
 "🌎️hub/🧩️compositions/🧱️block",
)
edge = re.compile(r'^\s*#\[path\s*=\s*"([^"]+\.rs)"\]\s*\n\s*(?:(?:pub(?:\([^)]*\))?)\s+)?mod\s+([A-Za-z0-9_]+)\s*;', re.M)
read = 0
edges = 0
missing = []
for scope in scopes:
    for root,dirs,files in os.walk(source / scope):
        dirs[:] = [d for d in dirs if d not in ("node_modules", "target", ".cache", ".git")]
        for name in files:
            if not name.endswith(".rs"):
                continue
            p = Path(root) / name
            read += 1
            text = p.read_text(errors="replace")
            for match in edge.finditer(text):
                value, module = match.groups()
                ref = Path(os.path.normpath(p.parent / value))
                edges += 1
                if not ref.is_file():
                    missing.append((str(p.relative_to(source)), text.count("\n", 0, match.start())+1, module, os.path.relpath(ref, source)))
print({"files":read, "explicit_edges":edges, "missing_candidates":len(missing)})
if len(sys.argv) > 2:
    import json
    Path(sys.argv[2]).write_text(json.dumps(sorted(set(missing)), ensure_ascii=False))
else:
    for row in sorted(set(missing))[:60]:
        print(*row, sep=" | ")
