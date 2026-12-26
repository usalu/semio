#!/usr/bin/env python3
"""🧾️ Says which files of a source tree changed between two moments, by content: python3 view-digest.py write [<tree>] keeps
the SHA-256 of every source file; python3 view-digest.py compare [<tree>] reads the tree again and names what was added,
removed or changed since, and exits 1 then. One file at a time; default tree .cache/live-tree/view."""
import hashlib, os, pathlib, sys

ticket = pathlib.Path(__file__).resolve().parent
tree = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else ticket.parents[6] / ".cache/live-tree/view").resolve()
held = ticket / f"🗑️generated/view-digest-{tree.name}.tsv"
SKIP = {"target", "node_modules", ".git", ".cache", "dist", "dist-ci", ".🧬semio", "🤖️generated", "🗑️generated", "🧩️catalog"}
ENDINGS = (".rs", ".ts", ".tsx", ".json", ".toml", ".wit", ".lock", ".mjs", ".js", ".py", ".sql")


def digests():
    for base, folders, names in os.walk(tree):
        folders[:] = sorted(folder for folder in folders if folder not in SKIP)
        for name in sorted(names):
            path = os.path.join(base, name)
            if name.endswith(ENDINGS) and os.path.isfile(path):
                digest = hashlib.sha256()
                with open(path, "rb") as handle:
                    for block in iter(lambda: handle.read(1 << 20), b""):
                        digest.update(block)
                yield os.path.relpath(path, tree), digest.hexdigest()


now = dict(digests())
whole = hashlib.sha256("".join(f"{name}\t{value}\n" for name, value in sorted(now.items())).encode()).hexdigest()
if sys.argv[1] == "write":
    held.write_text("".join(f"{value}\t{name}\n" for name, value in sorted(now.items())))
    print(f"{len(now)} files, digest of the whole {whole[:16]}")
else:
    before = {name: value for value, name in (line.split("\t", 1) for line in held.read_text().split("\n") if line)}
    changes = [(kind, name) for kind, names in (("added", now.keys() - before.keys()), ("removed", before.keys() - now.keys()), ("changed", {name for name in now.keys() & before.keys() if now[name] != before[name]})) for name in sorted(names)]
    print(f"{len(now)} files, digest of the whole {whole[:16]}; {len(changes)} differ")
    for kind, name in changes:
        print(kind, name)
    sys.exit(1 if changes else 0)
