"""📚 Verify neutral workbook sheet ordering with Openpyxl."""
from pathlib import Path
from tempfile import TemporaryDirectory
from openpyxl import Workbook, load_workbook

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "✏️s").is_dir())
fixture = next((workspace / "✏️s").rglob("📚️workbook-discovery/sheets.txt"))
names = fixture.read_text().splitlines()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="workbook-discovery-", dir=generated) as work:
    path = Path(work) / "source.xlsx"
    book = Workbook()
    book.active.title = names[0]
    for name in names[1:]:
        book.create_sheet(name)
    book.save(path)
    book.close()
    reopened = load_workbook(path, read_only=True)
    assert reopened.sheetnames == names, reopened.sheetnames
    reopened.close()
print("Openpyxl matches the neutral workbook sheet order")
