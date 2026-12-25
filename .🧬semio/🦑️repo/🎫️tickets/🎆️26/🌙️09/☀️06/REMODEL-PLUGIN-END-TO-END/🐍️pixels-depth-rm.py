# 🌫️ Adds the depth/mask PNG functions of 🩹️pixels-depth.patch (encode_png_gray8, inflate_zlib, decode_png_samples, PngSamples, the
# chunk-bound fix) and their re-exports to a framework pixels copy that may lag live: hunks are placed by context, idempotent, and it
# fails when a function is missing afterwards. Usage (repo root): python3 -I <this file> <framework copy root>
import pathlib, re, sys

root = pathlib.Path(sys.argv[1])
patch = pathlib.Path(__file__).with_name("🩹️pixels-depth.patch").read_text()
base = "🧰️framework/🔨️modules/🔲️pixels/"
NAMES = "encode_png_gray16, encode_png_gray8, inflate_zlib, decode_png_samples, PngSamples"
ADDED = ["encode_png_gray8", "inflate_zlib", "decode_png_samples", "PngSamples"]

files = {}
for line in patch.splitlines(True):
    if line.startswith("+++ b/"):
        hunks = files.setdefault(line[6:].strip(), [])
    elif line.startswith("@@"):
        hunks.append([])
    elif not line.startswith(("--- ", "+++ ")):
        hunks[-1].append(line)

for part, hunks in files.items():
    target = root / part
    text = target.read_text()
    for hunk in hunks:
        groups, before, index = [], [], 0
        while index < len(hunk):
            if hunk[index][0] == " ":
                before.append(hunk[index][1:])
                index += 1
                continue
            removed, added = [], []
            while index < len(hunk) and hunk[index][0] in "+-":
                (removed if hunk[index][0] == "-" else added).append(hunk[index][1:])
                index += 1
            groups.append(("".join(before[-6:]), "".join(removed), "".join(added)))
            before += added
        for context, removed, added in groups:
            if added in text:
                continue
            if removed and removed in text:
                text = text.replace(removed, added, 1)
                continue
            anchor = context
            while anchor and anchor not in text:
                anchor = "".join(anchor.splitlines(True)[1:])
            if removed or not anchor:
                sys.exit(f"cannot place a hunk in {part}")
            text = text.replace(anchor, anchor + added, 1)
    target.write_text(text)

for part in ["📦️packages/🦀️rust/🦀️.rs", "🎞️codecs/📦️packages/🦀️rust/🦀️.rs"]:
    target = root / (base + part)
    text = target.read_text()
    if "encode_png_gray8" not in text:
        text = text.replace("encode_png_gray16", NAMES)
        target.write_text(text)
    missing = [name for name in ADDED if not re.search(rf"\b{name}\b", text)]
    if missing:
        sys.exit(f"{part} does not export {missing}")
crate = root / (base + "📷️png/🦀️.rs")
text = crate.read_text()
if "const MAXIMUM_ROW_ENCODE_SIDE" not in text:
    anchor = next(line for line in text.splitlines(True) if line.startswith(("use ", "const ", "mod ", "#[path")))
    crate.write_text(text.replace(anchor, "const MAXIMUM_ROW_ENCODE_SIDE: u32 = 16_384;\n" + anchor, 1))

core = (root / (base + "📤️png-encoding-core/🦀️.rs")).read_text() + (root / (base + "🧱️png-chunks-and-header/🦀️.rs")).read_text()
missing = [name for name in ADDED if not re.search(rf"(fn|struct) {name}\b", core)]
print("pixels functions present" if not missing else f"missing in the sources: {missing}")
sys.exit(1 if missing else 0)
