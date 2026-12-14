import json
import re
from pathlib import Path

ticket = Path(__file__).parent
rows = json.loads((ticket / "native-held-contract-2206.vectors.json").read_text())
schema = "independent-fixture-schema"
results = []
for row in rows["cases"]:
    output = None
    if row["record"] is not None:
        canonical = json.dumps(
            {"schema": schema, "digest": row["record"]}, separators=(",", ":")
        ) + "\n"
        sidecar = canonical if row["canonical"] else canonical + " "
        record = json.loads(sidecar)
        valid = (
            record["schema"] == schema
            and re.fullmatch(r"[a-f0-9]{64}", record["digest"])
            and sidecar == canonical
        )
        if valid:
            output = record["digest"]
    assert output == row["expected"], row["name"]
    results.append({"name": row["name"], "digest": output})
print(json.dumps(results, separators=(",", ":")))
