"""🇩🇪 Apply German ß spelling fixes to the draw plugin UI texts; --check verifies without writing."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
PLUGIN = ROOT / "✏️s" / "🔌️plugins" / "🖍️draw"
SUBSET = "🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"
FAULT = f"{SUBSET}/🧬️schema/📢️fault-notices/🦀️.rs"
REGION = f"{SUBSET}/🧬️schema/🎬️scene/🎨️paint/🪡️region-operations/🦀️.rs"
TERMINOLOGY = f"{SUBSET}/✏️editor/🗣️terminology/🦀️.rs"
MANIFEST = f"{SUBSET}/✏️editor/🛂️manifest/🦀️.rs"

EDITS = [
    (FAULT, "Grössen", "Größen", 10),
    (FAULT, "Grösse", "Größe", 6),
    (FAULT, "Kachelgrösse", "Kachelgröße", 1),
    (FAULT, "grösser", "größer", 1),
    (FAULT, "Diese Masse sind nicht zulässig", "Diese Maße sind nicht zulässig", 10),
    (FAULT, "zu gross", "zu groß", 23),
    (FAULT, "Schliesse", "Schließe", 2),
    (FAULT, "ausserhalb", "außerhalb", 1),
    (FAULT, "nach aussen", "nach außen", 1),
    (REGION, "nach aussen", "nach außen", 1),
    (TERMINOLOGY, "Grosser Schubschritt", "Großer Schubschritt", 2),
    (TERMINOLOGY, "Pinselgrösse", "Pinselgröße", 2),
    (TERMINOLOGY, "Radierergrösse", "Radierergröße", 2),
    (MANIFEST, "nach aussen", "nach außen", 2),
]


def plan():
    texts, errors = {}, []
    for rel, old, new, expected in EDITS:
        path = PLUGIN / rel
        if rel not in texts:
            if not path.is_file():
                errors.append(f"missing file: {rel}")
                continue
            texts[rel] = path.read_bytes().decode("utf-8")
        found = texts[rel].count(old)
        if found != expected:
            errors.append(f"{rel}: {old!r} occurs {found} times, expected {expected}")
            continue
        texts[rel] = texts[rel].replace(old, new)
    return texts, errors


def main():
    check = "--check" in sys.argv[1:]
    texts, errors = plan()
    if errors:
        for error in errors:
            print(f"FAIL {error}")
        return 1
    if check:
        print(f"OK {len(EDITS)} edits verified in {len({rel for rel, *_ in EDITS})} files; nothing written")
        return 0
    for rel, text in texts.items():
        (PLUGIN / rel).write_bytes(text.encode("utf-8"))
    print(f"WROTE {len(EDITS)} edits in {len(texts)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
