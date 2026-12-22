"""🩹 Restores the dependency edges the layout component needs whenever a manifest was reset under its split sources. Run from the repository root; a second run changes nothing."""
import os, re
P = "🧰️framework/🔨️modules/🔲️pixels"; I = P + "/🖼️image/📥️decode"; V = I + "/🧬️vp8l"; R = "/📦️packages/🦀️rust"
L = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout"; Y = L + "/🏅️standards/🔖️1/🪆️subsets/✳️any"; E = Y + "/✏️editor/⚙️engine"; H = "🌎️hub/🧩️compositions/📏️layout"
VALUE = "🧰️framework/🔨️modules/🌱️value"
GEOMETRY = "semio-s-artifact-layout-layout-io-step-background-geometry"
OWN = {
    P + "/🎞️codecs" + R: {"semio-framework-2d-retire": "🧰️framework/🔨️modules/◻️2d/🧹️retire", "semio-framework-pixels-raster": P + "/🖼️image/🧱️raster", "semio-framework-pixels-png": P + "/📷️png", "semio-framework-pixels-jpeg": P + "/📸️jpeg/📥️decode", "semio-framework-pixels-image": I},
    V + R: {"semio-framework-pixels-vp8l-huffman": V + "/🎼️huffman", "semio-framework-value": VALUE},
    V + "/🎼️huffman" + R: {"semio-framework-value": VALUE, "semio-framework-value-persistent": VALUE + "/📋️list/🔗️persistent"},
    V + "/🎨entropy" + R: {"semio-framework-pixels-vp8l": V, "semio-framework-value": VALUE},
    V + "/🎞️job" + R: {"semio-framework-pixels-raster": P + "/🖼️image/🧱️raster", "semio-framework-pixels-vp8l": V, "semio-framework-value": VALUE},
}
SHARED = [
    ("🌎️hub/Cargo.toml", "workspace.dependencies", "semio-s-artifact-layout-original-body", f'{{ path = "../{L}/🔎️original-body{R}" }}'),
    (H + R + "/Cargo.toml", "dependencies", "semio-s-artifact-layout-original-body", "{ workspace = true }"),
    (L + "/🔎️original-body" + R + "/Cargo.toml", "dependencies", "semio-framework-schema-composition", "{ workspace = true }"),
    (Y + "/🚪️io" + R + "/Cargo.toml", "dependencies", GEOMETRY, "{ workspace = true }"),
    (L + R + "/Cargo.toml", "dev-dependencies", "semio-framework-value", "{ workspace = true }"),
    (E + "/📤️export/🧱️primitives" + R + "/Cargo.toml", "dev-dependencies", "semio-framework-pixels", "{ workspace = true }"),
    (E + "/🎬️scene/🧵️text-engine" + R + "/Cargo.toml", "dev-dependencies", "semio-framework-value-clone-source-testing", '{ path = "%s" }' % os.path.relpath(VALUE + "/🧬️retained-clone/🔗️source/🧪️testing" + R, E + "/🎬️scene/🧵️text-engine" + R)),
]
def section(text, name): return re.search(rf"(?ms)^\[{re.escape(name)}\]\n(.*?)(?=^\[|\Z)", text)
def write(path, before, after):
    if after != before: open(path, "w", encoding="utf8").write(after); print("restored", path)
for folder, edges in OWN.items():
    path = folder + "/Cargo.toml"; before = after = open(path, encoding="utf8").read()
    if os.path.isfile(folder + "/🦀️.rs"): after = re.sub(r'(?m)^path = "(?:\.\./\.\./)?🦀️\.rs"$', 'path = "🦀️.rs"', after)
    body = "".join(f'{name} = {{ path = "{os.path.relpath(target + R, folder)}" }}\n' for name, target in edges.items())
    if set(re.findall(r"(?m)^([\w-]+) = ", section(after, "dependencies")[1])) != set(edges): after = after.replace(section(after, "dependencies")[0], f"[dependencies]\n{body}\n")
    if "codecs" in folder:
        after = re.sub(r"(?m)^testkit = \[.*\]$", 'testkit = ["semio-framework-pixels-png/testkit", "semio-framework-pixels-jpeg/testkit", "semio-framework-pixels-image/testkit"]', after)
        after = after.replace(section(after, "dev-dependencies")[0], "").rstrip("\n") + "\n" if section(after, "dev-dependencies") else after
    write(path, before, after)
path = I + R + "/Cargo.toml"; before = open(path, encoding="utf8").read()
write(path, before, re.sub(r"(?m)^semio-framework-pixels-vp8l-job = .*\n", "", before))
for path, name, crate, value in SHARED:
    before = open(path, encoding="utf8").read()
    if re.search(rf"(?m)^{crate}(?: = |\.workspace)", section(before, name)[1] if section(before, name) else ""): continue
    write(path, before, before.replace(f"[{name}]\n", f"[{name}]\n{crate} = {value}\n", 1) if section(before, name) else before.rstrip("\n") + f"\n\n[{name}]\n{crate} = {value}\n")
path = L + "/Cargo.toml"; before = open(path, encoding="utf8").read()
if f"[workspace.dependencies.{GEOMETRY}]" not in before: write(path, before, before.rstrip("\n") + f'\n\n[workspace.dependencies.{GEOMETRY}]\npath = "{os.path.relpath(Y, L)}/🚪️io/🔀️interchange/📐️step/🖍️background/📐️geometry{R}"\n')
path = "🌎️hub/Cargo.lock"; before = open(path, encoding="utf8").read(); head, *blocks = before.split("[[package]]\n")
blocks[-1] += "\n"
write(path, before, head + "[[package]]\n".join([""] + list(dict.fromkeys(blocks)))[:-1])
