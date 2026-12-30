"""Check browser-produced XLSX style and value using the standard ZIP/XML reader."""
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile
import posixpath

mode = sys.argv[2] if len(sys.argv) > 2 else "same"
assert mode in {"same", "cross-reuse", "cross-intern", "cross-create", "cross-create-undo", "array-same", "array-same-undo", "explicit-zero", "explicit-zero-undo", "array-explicit-zero", "array-explicit-zero-undo", "cross-epoch", "cross-epoch-undo"}
with ZipFile(sys.argv[1]) as archive:
    root = ET.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    cells = {element.get("r"): element for element in root.iter() if element.tag.rsplit("}", 1)[-1] == "c"}
    def value(cell):
        return next((child.text for child in cell if child.tag.rsplit("}", 1)[-1] == "v"), None)
    relationships = ET.fromstring(archive.read("xl/_rels/workbook.xml.rels"))
    links = [item for item in relationships if item.get("Type", "").endswith("/styles")]
    if mode in {"cross-epoch", "cross-epoch-undo"}:
        workbook = ET.fromstring(archive.read("xl/workbook.xml"))
        properties = [node for node in workbook if node.tag.rsplit("}", 1)[-1] == "workbookPr"]
        assert len(properties) == 1 and properties[0].get("date1904") in {"1", "true"}
        if mode.endswith("-undo"):
            assert all(ref not in cells for ref in ("D3", "E3", "F3"))
        else:
            assert [float(value(cells[ref])) for ref in ("D3", "E3", "F3")] == [43830.5, 123.5, 0.75]
            assert len(links) == 1 and links[0].get("TargetMode", "Internal") == "Internal"
            target = links[0].get("Target")
            assert target
            path = posixpath.normpath(target.lstrip("/") if target.startswith("/") else posixpath.join("xl", target))
            assert not path.startswith("../") and path in archive.namelist()
            styles = ET.fromstring(archive.read(path))
            table = next(element for element in styles if element.tag.rsplit("}", 1)[-1] == "cellXfs")
            formats = [element for element in table if element.tag.rsplit("}", 1)[-1] == "xf"]
            assert formats[int(cells["D3"].get("s", "0"))].get("numFmtId") == "14"
            assert formats[int(cells["F3"].get("s", "0"))].get("numFmtId") == "21"
        print(f"browser cross-epoch numeric custody verified ({mode})")
        sys.exit(0)
    if mode in {"explicit-zero", "explicit-zero-undo"}:
        assert len(links) == 1
        assert cells["A1"].get("s") == "0" and value(cells["A1"]) == "6"
        assert "B1" in cells
        if mode == "explicit-zero":
            assert cells["B1"].get("s") == "0" and value(cells["B1"]) == "6"
        else:
            assert "s" not in cells["B1"].attrib and value(cells["B1"]) == "5"
        print(f"browser explicit-zero custody verified ({mode})")
        sys.exit(0)
    if mode in {"array-same", "array-same-undo", "array-explicit-zero", "array-explicit-zero-undo"}:
        def formula(cell):
            return next((child for child in cell if child.tag.rsplit("}", 1)[-1] == "f"), None)
        source = formula(cells["A1"])
        assert source is not None and source.get("t") == "array" and source.get("ref") == "A1:A2" and source.text == "1+1"
        zero = mode.startswith("array-explicit-zero")
        assert cells["A1"].get("s") == ("0" if zero else "2") and cells["A2"].get("s") == ("0" if zero else "1")
        if mode.endswith("-undo"):
            assert "C1" not in cells and "C2" not in cells
            print("browser undo restored source array without target cells")
            sys.exit(0)
        assert "C1" in cells and "C2" in cells
        target_formula = formula(cells["C1"])
        assert target_formula is not None and target_formula.get("t") == "array" and target_formula.get("ref") == "C1:C2" and target_formula.text == "1+1"
        assert cells["C1"].get("s") == ("0" if zero else "2") and cells["C2"].get("s") == ("0" if zero else "1")
        print("browser saved array formula and member styles")
        sys.exit(0)
    if mode == "cross-create-undo":
        assert not links
        types = ET.fromstring(archive.read("[Content_Types].xml"))
        assert not any(item.get("ContentType", "").endswith(".styles+xml") for item in types)
        assert not any(name == "xl/styles.xml" or name.startswith("xl/semio-styles-") for name in archive.namelist())
        assert "D3" not in cells
        assert not any(item.tag.rsplit("}", 1)[-1] == "row" and item.get("r") == "3" for item in root.iter())
        print("browser undo restored styleless target")
        sys.exit(0)
    if mode == "same":
        assert cells["B3"].get("s") == "2"
        assert value(cells["B3"]) == "350.25"
    index = int(cells["D3"].get("s", "0"))
    if mode == "cross-create":
        assert index > 0
    else:
        assert index == (1 if mode == "cross-reuse" else 2)
    assert value(cells["D3"]) == "350.25"
    assert len(links) == 1 and links[0].get("TargetMode", "Internal") == "Internal"
    target = links[0].get("Target")
    assert target
    path = posixpath.normpath(target.lstrip("/") if target.startswith("/") else posixpath.join("xl", target))
    assert not path.startswith("../") and path in archive.namelist()
    styles = ET.fromstring(archive.read(path))
    table = next(element for element in styles if element.tag.rsplit("}", 1)[-1] == "cellXfs")
    formats = [element for element in table if element.tag.rsplit("}", 1)[-1] == "xf"]
    assert formats[index].get("numFmtId") == "2"
print(f"browser saved styled native paste matches source ({mode})")
