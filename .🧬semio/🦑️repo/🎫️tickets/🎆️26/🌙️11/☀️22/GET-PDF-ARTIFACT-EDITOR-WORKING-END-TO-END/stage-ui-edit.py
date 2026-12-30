import pathlib, sys
T = pathlib.Path("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END")
tree = T / "STAGE-UI/tree"
B = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/"
def edit(path, old, new, count=1):
    file = tree / (path if path.startswith("🧰️") else B + path)
    text = file.read_text()
    found = text.count(old)
    if found != count:
        raise SystemExit(f"{path}: {found} != {count}: {old[:80]!r}")
    file.write_text(text.replace(old, new))
