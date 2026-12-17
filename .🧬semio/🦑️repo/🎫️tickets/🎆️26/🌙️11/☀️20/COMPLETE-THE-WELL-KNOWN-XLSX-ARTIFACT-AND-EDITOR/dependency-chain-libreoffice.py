"""🔗 Checks the neutral reverse-order dependency chain with SQLite and LibreOffice."""
import json
from pathlib import Path
import sqlite3
import subprocess
from tempfile import TemporaryDirectory

from openpyxl import Workbook, load_workbook

ticket = Path(__file__).resolve().parent
workspace = next(path for path in ticket.parents if (path / "✏️s").is_dir())
fixture = next((workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx").rglob("dependency-chain.json"))
law = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
verification = db.execute("""
    WITH RECURSIVE chain(n, value) AS (
        SELECT 0, ?
        UNION ALL
        SELECT n + 1, value + ? FROM chain WHERE n < ?
    )
    SELECT value FROM chain WHERE n IN (1, ?) ORDER BY n
""", (law["seed"], law["increment"], law["formulas"], law["formulas"])).fetchall()
assert verification == [(law["expectedLast"],), (law["expectedFirst"],)]
branch = law["branch"]
branch_increment = law["increment"] * branch["factor"]
verification = db.execute("""
    WITH RECURSIVE chain(n, value) AS (
        SELECT 0, ?
        UNION ALL
        SELECT n + 1, value + ? FROM chain WHERE n < ?
    )
    SELECT value FROM chain WHERE n IN (1, ?) ORDER BY n
""", (law["seed"], branch_increment, branch["count"], branch["count"])).fetchall()
assert verification == [(branch["expectedLast"],), (branch["expectedFirst"],)]

with TemporaryDirectory(prefix="formula-chain-", dir=ticket / "🗑️generated") as temporary:
    directory = Path(temporary)
    destination = directory / "out"
    destination.mkdir()
    source = directory / "chain.xlsx"
    book = Workbook()
    sheet = book.active
    count = law["oraclePrefix"]
    for row in range(1, count + 1):
        sheet.cell(row, 1, f"=A{row + 1}+{law['increment']}")
        sheet.cell(row, 3, f"=C{row + 1}+D{row}")
        sheet.cell(row, 4, branch_increment)
    sheet.cell(count + 1, 1, law["seed"])
    sheet.cell(count + 1, 3, law["seed"])
    book.save(source)
    book.close()
    subprocess.run(["soffice", "-env:UserInstallation=" + (directory / "profile").as_uri(), "--headless", "--convert-to", "xlsx", "--outdir", str(destination), str(source)], check=True, stdout=subprocess.DEVNULL)
    result = load_workbook(destination / source.name, data_only=True)
    actual = [result.active.cell(row, 1).value for row in range(1, count + 2)]
    actual_branch = [result.active.cell(row, 3).value for row in range(1, count + 2)]
    result.close()
    assert actual_branch == [law["seed"] + (count + 1 - row) * branch_increment for row in range(1, count + 2)]
    assert actual == [law["seed"] + (count + 1 - row) * law["increment"] for row in range(1, count + 2)]
print(f"SQLite matched {law['formulas']} links per case; LibreOffice matched {law['oraclePrefix']} one- and two-reference links")
