from pathlib import Path
import json
fixture=json.loads((Path(__file__).parent/"🧫️native-command-picker-v2.json").read_text())
for row in fixture["cases"]:
    accepted=(row["ownerLive"] and row["issuerIssued"] and not row["alreadyAcknowledged"] and row["page"]==row["expectedOwner"])
    assert accepted==row["accept"],row["name"]
print("proposed command picker identity fixture passed")
