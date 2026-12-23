"""🩹️ Fixes the faults the verification found in the content snapshot: a reused proto field and three undeclared crate edges."""
ROOT = "/private/tmp/r5"
RASTER = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"
X = f"{RASTER}/🏅️standards/🔖️1/🪆️subsets/✳️any"


def edit(path, old, new):
    with open(f"{ROOT}/{path}", encoding="utf-8", newline="") as file:
        text = file.read()
    assert text.count(old) == 1, (path, old, text.count(old))
    with open(f"{ROOT}/{path}", "w", encoding="utf-8", newline="") as file:
        file.write(text.replace(old, new))


def lock(package, added):
    path = f"{ROOT}/{RASTER}/Cargo.lock"
    with open(path, encoding="utf-8", newline="") as file:
        blocks = file.read().split("\n[[package]]\n")
    found = [index for index, block in enumerate(blocks) if block.startswith(f'name = "{package}"\n')]
    assert len(found) == 1, (package, found)
    head, rest = blocks[found[0]].split("dependencies = [\n", 1)
    rows, tail = rest.split("]\n", 1)
    rows = sorted(set(rows.splitlines()) | {f' "{name}",' for name in added}, key=lambda row: row.strip(' ",').split(" "))
    blocks[found[0]] = head + "dependencies = [\n" + "\n".join(rows) + "\n]\n" + tail
    with open(path, "w", encoding="utf-8", newline="") as file:
        file.write("\n[[package]]\n".join(blocks))


edit(f"{X}/🧬️schema/🔺️diff/🛰️.proto", "optional RasterLayerStyleChange layer_style = 17;", "optional RasterLayerStyleChange layer_style = 18;")
edit(f"{X}/✏️editor/🎮️commands/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml", "semio-s-artifact-raster-raster-mutations-pixels = { workspace = true }\n", "semio-s-artifact-raster-raster-mutations-pixels = { workspace = true }\nsemio-s-artifact-raster-raster-opaque-coverage = { workspace = true }\n")
edit(f"{X}/🚪️io/🖼️media-bridge/📦️packages/🦀️rust/Cargo.toml", "semio-framework-pixels = { workspace = true }\n", "semio-framework-pixels = { workspace = true }\nsemio-framework-pixels-colour = { workspace = true }\nsemio-framework-pixels-layer-style-render = { workspace = true }\n")
lock("semio-s-artifact-raster-raster-command-tests", ["semio-s-artifact-raster-raster-opaque-coverage"])
lock("semio-s-artifact-raster-raster-io-media-bridge", ["semio-framework-pixels-colour", "semio-framework-pixels-layer-style-render"])
