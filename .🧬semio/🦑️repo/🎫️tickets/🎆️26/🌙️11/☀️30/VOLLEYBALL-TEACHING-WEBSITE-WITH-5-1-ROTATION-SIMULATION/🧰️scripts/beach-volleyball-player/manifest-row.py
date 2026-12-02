"""🗂️ Puts the manifest row of the beach volleyball player (manifest-row.json, written by the generator) into the catalog manifest: one read,
one text splice of this row only (replacing an earlier row of the same id), one write; every other row keeps its bytes. python3 manifest-row.py"""
import json, pathlib, re
here = pathlib.Path(__file__).parent
manifest = here.parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json"
row = json.loads((here / "manifest-row.json").read_text())
block = "\n".join("    " + line for line in json.dumps(row, indent=2, ensure_ascii=False).splitlines())
text = manifest.read_text()
start = text.index('"entries": [')
found = re.search(r'\n    \{\n      "id": "%s",.*?\n    \}' % re.escape(row["id"]), text[start:], re.S)
if found:
    text = text[: start + found.start()] + "\n" + block + text[start + found.end():]
else:
    end = text.rindex("\n  ]")
    assert end > start
    text = text[:end] + ",\n" + block + text[end:]
json.loads(text)
manifest.write_text(text)
print("row", row["id"], "replaced" if found else "added")
