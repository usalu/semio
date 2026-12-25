"""Prints the indices of the expressions of a JSON list that are false or raise for a workbook: `command-audit-check.py file.xlsx <json>`."""
import json
import sys
import zipfile

import openpyxl

path, expressions = sys.argv[1], json.loads(sys.argv[2])
archive = zipfile.ZipFile(path)


def xml(prefix):
    """The text of every part whose name starts with prefix."""
    return "".join(archive.read(name).decode("utf-8", "replace") for name in archive.namelist() if name.startswith(prefix))


book = openpyxl.load_workbook(path)
failed = []
for at, expression in enumerate(expressions):
    scope = {"wb": book, "o": book["Orders"] if "Orders" in book.sheetnames else None, "s": book["Stock"] if "Stock" in book.sheetnames else None, "parts": archive.namelist(), "xml": xml}
    try:
        if not eval(expression, scope):
            failed.append(at)
    except Exception:
        failed.append(at)
print(json.dumps(failed))
