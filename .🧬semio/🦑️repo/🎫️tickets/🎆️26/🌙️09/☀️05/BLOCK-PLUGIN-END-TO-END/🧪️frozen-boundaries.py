from pathlib import Path
import hashlib
import re
root = Path("🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout")
expected = {
 "🦀️.rs":"5c1eb8bb79f1398da11697b303faa2e6b0a50da0cfe65f81c509586e86f68019",
 "frozen-column-origin.rs":"a23ea9256505e159bb573a344062687d320eb3f3237b1309a006293c75b68654",
 "frozen-row-clip.rs":"00a7d6d69acacc3e3e2fde79316805fa449389e5794dc91e4f8a6b186068eaa1",
 "frozen-column-origin-test.rs":"1ee5a8e5da30035bf86dc6e34e26944b59da4643e4eb514c4ad0181837062ff1",
 "frozen-row-clip-test.rs":"0564d0f2e3f92000e7a8a3d40aef088bf19d0122f9b0026c16de7af35e14c760",
 "frozen-column-origin.tsv":"70e53d8af906e892f2f69d43d1672d5f13db7d0763bfd1ff804142b7ae8d3ec4",
 "frozen-row-clip.tsv":"e9122640753d5e685e55140b14ceb90c2d6c2f4e1678fa43a8f36f3a58bb7856"}
for name, digest in expected.items():
 assert hashlib.sha256((root/name).read_bytes()).hexdigest() == digest, name
for name in ("frozen-column-origin.rs", "frozen-row-clip.rs", "frozen-column-origin-test.rs", "frozen-row-clip-test.rs"):
 source=(root/name).read_text()
 for pair in re.findall(r"#\[path\s*=\s*\"([^\"]+)\"\]|include(?:_str|_bytes)?!\(\s*\"([^\"]+)\"", source):
  relative=next(item for item in pair if item)
  assert (root/relative).is_file(), relative
print("frozen modules, test mounts and fixtures match authenticated bytes; no Rust execution")
