#!/usr/bin/env python3
"""📦️ Names the crates and targets that compile or embed the files of a patch, by following `mod`, `#[path]` and `include_str!`: python3 -I crates-of-patch.py <repository> <patch>  (Python 3.11 or newer)"""
import os, re, sys, tomllib
from pathlib import Path

root = Path(sys.argv[1]).resolve()
roots, seen = {}, set()
for manifest in (root / "🧰️framework/🛍️products/🦑️repo/🔨️modules").rglob("Cargo.toml"):
    try: document = tomllib.loads(manifest.read_text("utf-8"))
    except tomllib.TOMLDecodeError: continue
    for target in [document.get("lib", {}), *document.get("bin", []), *document.get("test", [])] if "package" in document else []:
        if target.get("path"):
            roots.setdefault(Path(os.path.normpath(manifest.parent / target["path"])), set()).add((document["package"]["name"], target.get("name", "lib")))


def walk(path, owner, own):
    if (path, owner) in seen or not path.is_file(): return
    seen.add((path, owner))
    text = path.read_text("utf-8", "replace")
    base = path.parent if own or path.name in ("🦀️.rs", "mod.rs") else path.parent / path.stem
    for spelled, module in re.findall(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', text):
        for child in ([path.parent / spelled, base / spelled] if spelled else [base / f"{module}.rs", base / module / "mod.rs"]):
            walk(Path(os.path.normpath(child)), owner, bool(spelled))
    seen.update((Path(os.path.normpath(path.parent / name)), owner) for name in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"', text))


for path, owners in roots.items():
    for owner in owners: walk(path, owner, True)
crates = set()
for name in sorted(set(re.findall(r"^\+\+\+ b/(\S.*?)(?:\t.*)?$", Path(sys.argv[2]).read_text("utf-8"), re.M))):
    owners = sorted(owner for path, owner in seen if path == root / name)
    crates |= {owner[0] for owner in owners}
    if owners or name.endswith((".rs", ".toml")): print(name[-62:], "->", *(":".join(owner) for owner in owners) or "?")
print("crates:", *sorted(crates))
