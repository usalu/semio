"""🩹 Drops every stanza of a package that a concurrent lock rewrite left twice in a Cargo.lock, so `cargo metadata --offline` regenerates it from its manifest.

Usage: lock-heal.py <Cargo.lock> <package-name> <backup-dir>
"""
import os, re, shutil, sys

path, name, backup = sys.argv[1:4]
os.makedirs(backup, exist_ok=True)
shutil.copy2(path, os.path.join(backup, "Cargo.lock"))
text = open(path, encoding="utf-8", newline="").read()
blocks = text.split("\n[[package]]\n")
kept = [blocks[0]] + [b for b in blocks[1:] if re.match(r'name = "' + re.escape(name) + r'"\r?\n', b) is None]
print(f"dropped {len(blocks) - len(kept)} stanzas of {name}")
open(path, "w", encoding="utf-8", newline="").write("\n[[package]]\n".join(kept))
