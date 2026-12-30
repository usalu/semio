"""📦 Check worksheet slot IDs and package paths with SQLite and an authored XLSX archive."""

import io
import json
import pathlib
import posixpath
import sqlite3
import sys
import zipfile

import xlsxwriter
from lxml import etree

cases = json.loads(pathlib.Path(sys.argv[1]).read_text())
main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"


def xlsx_parts(count):
    output = io.BytesIO()
    with xlsxwriter.Workbook(output, {"in_memory": True}) as workbook:
        for index in range(count):
            workbook.add_worksheet(f"S{index + 1}")
    with zipfile.ZipFile(io.BytesIO(output.getvalue())) as archive:
        workbook = etree.fromstring(archive.read("xl/workbook.xml"))
        return [int(sheet.get("sheetId")) for sheet in workbook.findall(f".//{{{main}}}sheet")], archive.namelist()


with sqlite3.connect(":memory:") as database:
    database.executescript("create table ids(id integer primary key); create table parts(path text primary key collate nocase);")
    for case in cases:
        workbook = case["workbook"]
        parent = posixpath.dirname(workbook)
        if count := case.get("series"):
            ids, parts = xlsx_parts(count)
        else:
            ids, parts = case["ids"], case["xml"] + case["opc"]
        database.execute("delete from ids")
        database.execute("delete from parts")
        database.executemany("insert or ignore into ids values (?)", ((number,) for number in ids))
        database.executemany("insert or ignore into parts values (?)", ((path.lstrip("/"),) for path in parts))
        sequence = "with recursive candidates(n) as (values(1) union all select n+1 from candidates where n<:bound)"
        sheet_id = database.execute(sequence + " select n from candidates left join ids on ids.id=n where id is null limit 1", {"bound": len(ids) + 1}).fetchone()[0]
        part = database.execute(
            sequence + " select printf('worksheets/sheet%d.xml', n) as target from candidates left join parts"
            " on parts.path=printf('%sworksheets/sheet%d.xml', :prefix, n) where parts.path is null limit 1",
            {"bound": len(parts) + 1, "prefix": f"{parent}/" if parent else ""},
        ).fetchone()[0]
        actual = [sheet_id, posixpath.join(parent, part), part]
        assert actual == case["expected"], (case["name"], actual)
print(f"SQLite and XLSX package oracle matched {len(cases)} cases")
