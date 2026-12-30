"""🔒️ Exit 0 when the lock of a workspace can change with the changed files: a crate it locks has another dependency list now, or one of its own manifests changed. Usage: python3 lock-needed.py <base> <tree> <workspace> <changed files list>"""
import os, re, sys

base, tree, workspace, listed = sys.argv[1:]
lock = open(os.path.join(tree, workspace, "Cargo.lock"), encoding="utf-8").read()
locked = set(re.findall(r'^name = "(.*?)"', lock, re.M))


def edges(path):
    try:
        text = open(path, encoding="utf-8").read()
    except OSError:
        return None, set()
    name = re.search(r'^\[package\][^\[]*?^name = "(.*?)"', text, re.M | re.S)
    found, section = set(), ""
    for line in text.splitlines():
        if line.startswith("["):
            section = line
            if "dependencies." in section:
                found.add((section, ""))
        elif "dependencies" in section and "=" in line:
            found.add((section, re.split(r"[.= ]", line.strip(), maxsplit=1)[0]))
    return (name.group(1) if name else None), found


for file in sorted(set(open(listed, encoding="utf-8").read().split("\n"))):
    if not file.endswith("Cargo.toml"):
        continue
    name, now = edges(os.path.join(tree, file))
    if now != edges(os.path.join(base, file))[1] and (name in locked or os.path.dirname(file) == workspace.lstrip(".")):
        sys.exit(0)
sys.exit(1)
