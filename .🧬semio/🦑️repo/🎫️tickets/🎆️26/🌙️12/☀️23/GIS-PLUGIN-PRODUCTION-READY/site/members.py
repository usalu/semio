"""🧹️ Drops the workspace members of the frozen copy whose manifests never reached this machine. Usage: python3 members.py <copy>"""
import os, re, sys
copy = os.path.expanduser(sys.argv[1])
for manifest in ("Cargo.toml", "🌎️hub/Cargo.toml", "🧰️framework/Cargo.toml", "✏️s/Cargo.toml"):
    path = os.path.join(copy, manifest)
    if not os.path.exists(path):
        continue
    text = open(path, encoding="utf8").read()
    head = re.search(r"^members\s*=\s*\[(.*?)^\]", text, re.M | re.S)
    if not head:
        continue
    kept = [line for line in head[1].split("\n") if not (found := re.match(r'\s*"([^"*]+)"', line)) or os.path.exists(os.path.join(os.path.dirname(path), found[1], "Cargo.toml"))]
    dropped = head[1].count("\n") + 1 - len(kept)
    if dropped:
        os.remove(path)
        open(path, "w", encoding="utf8").write(text[:head.start(1)] + "\n".join(kept) + text[head.end(1):])
    print(manifest, "dropped members:", dropped)
