from pathlib import Path
import json
fixture=json.loads((Path(__file__).parent/"🧫️native-picker-grant-design.json").read_text())
class DesignGrant:
    def __init__(self, row): self.row=row; self.spent=row["spent"]
    def take(self):
        if self.spent or not all(self.row[k] for k in ("bridge","window","generation","request","issued")): return None
        self.spent=True
        return "selected-file"
for row in fixture["cases"]:
    grant=DesignGrant(row)
    selected=grant.take()
    assert (selected == "selected-file")==row["expected"],row["name"]
    assert grant.take() is None,row["name"]
print("native picker one-shot design fixture passed")
