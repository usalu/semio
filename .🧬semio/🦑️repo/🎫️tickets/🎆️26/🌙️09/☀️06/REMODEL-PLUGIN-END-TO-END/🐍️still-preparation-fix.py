"""🖼️ Prepares picked photographs natively before a declared photo and video import. Usage (repo root): still-preparation-fix.py <tree>; idempotent."""
import pathlib, shutil, sys
base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
root = pathlib.Path(sys.argv[1])
source, target = pathlib.Path(base + "🛠️ShellHelpers/🎞️media-import/🖼️still-preparation"), root / (base + "🛠️ShellHelpers/🎞️media-import/🖼️still-preparation")
if source.resolve() != target.resolve(): shutil.copytree(source, target, dirs_exist_ok=True)
path = root / (base + "🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts")
text = path.read_text()
if "prepareStillsV1" not in text:
    old = "const stills = videos.length === 0 ? selected : selected?.filter((file) => !isPickedVideoV1(file));"
    if text.count(old) != 1: sys.exit(f"anchor found {text.count(old)} times")
    text = text.replace(old, "const originals = videos.length === 0 ? selected : selected?.filter((file) => !isPickedVideoV1(file));")
    read = "maxFileBytes === undefined ? await readOpenedFilesV1(stills, readAs) :"
    if text.count(read) != 1: sys.exit(f"read anchor found {text.count(read)} times")
    gate = "  try {\n    const { admitted: opened, refused } = stagedImportSelectionV1("
    if text.count(gate) != 1: sys.exit(f"gate found {text.count(gate)} times")
    text = text.replace(gate, "  try {\n    const stills = originals === undefined || videoImport === null ? originals : await prepareStillsV1(originals, videoImport.video.maxLongEdgePx, task.signal);\n    const { admitted: opened, refused } = stagedImportSelectionV1(")
    text = 'import { prepareStillsV1 } from "../../../🛠️ShellHelpers/🎞️media-import/🖼️still-preparation/🟦️.ts";\n' + text if not text.startswith("/**") else text[:text.index("import ")] + 'import { prepareStillsV1 } from "../../../🛠️ShellHelpers/🎞️media-import/🖼️still-preparation/🟦️.ts";\n' + text[text.index("import "):]
    path.write_text(text)
print("applied")
