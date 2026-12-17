from pathlib import Path
import json,re,sqlite3,sys
from jsonschema import Draft7Validator

report,artifact,snapshot,ddl = [Path(p) for p in sys.argv[1:]]
pairs = [
    ("Mass", "mass", True),
    ("MassPerArea", "massPerArea", True),
    ("MassPerVolume", "massPerVolume", False),
]
report_validator = Draft7Validator(json.loads(report.read_text())["definitions"]["QuantityKind"])
vdi = [Draft7Validator(json.loads(p.read_text())["$defs"]["VdiQuantityKind"]) for p in (artifact,snapshot)]
choices = re.search(r"quantity_kind IN \(([^)]+)\)", ddl.read_text()).group(1)
with sqlite3.connect(":memory:") as db:
    db.execute(f"CREATE TABLE units (kind TEXT CHECK(kind IN ({choices})))")
    for kind, vdi_kind, allowed in pairs:
        assert report_validator.is_valid(kind) == allowed, kind
        assert all(schema.is_valid(vdi_kind) == allowed for schema in vdi), vdi_kind
        cursor = db.execute("INSERT OR IGNORE INTO units(kind) VALUES (?)", (vdi_kind,))
        assert (cursor.rowcount == 1) == allowed, vdi_kind
print("Report and both VDI JSON schemas agree with SQLite across three physical quantity cases")
