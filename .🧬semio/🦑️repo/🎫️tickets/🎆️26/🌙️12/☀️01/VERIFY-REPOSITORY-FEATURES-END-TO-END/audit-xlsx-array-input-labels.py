'''🧪 Verify worksheet mutation input labels in English and German.'''
import json
from pathlib import Path

xlsx = next(Path("✏️s").glob("*/🗄️stdio/🗿️artifacts/📕️xlsx"))
base = next(xlsx.glob("*/*/*/*/✏️editor")).parent
mutations = base / "🧬️schema/🧬️mutations"
leaves = {
    "calculation-properties": {"partPath", "node", "index"},
    "replace-array-cells": {"worksheet", "firstRow", "firstCol", "lastRow", "lastCol", "cells", "restore"},
    "update-array-formula": {"address", "formula", "cache", "restore"},
    "create-array-formula": {"worksheet", "firstRow", "firstCol", "lastRow", "lastCol", "formula"},
    "restore-shared-formula": {"setAnchor", "insertAnchor", "followers", "members"},
    "set-array-anchor": {"worksheet", "firstRow", "firstCol", "lastRow", "lastCol", "formula", "rowIndex", "childIndex", "resultRevision"},
}

def labels(properties, names):
    for key in names:
        text = properties[key].get("x-semio-ui", {}).get("label", {})
        assert set(text) == {"en", "de"} and all(isinstance(s, str) and s.strip() for s in text.values()), key

for name, fields in leaves.items():
    path, = mutations.glob(f"*{name}/🧬️schema/🔣️.json")
    properties = json.loads(path.read_text())["properties"]
    assert fields == set(properties) - {"mutation"}, name
    labels(properties, fields)
    if name == "replace-array-cells":
        labels(properties["cells"]["items"]["properties"], {"row", "column", "value"})
    if name == "restore-shared-formula":
        labels(properties["members"]["items"]["properties"], {"row", "column"})

print("Six XLSX history mutation payloads provide English and German labels for all resolved input fields.")
