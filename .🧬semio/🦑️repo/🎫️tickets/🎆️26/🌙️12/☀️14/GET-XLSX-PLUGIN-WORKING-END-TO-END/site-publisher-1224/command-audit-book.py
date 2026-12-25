"""📗️ Writes the realistic workbooks of the command audit with openpyxl: `command-audit-book.py <out-folder>`."""
import datetime, sys, openpyxl
from openpyxl.worksheet.table import Table

out = sys.argv[1]
book = openpyxl.Workbook()
orders = book.active
orders.title = "Orders"
orders.append(["Item", "Qty", "Price", "Date", "Note", "Total"])
rows = [("apple", 5, 1.5, 5, "red, sweet"), ("pear", 3, 2, 9, "green, soft"), ("plum", 8, 0.5, 2, "small"), ("apple", 5, 1.5, 5, "red, sweet"), ("fig", 2, 4, 20, "dried, imported"), ("kiwi", 9, 0.75, 14, "sour"), ("pear", 3, 2, 28, "ripe"), ("apple", 7, 1.25, 1, "crisp, local")]
for at, (item, qty, price, day, note) in enumerate(rows, start=2):
    orders.append([item, qty, price, datetime.date(2026, 3, day), note, f"=B{at}*C{at}"])
    orders.cell(at, 4).number_format = "yyyy-mm-dd"
orders["A11"] = "Sum"
orders["B11"] = "=SUM(B2:B9)"
orders["F11"] = "=SUM(F2:F9)"
for column, width in zip("ABCDEF", (12, 8, 8, 14, 20, 10)):
    orders.column_dimensions[column].width = width
stock = book.create_sheet("Stock")
for line in (["Fruit", "Stock"], ["apple", 40], ["pear", 25], ["plum", 10]):
    stock.append(line)
stock.add_table(Table(displayName="StockTable", ref="A1:B4"))
stock["D1"] = "=Orders!B11"
stock["D2"] = "a b c"
stock["D3"] = "d e f"
book.save(f"{out}/audit.xlsx")

big = openpyxl.Workbook(write_only=True)
sheet = big.create_sheet("Big")
sheet.append([f"h{column}" for column in range(1, 31)])
for row in range(2, 1001):
    sheet.append([f"row {row}" if column == 1 else f"=B{row}+C{row}" if column == 30 else row * 100 + column for column in range(1, 31)])
big.save(f"{out}/big.xlsx")

for links in (1024, 4096):
    chain = openpyxl.Workbook(write_only=True)
    sheet = chain.create_sheet("Chain")
    sheet.append(["=A2+1", 1])
    for row in range(2, links):
        sheet.append([f"=A{row + 1}+1"])
    sheet.append(["=$B$1"])
    chain.save(f"{out}/chain{links}.xlsx")
