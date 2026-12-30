from collections import defaultdict
from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import sys

from openpyxl import load_workbook


folder = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"), parse_float=Decimal)
estimate = fixture["estimate"]
positions = [item for item in estimate["items"] if item["kind"] == "item"]
bids = fixture["bids"]
cent = Decimal("0.01")


def amounts_for(bid):
    default_rate = bid.get("tax", estimate["tax"])
    net_by_rate = defaultdict(Decimal)
    for position in positions:
        item = position | bid.get("changes", {}).get(position["id"], {})
        rate = Decimal(item.get("tax", default_rate)) / 100
        net_by_rate[rate] += (Decimal(item["price"]) * item["quantity"]).quantize(cent, rounding=ROUND_HALF_UP)
    return [
        (rate, net, tax, net + tax)
        for rate, net in sorted(net_by_rate.items())
        for tax in [(rate * net).quantize(cent, rounding=ROUND_HALF_UP)]
    ]


def numeric(cells):
    assert all(cell.data_type == "n" and cell.value is not None for cell in cells)
    return tuple(Decimal(str(cell.value)) for cell in cells)


oracle = [amounts_for(bid) for bid in [{}, *bids]]
assert [list(row) for offers in oracle for row in offers] == fixture["expected"]["allocationRows"]

for language, sheet_names, mixed, rate_header, note, estimate_name in [
    ("en", ["Summary", "Positions", "VAT breakdown"], "Mixed", "VAT rate", "Position VAT differs from the estimate", "Estimate"),
    ("de", ["Übersicht", "Positionen", "MwSt.-Aufschlüsselung"], "Gemischt", "MwSt.-Satz", "Positions-MwSt. weicht von der Schätzung ab", "Schätzung"),
]:
    workbook = load_workbook(folder / f"mixed-{language}.xlsx")
    assert workbook.sheetnames == sheet_names
    summary, detail, vat = workbook.worksheets
    assert summary.freeze_panes == "A6"
    assert detail.freeze_panes == "E5"
    assert vat.freeze_panes == "A4"
    assert str(detail.merged_cells).split().count("E3:G3") == 1
    assert detail["G4"].value == vat["B3"].value == rate_header
    assert detail["G5"].value is None
    assert all(cell.data_type != "f" for sheet in workbook for row in sheet.iter_rows() for cell in row)
    for index, expected in enumerate(fixture["expected"]["positionRates"], start=6):
        rates = tuple(detail[f"{col}{index}"] for col in ["G", "J", "M", "P", "S"])
        assert numeric(rates) == tuple(expected)
        assert all(cell.number_format.endswith("%") for cell in rates)
    row = 4
    for index, (name, allocations) in enumerate(zip([estimate_name, *(bid["name"] for bid in bids)], oracle)):
        summary_row = index + 6
        assert summary[f"B{summary_row}"].value == name
        assert summary[f"F{summary_row}"].value == mixed
        assert numeric(tuple(summary[f"{col}{summary_row}"] for col in "EGH")) == tuple(map(sum, zip(*(a[1:] for a in allocations))))
        if index:
            assert summary[f"A{summary_row}"].value == fixture["expected"]["ranks"][index - 1]
            assert (summary[f"L{summary_row}"].value or "") == (note if fixture["expected"]["differentVat"][index - 1] else "")
        for allocation in allocations:
            assert vat[f"A{row}"].value == name
            assert numeric(tuple(vat[f"{col}{row}"] for col in "BCDE")) == allocation
            assert vat[f"B{row}"].number_format.endswith("%")
            row += 1
    assert row - 1 == vat.max_row

print("Openpyxl verified both mixed-VAT workbooks against the Decimal allocation oracle.")
