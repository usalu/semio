import json
from pathlib import Path
from random import Random
from shapely.geometry import box
from shapely.ops import unary_union

def ordered_cut_area(cuts):
    marks = sorted({mark for x_lower, x_upper, _, _ in cuts for mark in (x_lower, x_upper)})
    vertical_order = sorted(enumerate(cuts), key=lambda row: (row[1][2], row[0]))
    total = 0.0
    for start, finish in zip(marks, marks[1:]):
        covered = 0.0
        high = float("-inf")
        for _, (x_lower, x_upper, z_lower, z_upper) in vertical_order:
            if x_lower <= start and finish <= x_upper:
                above_high = max(z_lower, high)
                if z_upper > above_high:
                    covered += z_upper - above_high
                high = max(high, z_upper)
        total += covered * (finish - start)
    return total

def geos_area(cuts):
    return unary_union([box(x_lower, z_lower, x_upper, z_upper)
                        for x_lower, x_upper, z_lower, z_upper in cuts]).area

fixture = Path(__file__).with_name("ifc-opening-cut-area.json")
cases = json.loads(fixture.read_text())["cases"]
for case in cases:
    assert geos_area(case["cuts"]) == case["area"], case
    assert ordered_cut_area(case["cuts"]) == case["area"], case

random = Random(231)
for _ in range(500):
    cuts = [(x, x + width, z, z + height)
            for x, z, width, height in
            (tuple(random.randint(-6, 8) for _ in range(2))
             + tuple(random.randint(1, 8) for _ in range(2))
             for _ in range(random.randint(0, 20)))]
    assert ordered_cut_area(cuts) == geos_area(cuts), cuts
print(f"{len(cases)} portable opening-cut cases and 500 seeded rectangle sets agree with GEOS")
