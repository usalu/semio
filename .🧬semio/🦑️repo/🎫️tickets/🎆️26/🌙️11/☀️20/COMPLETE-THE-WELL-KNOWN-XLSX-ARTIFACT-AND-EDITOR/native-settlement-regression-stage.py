from pathlib import Path
import difflib
import hashlib
import json

root = Path(__file__).parent
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
relative = Path("🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/owner-succession.rs")
source = overlay / relative
original = source.read_bytes()
needle = b"fn resident_scope_service_reclaims_acknowledged_rows_across_successive_turns()"
assert original.count(needle) == 1
fixture = (root / "native-settlement-regression.inc").read_bytes()
assert b"native_work_settlement_follows_only_the_original_decoder" not in original
candidate = original + b"\n" + fixture
out = root / "🗑️generated" / "native-settlement"
out.mkdir(parents=True, exist_ok=True)
(out / "owner-succession.rs").write_bytes(candidate)
(out / "regression.patch").write_text("".join(difflib.unified_diff(
    original.decode().splitlines(keepends=True),
    candidate.decode().splitlines(keepends=True),
    "a/" + str(relative), "b/" + str(relative))))
manifest = {
    "path": str(relative),
    "preimage": hashlib.sha256(original).hexdigest(),
    "candidate": hashlib.sha256(candidate).hexdigest(),
}
(out / "regression.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
print(manifest)
