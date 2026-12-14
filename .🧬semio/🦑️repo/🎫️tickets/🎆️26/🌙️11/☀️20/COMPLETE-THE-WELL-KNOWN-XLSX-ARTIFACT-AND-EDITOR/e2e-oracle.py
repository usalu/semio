"""📐 Third-party oracle for the XLSX end-to-end journey: openpyxl reads structure, typed values, formulas and styles; `formulas` recalculates the workbook independently.

Usage: uv run --no-project --with openpyxl --with formulas python -I e2e-oracle.py <workbook.xlsx>
https://openpyxl.readthedocs.io/ https://formulas.readthedocs.io/
"""
import json
import re
import sys
import tempfile
import zipfile
from pathlib import Path
from xml.etree import ElementTree

import openpyxl
from openpyxl.worksheet.formula import ArrayFormula


STRICT = {"http://purl.oclc.org/ooxml/spreadsheetml/main": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/officeDocument/relationships": "http://schemas.openxmlformats.org/officeDocument/2006/relationships", "http://purl.oclc.org/ooxml/officeDocument/relationships/": "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"}


def transitional_copy(path, scratch):
    """Third-party readers do not read ISO Strict namespaces: rewrites them into a Transitional temporary copy and reports whether the source was Strict."""
    with zipfile.ZipFile(path) as source:
        workbook = ElementTree.fromstring(source.read("xl/workbook.xml"))
        strict = workbook.tag == "{http://purl.oclc.org/ooxml/spreadsheetml/main}workbook"
        if not strict:
            return path, False
        copy = Path(scratch) / "transitional.xlsx"
        with zipfile.ZipFile(copy, "w", zipfile.ZIP_DEFLATED) as target:
            for item in source.infolist():
                data = source.read(item.filename)
                if item.filename.endswith((".xml", ".rels")):
                    text = data.decode()
                    for old, new in STRICT.items():
                        text = text.replace(old, new)
                    data = text.encode()
                target.writestr(item.filename, data)
        return copy, True


def sheet_xml(path):
    with zipfile.ZipFile(path) as archive:
        return {name: archive.read(name).decode() for name in archive.namelist() if name.startswith("xl/worksheets/") and name.endswith(".xml")}


def describe(path):
    book = openpyxl.load_workbook(path)
    cached = openpyxl.load_workbook(path, data_only=True)
    sheets = {}
    for sheet in book.worksheets:
        cells = {}
        for row in sheet.iter_rows():
            for cell in row:
                if cell.value is None and cell.style_id == 0:
                    continue
                value = cell.value
                cells[cell.coordinate] = {
                    "value": value.text if isinstance(value, ArrayFormula) else value,
                    "arrayRange": value.ref if isinstance(value, ArrayFormula) else None,
                    "type": cell.data_type,
                    "cached": cached[sheet.title][cell.coordinate].value,
                    "bold": bool(cell.font.b),
                    "numberFormat": cell.number_format,
                    "fill": cell.fill.fgColor.rgb if cell.fill.patternType == "solid" else None,
                }
        sheets[sheet.title] = {
            "cells": cells,
            "merged": [str(r) for r in sheet.merged_cells.ranges],
            "widths": {k: v.width for k, v in sheet.column_dimensions.items() if v.customWidth},
        }
    with zipfile.ZipFile(path) as archive:
        calc = re.search(r"<(?:\w+:)?calcPr\b[^>]*>", archive.read("xl/workbook.xml").decode())
    return {"sheetNames": book.sheetnames, "sheets": sheets, "calcPr": calc.group(0) if calc else None}


def recalculate(path):
    import formulas

    model = formulas.ExcelModel().loads(path).finish()
    solution = model.calculate()
    out = {}
    for key, value in solution.items():
        ref = key.split("]", 1)[-1].replace("'", "")
        if "!" not in ref or ":" in ref.split("!", 1)[1]:
            continue
        raw = value.value[0][0] if hasattr(value, "value") else value
        out[ref.upper()] = raw.item() if hasattr(raw, "item") else str(raw)
    return out


if __name__ == "__main__":
    original = sys.argv[1]
    with tempfile.TemporaryDirectory(prefix="oracle-", dir=Path(original).resolve().parent) as scratch:
        path, strict = transitional_copy(original, scratch)
        result = describe(path)
        result["strict"] = strict
        result["sheetXml"] = sheet_xml(original)
        try:
            result["recalculated"] = recalculate(path)
        except Exception as error:
            result["recalculated"] = {"error": repr(error)[:300]}
        print(json.dumps(result, default=str))
