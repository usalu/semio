"""🐍️ Oracle for the cut and fill volumes: midpoint sampling of every grid cell with the standard library only. Prints the fixture's `expected` record."""
import json
import math
import pathlib

RADIUS = 6371008.8
SAMPLES = 700


def inside(ring, x, y):
    hit = False
    for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
        if (ay > y) != (by > y) and ax + (bx - ax) * (y - ay) / (by - ay) > x:
            hit = not hit
    return hit


def height(rows, column, row, u, v):
    south = len(rows) - 1 - row
    corner = lambda down, right: rows[south - down][column + right] / 1000
    if u + v <= 1:
        return corner(0, 0) * (1 - u - v) + corner(1, 0) * v + corner(0, 1) * u
    return corner(0, 1) * (1 - v) + corner(1, 0) * (1 - u) + corner(1, 1) * (u + v - 1)


def integrate(grid, ring, reference):
    west, south, east, north = grid["bounds"]
    rows = grid["rowsMillimetres"]
    columns, lines = len(rows[0]) - 1, len(rows) - 1
    above = below = 0.0
    for row in range(lines):
        for column in range(columns):
            for j in range(SAMPLES):
                v = (j + 0.5) / SAMPLES
                latitude = north - (row + v) * (north - south) / lines
                area = RADIUS ** 2 * math.radians((east - west) / columns / SAMPLES) * math.radians((north - south) / lines / SAMPLES) * math.cos(math.radians(latitude))
                for i in range(SAMPLES):
                    u = (i + 0.5) / SAMPLES
                    if ring and not inside(ring, west + (column + u) * (east - west) / columns, latitude):
                        continue
                    difference = height(rows, column, row, u, v) - reference
                    if difference > 0:
                        above += difference * area
                    else:
                        below -= difference * area
    return {"above": round(above), "below": round(below)}


if __name__ == "__main__":
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
    print(json.dumps({case["id"]: integrate(fixture["grid"], case["ring"], case["reference"]) for case in fixture["cases"]}, ensure_ascii=False))
