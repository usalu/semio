"""Renames the identities of the six norm families that change plugin. Usage: rename-identities.py <tree> [--write]"""
import os, re, sys, collections
tree, write = sys.argv[1], "--write" in sys.argv
NEW = {"din4108": "energy", "din16798": "energy", "iso16757": "product-data", "vdi3805": "product-data", "en1997": "eurocode-ground", "en1998": "eurocode-ground"}
OLD = {"din4108": "norm", "din16798": "norm", "iso16757": "norm", "vdi3805": "norm", "en1997": "norm-eurocode", "en1998": "norm-eurocode"}
rules = []
for family, owner in NEW.items():
    old, new = OLD[family], "norm-" + owner
    u = lambda text: text.replace("-", "_")
    rules += [(rf"semio\.s\.{u(old)}\.{family}(?![0-9a-z])", f"semio.s.{u(new)}.{family}"), (rf"(?<![a-z0-9_.-])s\.{old}\.{family}(?![0-9a-z])", f"s.{new}.{family}"), (rf"(?<![a-z0-9_-])s/{old}/{family}(?![0-9a-z])", f"s/{new}/{family}")]
rules = [(re.compile(a.encode()), b.encode()) for a, b in rules]
SKIP = {"node_modules", "target", ".cache", ".git", "🎫️tickets", "🗑️generated"}
counts, files = collections.Counter(), []
for root in ["✏️s", "🌎️hub", "🧰️framework", "🏢️semio-tech", "🧪️tests", ".storybook"]:
    for directory, names, leaves in os.walk(os.path.join(tree, root)):
        names[:] = [name for name in names if name not in SKIP]
        for leaf in leaves:
            path = os.path.join(directory, leaf)
            if os.path.islink(path): continue
            try: data = open(path, "rb").read()
            except OSError: continue
            if b"\0" in data or b"norm" not in data: continue
            text = data
            for index, (pattern, value) in enumerate(rules):
                text, n = pattern.subn(value, text)
                counts[value.decode()] += n
            if text != data:
                files.append(path)
                if write:
                    with open(path + ".split-new", "wb") as handle: handle.write(text)
                    os.chmod(path + ".split-new", os.stat(path).st_mode)
                    os.replace(path + ".split-new", path)
print(len(files), "files", "written" if write else "would change"); [print(n, value) for value, n in counts.items()]
