"""🧪 Verify neutral worksheet clearing and style preservation with OpenPyXL."""

from io import BytesIO
from pathlib import Path

from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font


def round_trip(workbook):
    """🔄 Read the independent workbook file emitted by OpenPyXL."""
    destination = BytesIO()
    workbook.save(destination)
    return load_workbook(BytesIO(destination.getvalue()))


def verify(fixture):
    """📋 Check clearing, retained formatting, and restored cell values."""
    points = [tuple(map(int, line.split(","))) for line in fixture.read_text().splitlines()]
    originals = tuple(range(1, len(points) + 1))
    for styled in (False, True):
        workbook = Workbook()
        for (row, column), value in zip(points, originals):
            workbook.active.cell(row, column + 1).value = value
        if styled:
            row, column = points[0]
            workbook.active.cell(row, column + 1).font = Font(bold=True)
        for row, column in points:
            workbook.active.cell(row, column + 1).value = None
        workbook = round_trip(workbook)
        assert tuple(workbook.active.cell(row, column + 1).value for row, column in points) == (None,) * len(points)
        row, column = points[0]
        assert bool(workbook.active.cell(row, column + 1).font.bold) is styled
        for (row, column), value in zip(points, originals):
            workbook.active.cell(row, column + 1).value = value
        reopened = round_trip(workbook)
        assert tuple(reopened.active.cell(row, column + 1).value for row, column in points) == originals


def verify_real(fixture):
    """🗂 Verify the two occupied coordinates in the exhaustive workbook."""
    workbook = load_workbook(fixture)
    worksheet = workbook.worksheets[1]
    coordinates = ("B2", "B3")
    originals = tuple(worksheet[address].value for address in coordinates)
    assert originals == (5, 11)
    for address in coordinates:
        worksheet[address].value = None
    workbook = round_trip(workbook)
    worksheet = workbook.worksheets[1]
    assert all(worksheet[address].value is None for address in coordinates)
    for address, original in zip(coordinates, originals):
        worksheet[address].value = original
    assert tuple(round_trip(workbook).worksheets[1][address].value for address in coordinates) == originals


if __name__ == "__main__":
    root = next(parent for parent in Path(__file__).resolve().parents if (parent / "✏️s").is_dir())
    fixture = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-cells/clear-fixture.txt"
    verify(fixture)
    verify_real(root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📕️reuse-marketplaces.xlsx")
    print("OpenPyXL verified neutral styled and unstyled clear and restore plus the real workbook coordinates.")
