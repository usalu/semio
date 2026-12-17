"""🔏 Bind the next private release cut to the product files qualified in this ticket."""
from hashlib import file_digest
import json
from pathlib import Path
import sys

repo = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
library = repo / "📚️library"
tool_setup = library / "🏗️build/🧰️tool-setup"
checkout = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot")
files = [
    Path("Cargo.lock"),
    repo / "⌨️cli/🧭️repo-cli/🧰️tools/native-warm-setup.rs",
    repo / "⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs",
    tool_setup / "📋️report/native-warm-setup.rs",
    tool_setup / "📋️report/🧪️tests/native-warm-setup.json",
    tool_setup / "🧾️receipts/🧬️schema/🔣️.json",
    library / "🏗️build/🧰️native-tools/🦀️.rs",
    repo / "🎫️tickets/📇️index/🦀️.rs",
    repo / "🎫️tickets/🗄️store/🦀️.rs",
    repo / "🎫️tickets/🧬️schema/🔣️.json",
    repo / "🎫️tickets/🧪️tests/🧫️fixtures/listing-index-negative-invalidation.json",
    checkout / "🟦️.ts",
    library / "🏗️build/🧹️cache-gc/⌨️command/🟦️.ts",
    library / "🏗️build/🧹️cache-gc/⌨️command/📸️checkout-stages/🟦️.ts",
    library / "🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json",
    library / "🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts",
    library / "🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts",
    library / "⚡️caching/💾️storage/🧾️ledger/📖️texts/🔣️.json",
]

def observed(root, relative):
    file = root / relative
    assert root == root.resolve(strict=True) and file.is_file()
    assert file.resolve(strict=True).is_relative_to(root) and not file.is_symlink()
    with file.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()

mode, manifest, *args = sys.argv[1:]
manifest = Path(manifest)
generated = Path(__file__).resolve().parent / "🗑️generated"
assert manifest.resolve().is_relative_to(generated)
if mode == "record":
    if args:
        selection, = args
        selection = Path(selection).resolve(strict=True)
        assert selection.parent == Path(__file__).resolve().parent
        names = json.loads(selection.read_bytes())
        assert isinstance(names, list) and names and len(names) == len(set(names))
        files = [Path(name) for name in names]
        assert all(not name.is_absolute() and ".." not in name.parts and name.parts for name in files)
    expected = {str(relative): observed(Path.cwd(), relative) for relative in files}
    with manifest.open("x", encoding="utf-8") as file:
        json.dump(expected, file, ensure_ascii=False, sort_keys=True)
    print(json.dumps({"recorded": len(expected)}))
elif mode == "verify":
    cut, = args
    cut = Path(cut).resolve(strict=True)
    expected = json.loads(manifest.read_bytes())
    missing, difference = [], []
    for relative, digest in expected.items():
        name = Path(relative)
        assert not name.is_absolute() and ".." not in name.parts and name.parts
        if not (cut / name).exists():
            missing.append(relative)
        elif observed(cut, name) != digest:
            difference.append(relative)
    print(json.dumps({"cut": cut.name, "checked": len(expected), "missing": missing, "mismatched": difference}, ensure_ascii=False))
    raise SystemExit(bool(difference or missing))
else:
    raise ValueError("Expected record or verify")
