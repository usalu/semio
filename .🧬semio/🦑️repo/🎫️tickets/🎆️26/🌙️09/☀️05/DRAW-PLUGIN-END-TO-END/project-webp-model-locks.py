from pathlib import Path
import re, tomllib

stage = Path(__file__).parent / "🗑️generated/webp-model-fresh/tree"
paths = ["Cargo.lock", "✏️s/Cargo.lock", "✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock", "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock", "✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock", "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock", "✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock", "🌎️hub/Cargo.lock"]
model = "semio-s-artifact-draw-drawing-model"
webp = "semio-framework-pixels-webp"
turn = "semio-framework-pixels-decode-turn"
def parts(text):
    start = text.index("[[package]]")
    return text[:start], re.split(r"(?=\[\[package\]\])", text[start:])[:-1] if False else [x for x in re.split(r"(?=\[\[package\]\])", text[start:]) if x]
def name(block):
    return re.search(r"^name = \"([^\"]+)\"$", block, re.M).group(1)
_, root = parts((stage / paths[0]).read_text())
_, nested = parts((stage / paths[2]).read_text())
turn_block = next(x for x in root if name(x) == turn)
webp_block = next(x for x in nested if name(x) == webp)
for path in paths:
    file = stage / path
    prefix, blocks = parts(file.read_text())
    names = [name(x) for x in blocks]
    assert names.count(model) == 1 and names.count(webp) <= 1 and names.count(turn) <= 1
    target = blocks[names.index(model)]
    marker = chr(34) + "semio-framework-pixels" + chr(34) + ",\n"
    assert marker in target and webp not in target
    blocks[names.index(model)] = target.replace(marker, marker + "    " + chr(34) + webp + chr(34) + ",\n", 1)
    for key, block in ((turn, turn_block), (webp, webp_block)):
        if key not in names:
            index = next((i for i, existing in enumerate(names) if existing > key), len(names))
            blocks.insert(index, block); names.insert(index, key)
    output = prefix + "".join(blocks)
    parsed = tomllib.loads(output)
    packages = {x["name"]: x for x in parsed["package"]}
    assert webp in packages[model]["dependencies"]
    assert all(x in packages for x in (webp, turn, "semio-framework-pixels-raster", "semio-framework-value"))
    file.write_text(output)
    print(path)
