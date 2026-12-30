from pathlib import Path
import json
import sqlite3

config = json.loads(Path(__file__).with_name("puzzle-retained-key-routing.json").read_text())
db = sqlite3.connect(":memory:")
matches = 0
for law in config:
    schema = Path(law["schema"])
    cold = (schema / "🔺️diff/🦀️.rs").read_text()
    record = (schema / law["records"] / "🦀️.rs").read_text()
    retained = (schema / "🔺️diff/🧳️retained/🦀️.rs").read_text()
    rows = db.execute(
        "SELECT count(*) FROM json_each(?1) "
        "WHERE instr(?2, 'KeyOf<' || value || '>') > 0 "
        "AND instr(?3, 'protocol::retained_row_key!(' || value || ', id);') > 0",
        (json.dumps(law["ids"]), cold, record),
    ).fetchone()[0]
    assert rows == len(law["ids"]), law["prefix"]
    match = db.execute(
        "SELECT instr(?1, ?2) > 0, instr(?3, ?4) > 0, instr(?5, ?6) > 0, "
        "instr(?5, 'kind_pair_key_') = 0",
        (
            cold, "KeyOf<" + law["pairRow"] + ">",
            record, "protocol::retained_row_pair_key!(" + law["pairRow"] + ", source, target);",
            retained, "protocol::retained_row_pair_key!(" + law["pairKey"] + ", source, target);",
        ),
    ).fetchone()
    assert match == (1, 1, 1, 1), law["prefix"]
    for record_name in law.get("cloneMembers", []):
        declarations = [("pub struct " + record_name + " {"), ("pub enum " + record_name + " {")]
        declaration = next((token for token in declarations if token in record), None)
        assert declaration, record_name
        derive = record.partition(declaration)[0].rsplit("#[derive(", 1)[-1].split(")]", 1)[0]
        assert "semio_framework_value::RetainedClone" in derive, record_name
    matches += rows + 2
print(f"{matches} Puzzle retained row and structural keys use the declared cold identity fields")
