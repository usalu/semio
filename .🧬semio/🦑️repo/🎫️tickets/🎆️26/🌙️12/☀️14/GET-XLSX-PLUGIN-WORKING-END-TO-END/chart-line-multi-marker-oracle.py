"""🎯 Check how XLSX previews draw each authored series marker."""
import json
import os
import struct
import subprocess
import sys
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

from openpyxl import load_workbook

fixtures = Path(sys.argv[1])
probe = Path(sys.argv[2])
output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
suite = json.loads((fixtures / "chart-line-multi-marker.json").read_text(encoding="utf-8"))
chart_namespace = "{http://schemas.openxmlformats.org/drawingml/2006/chart}"
svg_namespace = "{http://www.w3.org/2000/svg}"


def pack_text(value):
    binary = value.encode("utf-8")
    return struct.pack("<I", len(binary)) + binary


def local(name):
    return name.rsplit("}", 1)[-1]


def pack_node(element):
    attrs = b"".join(pack_text(local(key)) + pack_text(value) for key, value in element.attrib.items())
    children = []
    if element.text:
        children.append(b"\x01" + pack_text(element.text))
    for child in element:
        children.append(pack_node(child))
        if child.tail:
            children.append(b"\x01" + pack_text(child.tail))
    return b"\x00" + pack_text(local(element.tag)) + struct.pack("<I", len(element.attrib)) + attrs + struct.pack("<I", len(children)) + b"".join(children)


for case in suite["cases"]:
    archive = output / f'multi-marker-{case["id"]}.xlsx'
    workbook = load_workbook(fixtures / "line-categories.xlsx")
    chart = workbook.active._charts[0]
    sizes = case.get("sizes", [None] * len(chart.ser))
    for series, symbol, size in zip(chart.ser, case["symbols"], sizes, strict=True):
        series.marker.symbol = symbol
        series.marker.size = size
    workbook.save(archive)
    reopened = load_workbook(archive).active._charts[0].ser
    for series, symbol, size, values in zip(reopened, case["symbols"], sizes, suite["series"], strict=True):
        assert series.marker.size == size, case["id"]
        assert (series.marker.symbol or "none") == symbol, case["id"]
        assert [point.v for point in series.cat.strRef.strCache.pt] == suite["categories"], case["id"]
        assert [point.v for point in series.val.numRef.numCache.pt] == values, case["id"]
    with zipfile.ZipFile(archive) as package:
        raw = ET.fromstring(package.read("xl/charts/chart1.xml"))
    authored = raw.findall(f".//{chart_namespace}lineChart/{chart_namespace}ser/{chart_namespace}marker/{chart_namespace}symbol")
    assert [symbol.attrib["val"] for symbol in authored] == case["symbols"]
    source = output / f'multi-marker-{case["id"]}.bin'
    source.write_bytes(pack_node(raw))
    env = {**os.environ, "CHART_LABEL_SVG": "1"}
    if case["visible"] is None:
        env["CHART_EXPECT_REJECT"] = "1"
    result = subprocess.check_output([probe, source], env=env, text=True).splitlines()
    if case["visible"] is None:
        assert result[0] == "rejected", case["id"]
        continue
    radii = [size or 5 for size, visible in zip(sizes, case["visible"], strict=True) if visible]
    scale = min(0.6, 18 / max(radii, default=5))
    for markup in result[2:4]:
        svg = ET.fromstring(markup)
        series = svg.findall(f"./{svg_namespace}polyline")
        assert len(series) == len(case["visible"])
        for line, symbol, size, visible in zip(series, case["symbols"], sizes, case["visible"], strict=True):
            colored = [node for node in svg if node.attrib.get("fill") == line.attrib["stroke"]]
            expected = [tuple(map(float, coordinate.split(","))) for coordinate in line.attrib["points"].split()] if visible else []
            assert len(colored) == len(expected), (case["id"], len(colored), len(expected))
            for node, (x, y) in zip(colored, expected, strict=True):
                radius = (size or 5) * scale
                def near(actual, expected):
                    return abs(float(actual) - expected) < 0.002
                if symbol == "circle":
                    assert local(node.tag) == "circle"
                    assert all(near(node.attrib[key], value) for key, value in (("cx", x), ("cy", y), ("r", radius)))
                elif symbol == "square":
                    assert local(node.tag) == "rect"
                    assert all(near(node.attrib[key], value) for key, value in (("x", x-radius), ("y", y-radius), ("width", 2*radius), ("height", 2*radius)))
                else:
                    assert local(node.tag) == "polygon"
                    points = [tuple(map(float, point.split(","))) for point in node.attrib["points"].split()]
                    wanted = [(x,y-radius), (x+radius,y), (x,y+radius), (x-radius,y)] if symbol == "diamond" else [(x,y-radius), (x+radius,y+radius), (x-radius,y+radius)]
                    assert len(points) == len(wanted)
                    assert all(near(ax, wx) and near(ay, wy) for (ax, ay), (wx, wy) in zip(points, wanted, strict=True))
        assert [text.text for text in svg.findall(f".//{svg_namespace}text") if text.text in suite["categories"]] == suite["categories"]
print(f'{len(suite["cases"])} openpyxl line marker cases agree with the preview')
