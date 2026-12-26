"""🔌️ An operation wire that receives binary must encode binary: ten window-config vocabularies and the semio graph member
registered `canonical()`/`semantic()` (whose encoding source is canonical JSON) with a binary receiver, while their `encode_op`
is binary. Usage: apply.py [--root <tree>] [--check]."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
P = "✏️s/🔌️plugins/"
ANY = "/🏅️standards/🔖️1/🪆️subsets/"
WINDOWS = [
    "🌍️gis/🗿️artifacts/🏔️gisterrain" + ANY + "✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🦀️.rs",
    "🌍️gis/🗿️artifacts/🏔️gisterrain" + ANY + "✳️any/✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🦀️.rs",
    "➗️mathematical/🗿️artifacts/➗️equation" + ANY + "✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🎚️config/🦀️.rs",
    "🧩️puzzle/🗿️artifacts/🧊️3d" + ANY + "✳️any/✏️editor/🪟️window/🦀️.rs",
    "🧩️puzzle/🗿️artifacts/🖐️5d" + ANY + "✳️any/✏️editor/🪟️window/🦀️.rs",
    "🧩️puzzle/🗿️artifacts/◻️2d" + ANY + "✳️any/✏️editor/🪟️window/🦀️.rs",
    "🏗️fem/🗿️artifacts/🧊️3d" + ANY + "🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️model/🎚️config/🦀️.rs",
    "🏗️fem/🗿️artifacts/🧊️3d" + ANY + "🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🦀️.rs",
    "🏗️fem/🗿️artifacts/◻️2d" + ANY + "🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️model/🎚️config/🦀️.rs",
    "🏗️fem/🗿️artifacts/◻️2d" + ANY + "🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🦀️.rs",
]
GRAPH = "🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/✏️editor/🦀️.rs"
OLD = "ArtifactOperationWire::canonical().with_original_binary_receiving()"
NEW = "ArtifactOperationWire::canonical().with_original_encoded_binary_receiving()"
writes = {}
for relative, old, new in [(w, OLD, NEW) for w in WINDOWS] + [(GRAPH, ".with_batch_digest()\n                .with_original_binary_receiving()", ".with_batch_digest()\n                .with_original_encoded_binary_receiving()")]:
    path = root / (P + relative)
    text = path.read_text()
    if new in text:
        continue
    assert text.count(old) == 1, (relative[-90:], text.count(old))
    writes[path] = text.replace(old, new)
if "--check" in sys.argv:
    print("anchors hold:", len(writes), "files to change")
    raise SystemExit
for path, text in writes.items():
    path.write_text(text)
print("applied", len(writes), "files")
