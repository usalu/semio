"""🩹️ Takes a fix that live already has into a frozen candidate: `amend.py NAME PATH OLD NEW` replaces one exact text in the
base and the landed side, wherever it is, of that file and freezes the candidate again."""
import json, pathlib, shutil, sys
import freeze, land

name, path, old, new = sys.argv[1:5]
base, after = land.trees(name)
found = 0
for side in (base, after):
    text = side[path].decode()
    assert text.count(old) <= 1, (name, path, text.count(old))
    found += text.count(old)
    side[path] = text.replace(old, new).encode()
assert found, (name, path, "neither side holds the text")
for folder, files in (("base", base), ("new", after)):
    shutil.rmtree(freeze.OUT / folder, ignore_errors=True)
    for file, content in files.items():
        (freeze.OUT / folder / file).parent.mkdir(parents=True, exist_ok=True)
        (freeze.OUT / folder / file).write_bytes(content)
(freeze.OUT / "manifest.json").write_text(json.dumps({"files": sorted(set(base) | set(after)), "amended": name}, ensure_ascii=False) + "\n", encoding="utf-8")
freeze.freeze(name)
