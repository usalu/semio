"""🧪 Share the neutral Type 5 cases with the TypeScript SQLite test."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
path = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts'
s = path.read_text(encoding='utf-8')
a = 'p.type5={geometryId:"product-geometry",recognition:{result:"recognized",assessedClassId:"class",assessedGeometryFingerprint:"sha256:abc",assessor:"reviewer",assessedAt:"2026-12-10"}};v.type5={geometryId:"variant-geometry",recognition:{result:"notRecognized",assessedClassId:"class",assessedGeometryFingerprint:"sha256:def",assessor:"second",assessedAt:"2026-12-11"}};'
b = 'p.type5=type5Fixture.product as import("../🟦️.ts").Iso16757SqliteType5;v.type5=type5Fixture.variant as import("../🟦️.ts").Iso16757SqliteType5;'
assert s.count(a) == 1
path.write_text(s.replace(a,b), encoding='utf-8')
