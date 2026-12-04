"""🧪 Verify the central XLSX fixture outputs with the independent Expat parser."""
from pathlib import Path
import json
from xml.parsers import expat

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️central-owner/cases.json")
cases = json.loads(fixture.read_text())

def parse(fragment):
    root = ["root", {}, [], ""]
    stack = [root]
    parser = expat.ParserCreate()
    def start(name, attrs):
        node = [name, dict(attrs), [], ""]
        stack[-1][2].append(node)
        stack.append(node)
    def end(name):
        assert stack.pop()[0] == name
    def text(data):
        stack[-1][3] += data
    parser.StartElementHandler = start
    parser.EndElementHandler = end
    parser.CharacterDataHandler = text
    parser.Parse("<row>" + fragment + "</row>", True)
    return root[2][0]

def values(row):
    result = [None, None]
    column = 0
    for name, attrs, children, text in row[2]:
        assert name == "c" and not text.strip()
        column = "AB".index(attrs["r"][0]) + 1 if "r" in attrs else column + 1
        assert 1 <= column <= len(result)
        if children:
            (value,) = children
            assert value[0] == "v"
            lexical = value[3]
            if attrs.get("t") == "b":
                assert lexical in ("0", "1")
                result[column - 1] = lexical == "1"
            else:
                result[column - 1] = int(lexical)
    return result

worksheet_count = 0
metadata_count = 0
for name, case in cases.items():
    actual = parse(case["old"])
    expected = parse(case["expected"])
    if "expectedValues" not in case:
        assert "defaults" in case or "relationships" in case, name
        assert actual == expected, name
        metadata_count += 1
        continue
    worksheet_count += 1
    if name == "replacement":
        actual[2][0][2][0][3] = "9"
    elif name in ("wholeCell", "wholeBoolean", "wholeStyledEmpty"):
        actual[2][1] = parse(case["authored"])[2][0]
    elif name == "compound":
        del actual[2][0]
        actual[2][0][1]["r"] = "B1"
    elif name == "compoundRestore":
        del actual[2][0][1]["r"]
        actual[2].insert(0, parse(case["authored"])[2][0])
    else:
        assert name == "empty", name
    assert actual == expected, name
    assert json.dumps(values(actual)) == json.dumps(case["expectedValues"]), name
print(
    f"Expat {expat.EXPAT_VERSION}: {worksheet_count} worksheet edits agree on XML and values, "
    f"and {metadata_count} package metadata edits preserve the worksheet XML"
)
