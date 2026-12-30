"""🔒️ The `Cargo.lock` part of `peer-without-ureq.patch` and `network-framework.patch`, edited by package name so earlier turns may move the lock. Usage: python3 -I lock.py [repository root]"""
import pathlib, re, sys

CHANGES = {
    "semio-framework-repo-dashboard-console-kernel": ({"semio-framework-repo-fleet-http"}, {"ureq"}),
    "semio-framework-repo-fleet-http": ({"serde_json"}, set()),
    "semio-framework-repo-fleet-tls": ({"serde_json"}, set()),
}

path = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".") / "Cargo.lock"
blocks = path.read_text(encoding="utf-8").split("\n\n")
for name, (added, removed) in CHANGES.items():
    found = [at for at, block in enumerate(blocks) if f'\nname = "{name}"\n' in block + "\n"]
    if len(found) != 1:
        sys.exit(f"Cargo.lock: expected one package {name}, found {len(found)}")
    block = blocks[found[0]].rstrip("\n")
    listed = re.search(r"\ndependencies = \[\n(.*?)\n\]", block, re.S)
    names = {line.strip().strip(',').strip('"') for line in listed[1].split("\n")} if listed else set()
    names = sorted((names | added) - removed)
    head = block[:listed.start()] if listed else block
    tail = block[listed.end():] if listed else ""
    body = "\ndependencies = [\n" + "".join(f' "{entry}",\n' for entry in names) + "]" if names else ""
    end = "\n" if blocks[found[0]].endswith("\n") else ""
    blocks[found[0]] = head + body + tail + end
path.write_bytes("\n\n".join(blocks).encode("utf-8"))
