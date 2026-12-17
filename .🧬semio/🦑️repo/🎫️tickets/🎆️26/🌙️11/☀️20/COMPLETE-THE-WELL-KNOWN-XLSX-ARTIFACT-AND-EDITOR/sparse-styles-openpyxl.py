"""🧪 Validate the selected SpreadsheetML style fields with Openpyxl."""

import json
import sys
from pathlib import Path

from openpyxl.styles.cell_style import CellStyle
from openpyxl.xml.functions import Element, tostring, fromstring


def parse(fields):
    """🎨 Read a cell-format record using the Openpyxl XML model."""
    return CellStyle.from_tree(fromstring(tostring(Element("xf", attrib=fields))))


def main(path):
    """📋 Check authored format selection and isolate invalid unselected records."""
    fixture = json.loads(path.read_text())
    actual = []
    for index in sorted(set(fixture["selection"])):
        authored = fixture["cellStyles"][index]
        style = parse(authored)
        base = parse(fixture["baseStyles"][style.xfId])
        format_id = style.numFmtId if "numFmtId" in authored else base.numFmtId
        actual.append({"index": index, "base": style.xfId, "id": format_id, "code": fixture["customFormats"][str(format_id)]})
    assert actual == fixture["formats"], actual
    invalid = parse(fixture["cellStyles"][fixture["invalidSelectedIndex"]])
    try:
        parse(fixture["baseStyles"][invalid.xfId])
    except (TypeError, ValueError):
        pass
    else:
        raise AssertionError("Invalid selected base style was accepted")
    print(json.dumps(actual))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
