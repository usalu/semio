"""Opens an exported workbook with openpyxl and requires every expression of a JSON list to be true. Usage: python -I xlsx-feature-check.py file.xlsx '["wb.sheetnames == [\"Data\"]"]'"""

import json
import sys
import zipfile

import openpyxl

path, expressions = sys.argv[1], json.loads(sys.argv[2])
archive = zipfile.ZipFile(path)


def xml(prefix):
    """The text of every part whose name starts with prefix."""
    return "".join(archive.read(name).decode("utf-8", "replace") for name in archive.namelist() if name.startswith(prefix))


scope = {"wb": openpyxl.load_workbook(path, rich_text=False, keep_vba=True), "parts": archive.namelist(), "xml": xml, "media": [entry.file_size for entry in archive.infolist() if entry.filename.startswith("xl/media/")]}
failed = [expression for expression in expressions if not eval(expression, scope)]
if failed:
    print(f"false: {failed}; sheets {scope['wb'].sheetnames}")
    sys.exit(1)
