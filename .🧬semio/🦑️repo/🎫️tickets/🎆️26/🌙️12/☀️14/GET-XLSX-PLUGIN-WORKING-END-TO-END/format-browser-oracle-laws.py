"""Check the browser saved-file oracle against independent workbooks."""
from contextlib import redirect_stdout
from io import BytesIO, StringIO
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from xml.etree import ElementTree as ET
import runpy
import sys
import tempfile
from openpyxl import Workbook
from openpyxl.worksheet.formula import ArrayFormula

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
original = sys.argv
try:
    with tempfile.TemporaryDirectory(dir=generated) as directory:
        path = Path(directory) / "styled.xlsx"
        for mode in ("same", "cross-reuse", "cross-intern", "cross-create"):
            book = Workbook()
            sheet = book.active
            if mode == "cross-reuse":
                sheet["B2"].number_format = "0.00"
                assert sheet["B2"].style_id == 1
                sheet["B1"].number_format = "0.00%"
                assert sheet["B1"].style_id == 2
            else:
                sheet["B2"].number_format = "0.00%"
                assert sheet["B2"].style_id == 1
            if mode == "same":
                sheet["B3"] = 350.25
                sheet["B3"].number_format = "0.00"
                assert sheet["B3"].style_id == 2
            sheet["D3"] = 350.25
            sheet["D3"].number_format = "0.00"
            assert sheet["D3"].style_id == (1 if mode == "cross-reuse" else 2)
            book.save(path)
            sys.argv = [str(ticket / "format-browser-oracle.py"), str(path), mode]
            with redirect_stdout(StringIO()):
                runpy.run_path(sys.argv[0], run_name="__main__")
            sheet["D3"].number_format = "0.00%"
            book.save(path)
            try:
                with redirect_stdout(StringIO()):
                    runpy.run_path(sys.argv[0], run_name="__main__")
            except AssertionError:
                pass
            else:
                raise AssertionError(f"oracle accepted wrong destination style ({mode})")
        array = Workbook()
        sheet = array.active
        sheet["A2"].number_format = "0%"
        assert sheet["A2"].style_id == 1
        sheet["A1"] = ArrayFormula("A1:A2", "=1+1")
        sheet["A1"].number_format = "0.00"
        assert sheet["A1"].style_id == 2
        sheet["C1"] = ArrayFormula("C1:C2", "=1+1")
        sheet["C1"].number_format = "0.00"
        sheet["C2"].number_format = "0%"
        array.save(path)
        sys.argv = [str(ticket / "format-browser-oracle.py"), str(path), "array-same"]
        try:
            with redirect_stdout(StringIO()):
                runpy.run_path(sys.argv[0], run_name="__main__")
        except SystemExit as result:
            assert result.code == 0
        else:
            raise AssertionError("array oracle did not exit successfully")
        sheet["C2"].number_format = "General"
        array.save(path)
        try:
            with redirect_stdout(StringIO()):
                runpy.run_path(sys.argv[0], run_name="__main__")
        except AssertionError:
            pass
        else:
            raise AssertionError("array oracle accepted a wrong member style")
        del sheet["C1"]
        del sheet["C2"]
        array.save(path)
        sys.argv[2] = "array-same-undo"
        try:
            with redirect_stdout(StringIO()):
                runpy.run_path(sys.argv[0], run_name="__main__")
        except SystemExit as result:
            assert result.code == 0
        else:
            raise AssertionError("array undo oracle did not exit successfully")
        def explicit_workbook(value, explicit):
            base = Workbook()
            base.active["A1"] = 6
            base.active["B1"] = value
            memory = BytesIO()
            base.save(memory)
            with ZipFile(BytesIO(memory.getvalue())) as archive, ZipFile(path, "w", ZIP_DEFLATED) as output:
                for name in archive.namelist():
                    data = archive.read(name)
                    if name == "xl/worksheets/sheet1.xml":
                        root = ET.fromstring(data)
                        cells = {element.get("r"): element for element in root.iter() if element.tag.endswith("}c")}
                        cells["A1"].set("s", "0")
                        if explicit:
                            cells["B1"].set("s", "0")
                        data = ET.tostring(root, encoding="utf-8", xml_declaration=True)
                    output.writestr(name, data)
        for mode, value, explicit in (("explicit-zero", 6, True), ("explicit-zero-undo", 5, False)):
            explicit_workbook(value, explicit)
            sys.argv = [str(ticket / "format-browser-oracle.py"), str(path), mode]
            try:
                with redirect_stdout(StringIO()):
                    runpy.run_path(sys.argv[0], run_name="__main__")
            except SystemExit as result:
                assert result.code == 0
            else:
                raise AssertionError("explicit-zero oracle did not exit successfully")
            explicit_workbook(value, not explicit)
            try:
                with redirect_stdout(StringIO()):
                    runpy.run_path(sys.argv[0], run_name="__main__")
            except AssertionError:
                pass
            else:
                raise AssertionError(f"explicit-zero oracle accepted incorrect custody ({mode})")
        def zero_array(applied, explicit_target):
            base = Workbook()
            base.active["A1"] = ArrayFormula("A1:A2", "=1+1")
            if applied:
                base.active["C1"] = ArrayFormula("C1:C2", "=1+1")
            memory = BytesIO()
            base.save(memory)
            with ZipFile(BytesIO(memory.getvalue())) as archive, ZipFile(path, "w", ZIP_DEFLATED) as output:
                for name in archive.namelist():
                    data = archive.read(name)
                    if name == "xl/worksheets/sheet1.xml":
                        root = ET.fromstring(data)
                        ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
                        cells = {element.get("r"): element for element in root.iter() if element.tag == ns + "c"}
                        cells["A1"].set("s", "0")
                        if applied:
                            cells["C1"].set("s", "0")
                        data_node = root.find(ns + "sheetData")
                        row = ET.SubElement(data_node, ns + "row", {"r": "2"})
                        ET.SubElement(row, ns + "c", {"r": "A2", "s": "0"})
                        if applied:
                            attributes = {"r": "C2"}
                            if explicit_target:
                                attributes["s"] = "0"
                            ET.SubElement(row, ns + "c", attributes)
                        data = ET.tostring(root, encoding="utf-8", xml_declaration=True)
                    output.writestr(name, data)
        for mode, applied in (("array-explicit-zero", True), ("array-explicit-zero-undo", False)):
            zero_array(applied, True)
            sys.argv = [str(ticket / "format-browser-oracle.py"), str(path), mode]
            try:
                with redirect_stdout(StringIO()):
                    runpy.run_path(sys.argv[0], run_name="__main__")
            except SystemExit as result:
                assert result.code == 0
            else:
                raise AssertionError("array explicit-zero oracle did not exit successfully")
            if applied:
                zero_array(True, False)
                try:
                    with redirect_stdout(StringIO()):
                        runpy.run_path(sys.argv[0], run_name="__main__")
                except AssertionError:
                    pass
                else:
                    raise AssertionError("array explicit-zero oracle accepted inherited target style")
        untouched = Path(directory) / "untouched.xlsx"
        styleless = Path(directory) / "styleless.xlsx"
        fresh = Workbook()
        fresh.active["A1"] = "target"
        fresh.save(untouched)
        with ZipFile(untouched) as archive, ZipFile(styleless, "w", ZIP_DEFLATED) as output:
            for name in archive.namelist():
                if name == "xl/styles.xml":
                    continue
                data = archive.read(name)
                if name in {"xl/_rels/workbook.xml.rels", "[Content_Types].xml"}:
                    element = ET.fromstring(data)
                    for child in list(element):
                        if child.get("Type", "").endswith("/styles") or child.get("PartName") == "/xl/styles.xml":
                            element.remove(child)
                    data = ET.tostring(element, encoding="utf-8", xml_declaration=True)
                output.writestr(name, data)
        sys.argv = [str(ticket / "format-browser-oracle.py"), str(styleless), "cross-create-undo"]
        try:
            with redirect_stdout(StringIO()):
                runpy.run_path(sys.argv[0], run_name="__main__")
        except SystemExit as result:
            assert result.code == 0
        else:
            raise AssertionError("undo oracle did not exit successfully")
        sys.argv[1] = str(untouched)
        try:
            with redirect_stdout(StringIO()):
                runpy.run_path(sys.argv[0], run_name="__main__")
        except AssertionError:
            pass
        else:
            raise AssertionError("undo oracle accepted a styles relationship")
finally:
    sys.argv = original
print("browser saved-file oracle accepts four valid and four wrong-style cases, plus array, scalar/array explicit-zero and styleless undo witnesses")
