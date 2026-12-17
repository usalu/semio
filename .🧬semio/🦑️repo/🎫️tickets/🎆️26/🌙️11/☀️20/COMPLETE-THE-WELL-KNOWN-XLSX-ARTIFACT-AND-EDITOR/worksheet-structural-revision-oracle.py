#!/usr/bin/env python3
"""Check XLSX structural address witnesses with Expat and a separate FNV implementation."""
from copy import deepcopy
import json
from pathlib import Path
import runpy
import sys
import zipfile

source, fixtures = map(Path, sys.argv[1:3])
oracle = runpy.run_path(str(Path(__file__).with_name("claude-xlsx-address-revision.py")))
parse = oracle["parse"]
append_bytes = oracle["hb"]
append_node = oracle["hash_node"]

def revision(root, path, shared_strings):
    digest = 0xcbf29ce484222325
    node = root
    for ordinal in path:
        digest = append_node(digest, node, False)
        for sibling in node["c"]:
            digest = append_node(digest, sibling, False)
        digest = append_bytes(digest, ordinal.to_bytes(8, "little"))
        node = node["c"][ordinal]
    digest = append_node(digest, node, True)
    if shared_strings and node["t"] == "e" and dict(node["a"]).get("t") == "s":
        number = next(c for c in node["c"] if c.get("n", "").split(":")[-1] == "v")
        index = int("".join(child["x"] for child in number["c"] if child["t"] == "x"))
        entries = [c for c in shared_strings["c"] if c.get("n", "").split(":")[-1] == "si"]
        digest = append_node(digest, entries[index], True)
    return f"{digest:016x}"

def pool(entries):
    return parse(("<sst>" + "".join(f"<si><t>{s}</t></si>" for s in entries) + "</sst>").encode())

def compare(root, path, shared_strings, expected):
    actual = revision(root, path, shared_strings)
    assert actual == expected, (path, expected, actual)
    print(f"{path} {actual}")

viewport = json.loads((fixtures / "🧬️mutations" / "🧭️cell-address" / "viewport.json").read_text(encoding="utf-8"))
assert viewport["revisionOrder"] == ["ancestor-header", "child-headers", "child-ordinal", "selected-subtree", "referenced-shared-string"]
worksheet = parse(viewport["worksheetXml"].encode())
for cell in viewport["cells"]:
    compare(worksheet, cell["path"], pool(viewport["sharedStrings"]), cell["revision"])

cell = b'<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c></row></sheetData></worksheet>'
retained_test = source / "🧬️schema" / "🧬️mutations" / "🧪️tests" / "🔬️retained" / "🦀️.rs"
expected_retained = retained_test.read_text(encoding="utf-8").split('if shared{assert_eq!(expected_revision,"', 1)[1].split('"', 1)[0]
compare(parse(cell), [0, 0, 0], pool(["Hello"]), expected_retained)

with zipfile.ZipFile(fixtures / "📕️reuse-marketplaces.xlsx") as workbook:
    pool_root = parse(workbook.read("xl/sharedStrings.xml"))
    root = parse(workbook.read("xl/worksheets/sheet1.xml"))
    fixture_tests = source / "🔮️oracles" / "🧪️tests"
    address_test = (fixture_tests / "🔬️unit" / "🦀️.rs").read_text(encoding="utf-8")
    pairs_test = (fixture_tests / "🔭️third-party-pairs" / "🦀️.rs").read_text(encoding="utf-8")
    compare(root, [3, 2, 2], pool_root, address_test.split('address(&[3.0, 2.0, 2.0], "', 1)[1].split('"', 1)[0])
    compare(root, [3, 5, 7], pool_root, address_test.split('address(&[3.0, 5.0, 7.0], "', 1)[1].split('"', 1)[0])
    compare(root, [3], None, pairs_test.split('let sheet_data = "', 1)[1].split('"', 1)[0])

    feature = next((source / "🧪️tests").glob("*mutate-xlsx-ecma-376/*.feature"))
    for line in feature.read_text(encoding="utf-8").splitlines():
        if line.lstrip().startswith("| set-array-anchor |"):
            mutation = json.loads(line.split("|")[2].strip())
        elif line.lstrip().startswith('{"kind":"set-array-anchor","params":'):
            mutation = json.loads(line.strip())["params"]
        else:
            continue
        address = mutation["worksheet"]
        compare(root, address["nodePath"], None, address["revision"])
        after = deepcopy(root)
        row = mutation["firstRow"]
        col = mutation["firstCol"]
        cell = f"{chr(65 + col)}{row}"
        end = f"{chr(65 + mutation['lastCol'])}{mutation['lastRow']}"
        ref = cell if cell == end else f"{cell}:{end}"
        xml = f'<c r="{cell}"><f t="array" ref="{ref}">{mutation["formula"]}</f></c>'
        rows = after["c"][address["nodePath"][0]]["c"]
        index = mutation["childIndex"]
        if "rowIndex" in mutation:
            rows[mutation["rowIndex"]]["c"].insert(index, parse(xml.encode()))
        else:
            rows.insert(index, parse(f'<row r="{row}">{xml}</row>'.encode()))
        compare(after, address["nodePath"], None, mutation["resultRevision"])


def snapshot_node(node):
    if node["kind"] == "element":
        return {"t": "e", "n": node["name"], "a": [(a["name"], a["value"]) for a in node["attrs"]], "c": [snapshot_node(child) for child in node["children"]]}
    assert node["kind"] == "text"
    return {"t": "x", "x": node["text"]}

wire = fixtures / "🧬️mutations" / "➕️insert-cell" / "🧾️wire-witness"
before = json.loads((wire / "📸️snapshot" / "⬅️before" / "🔣️.json").read_text(encoding="utf-8"))
mutation = json.loads((wire / "🦠️mutation" / "🔣️.json").read_text(encoding="utf-8"))
address = mutation["address"]["worksheet"]
part = next(part for part in before["xmlParts"] if part["path"] == address["partPath"])
compare(snapshot_node(part["document"]["root"]), address["nodePath"], None, address["revision"])
