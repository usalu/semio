#!/usr/bin/env python3
"""🧪 Create and check a cross-workbook style fixture with openpyxl."""

import argparse
from copy import copy
from pathlib import Path
from xml.etree import ElementTree as ET

from openpyxl import Workbook, load_workbook
from openpyxl.styles import Alignment, Border, Color, Font, PatternFill, Protection, Side
from openpyxl.writer.theme import theme_xml


ROOT = Path(__file__).resolve().parent
OUTPUT = ROOT / "🗑️generated" / "style-cross-workbook"
SOURCE_ACCENT = "18A558"
DESTINATION_ACCENT = "DF5627"
NS = {"a": "http://schemas.openxmlformats.org/drawingml/2006/main"}


def theme_with_accent(rgb):
    root = ET.fromstring(theme_xml)
    color = root.find(".//a:clrScheme/a:accent1/a:srgbClr", NS)
    if color is None:
        raise ValueError("default theme has no accent1 RGB")
    color.set("val", rgb)
    return ET.tostring(root, encoding="utf-8", xml_declaration=True)


def theme_rgb(workbook, index):
    scheme = ET.fromstring(workbook.loaded_theme).find(".//a:clrScheme", NS)
    names = ["lt1", "dk1", "lt2", "dk2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink"]
    if scheme is None or index >= len(names):
        raise ValueError("unsupported theme color index")
    node = scheme.find(f"a:{names[index]}", NS)
    if node is None or len(node) != 1:
        raise ValueError("missing theme color")
    return (node[0].get("val") or node[0].get("lastClr") or "").upper()


def color_appearance(color, workbook):
    if color is None:
        return None
    if color.type == "theme":
        if color.tint != 0:
            raise ValueError("this oracle only supports zero-tint theme colors")
        return "FF" + theme_rgb(workbook, color.theme)
    if color.type == "rgb":
        return color.rgb.upper()
    return (color.type, getattr(color, color.type), color.tint)


def appearance(cell):
    wb = cell.parent.parent
    font, fill, border, alignment, protection = cell.font, cell.fill, cell.border, cell.alignment, cell.protection
    def side(value):
        return None if value is None else (value.style, color_appearance(value.color, wb))
    return {
        "number_format": cell.number_format,
        "font": (font.name, font.sz, font.bold, font.italic, font.underline, color_appearance(font.color, wb)),
        "fill": (fill.fill_type, color_appearance(fill.fgColor, wb), color_appearance(fill.bgColor, wb)),
        "border": tuple(side(getattr(border, name)) for name in ("left", "right", "top", "bottom")),
        "alignment": (alignment.horizontal, alignment.vertical, alignment.wrap_text, alignment.text_rotation),
        "protection": (protection.locked, protection.hidden),
    }


def preserve_appearance(color, source):
    if color is None or color.type != "theme":
        return copy(color)
    return Color(rgb=color_appearance(color, source))


def golden_transfer(source, target):
    target.value = source.value
    target.number_format = source.number_format
    font = copy(source.font)
    font.color = preserve_appearance(font.color, source.parent.parent)
    target.font = font
    fill = copy(source.fill)
    fill.fgColor = preserve_appearance(fill.fgColor, source.parent.parent)
    fill.bgColor = preserve_appearance(fill.bgColor, source.parent.parent)
    target.fill = fill
    border = copy(source.border)
    for name in ("left", "right", "top", "bottom"):
        item = copy(getattr(border, name))
        if item is not None:
            item.color = preserve_appearance(item.color, source.parent.parent)
            setattr(border, name, item)
    target.border = border
    target.alignment = copy(source.alignment)
    target.protection = copy(source.protection)


def make_fixtures():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    source, destination = Workbook(), Workbook()
    source.active.title = destination.active.title = "Sheet"
    source.loaded_theme = theme_with_accent(SOURCE_ACCENT)
    destination.loaded_theme = theme_with_accent(DESTINATION_ACCENT)
    cell = source.active["A1"]
    cell.value = 0.125
    cell.number_format = '0.0% "source"'
    cell.font = Font(name="Arial", size=15, bold=True, italic=True, color=Color(theme=4, tint=0))
    cell.fill = PatternFill(fill_type="solid", fgColor="FF13579B")
    cell.border = Border(left=Side(style="thin", color=Color(theme=4, tint=0)), right=Side(style="double", color="FF112233"), top=Side(style="dashed", color="FF445566"), bottom=Side(style="medium", color="FF778899"))
    cell.alignment = Alignment(horizontal="center", vertical="top", wrap_text=True, text_rotation=15)
    cell.protection = Protection(locked=False, hidden=True)
    target = destination.active["A1"]
    target.value = 77
    target.font = Font(name="Courier New", color=Color(theme=4, tint=0))
    sentinel = destination.active["C3"]
    sentinel.value = "keep"
    sentinel.number_format = "0.00"
    sentinel.fill = PatternFill(fill_type="solid", fgColor="FFABCDEF")
    sentinel.border = Border(bottom=Side(style="thick", color="FF123456"))
    source.save(OUTPUT / "source.xlsx")
    destination.save(OUTPUT / "destination.xlsx")
    src = load_workbook(OUTPUT / "source.xlsx")
    dst = load_workbook(OUTPUT / "destination.xlsx")
    assert src.active["A1"].style_id == dst.active["A1"].style_id != 0, "style IDs must collide"
    assert appearance(src.active["A1"]) != appearance(dst.active["A1"]), "colliding styles must differ"
    assert theme_rgb(src, 4) == SOURCE_ACCENT and theme_rgb(dst, 4) == DESTINATION_ACCENT
    golden_transfer(src.active["A1"], dst.active["A1"])
    dst.save(OUTPUT / "golden.xlsx")
    verify(OUTPUT / "golden.xlsx")
    print(f"Fixtures and golden oracle: {OUTPUT}")


def verify(candidate):
    source = load_workbook(OUTPUT / "source.xlsx")
    before = load_workbook(OUTPUT / "destination.xlsx")
    after = load_workbook(candidate)
    src, dst = source["Sheet"]["A1"], after["Sheet"]["A1"]
    assert dst.value == src.value, f"value mismatch: {dst.value!r} != {src.value!r}"
    assert appearance(dst) == appearance(src), f"source style appearance mismatch: {appearance(dst)!r} != {appearance(src)!r}"
    sentinel_before, sentinel_after = before["Sheet"]["C3"], after["Sheet"]["C3"]
    assert sentinel_after.value == sentinel_before.value, "sentinel value changed"
    assert appearance(sentinel_after) == appearance(sentinel_before), "sentinel style changed"
    assert theme_rgb(after, 4) == DESTINATION_ACCENT, "destination theme changed"
    print(f"PASS {candidate}: value, source appearance, destination theme and sentinel")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", type=Path, help="check a product-saved destination after running fixture generation")
    args = parser.parse_args()
    if args.verify:
        verify(args.verify)
    else:
        make_fixtures()
