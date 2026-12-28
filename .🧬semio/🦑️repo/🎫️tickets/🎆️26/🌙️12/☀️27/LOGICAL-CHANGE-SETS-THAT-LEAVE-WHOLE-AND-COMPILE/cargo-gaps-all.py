"""📦️ Follows members and path dependencies from EVERY tracked Cargo workspace (plugins, hub, tools, framework) and lists each Cargo.toml that is not on live, with the manifest that names it: `cargo-gaps.py` starts from two workspaces only. Exit 1: something is missing. Usage: python3 -I cargo-gaps-all.py"""
import os
import re
import subprocess
import sys

ROOT = "/Users/ueli/Documents/semio"


def named(manifest, text):
    text = re.sub(r"(?m)^\s*#.*$", "", text)
    paths = [p for p in re.findall(r'\bpath\s*=\s*"([^"]+)"', text) if not p.endswith(".rs")]
    members = re.search(r"(?ms)^members\s*=\s*\[(.*?)\]", text)
    paths += [p for p in re.findall(r'"([^"]+)"', members.group(1)) if "*" not in p] if members else []
    return [os.path.normpath(os.path.join(os.path.dirname(manifest), p, "Cargo.toml")) for p in paths]


def main():
    os.chdir(ROOT)
    tracked = subprocess.run(["git", "-c", "core.quotepath=off", "ls-files", "-z", "--", "*Cargo.toml"], stdout=subprocess.PIPE).stdout.decode("utf8").split("\0")
    texts = {m: open(m, encoding="utf8").read() for m in tracked if m and "/🎫" not in m and os.path.exists(m)}
    todo, seen, missing = [(m, "root") for m, t in texts.items() if "[workspace]" in t], set(), {}
    roots = len(todo)
    while todo:
        manifest, by = todo.pop()
        if manifest in seen:
            continue
        seen.add(manifest)
        if not os.path.exists(manifest):
            missing[manifest] = by
            continue
        todo += [(n, manifest) for n in named(manifest, texts.get(manifest) or open(manifest, encoding="utf8").read())]
    print(roots, "workspaces,", len(seen), "manifests followed,", len(missing), "missing", file=sys.stderr)
    for manifest, by in sorted(missing.items()):
        print(manifest + "\t" + by)
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
