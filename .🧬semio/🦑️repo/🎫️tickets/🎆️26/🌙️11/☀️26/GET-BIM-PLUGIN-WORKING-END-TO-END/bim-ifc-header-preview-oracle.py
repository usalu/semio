"""🔍 Compare the BIM preview fixture headers with the independent IfcOpenShell reader."""

import json
from pathlib import Path

import ifcopenshell

from bim_oracle_paths import bim_model_oracle_root


def main():
    """📋 Verify the authored model metadata used by the browser preview gate."""
    root = bim_model_oracle_root() / "🧪️tests/🧫️fixtures"
    rows = (
        ("🏢️ifc4/🏠️house/🏠️house.ifc", "IFC4", "IFC House.ifc"),
        ("🏗️ifc/🏠️house/🏠️house.ifc", "IFC2X3", "IFC House.ifc"),
        ("🏢️ifc4/🧗️wall-depth/🧗️wall-depth.ifc", "IFC4", "Attic.ifc"),
    )
    for path, schema, name in rows:
        model = ifcopenshell.open(str(root / Path(path)))
        header = model.header.file_name
        preview = {
            "schemas": list(model.header.file_schema.schema_identifiers),
            "name": header.name.strip(),
            "timestamp": header.time_stamp.strip(),
            "originatingSystem": header.originating_system.strip(),
        }
        assert preview == {
            "schemas": [schema],
            "name": name,
            "timestamp": "",
            "originatingSystem": "semio BIM",
        }, (path, preview)
        print(json.dumps({"path": path, "preview": preview}, ensure_ascii=False))


if __name__ == "__main__":
    main()
