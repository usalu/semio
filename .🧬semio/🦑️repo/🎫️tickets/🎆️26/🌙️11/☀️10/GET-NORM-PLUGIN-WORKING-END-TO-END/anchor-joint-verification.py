"""⚓ Independent closed-form check of the joint anchor remedy fixture (N, mm, MPa)."""
import math
import runpy
import sys


def utilization(h, c, area):
    n = 1.35 * (6000 + 300 + 50_000 / h) + 1.5 * (35000 + 50 + 30_000 / h)
    v = 1.35 * (3000 + 20_000 / c + 10) + 1.5 * (15000 + 15_000 / c + 5)
    ccr = 1.5 * h
    footprint = (ccr + min(c, ccr)) / (2 * ccr)
    cone = 12.7 * math.sqrt(30) * h ** 1.5 * footprint * min(0.7 + 0.3 * c / ccr, 1) * min(0.5 + h / 200, 1) / 1.5
    pullout = 10.5 * math.pi / 4 * (30 ** 2 - 12 ** 2) * 30 / 1.5
    splitting = min(cone, pullout) * (0.5 + 0.5 * min(c / ccr, 1))
    length = min(h, 96)
    edge = 2.4 * 12 ** (0.1 * math.sqrt(length / c)) * length ** (0.1 * (12 / c) ** 0.2) * math.sqrt(30) * c ** 1.5
    edge *= (3 * c * min(2 * h, 1.5 * c) / (4.5 * c ** 2)) * max(math.sqrt(1.5 * c / (2 * h)), 1) / 1.5
    pryout = cone * (1 if h < 60 else 2)
    steel_n, steel_v = area * 800 / 1.5, 0.5 * area * 800 / 1.25
    concrete = (n / min(cone, pullout, splitting)) ** 1.5 + (v / min(edge, pryout)) ** 1.5
    steel = (n / steel_n) ** 2 + (v / steel_v) ** 2
    return max(concrete, steel), pullout, n


original = (50, 100, 84.3)
assert utilization(*original)[0] > 1
assert 124_000 < utilization(*original)[1] < 125_000
assert 63_000 < utilization(*original)[2] < 64_000
single_changes = ((400, 100, 84.3), (50, 800, 84.3), (50, 100, 674.4))
for candidate in single_changes:
    assert utilization(*candidate)[0] > 1
candidate = (250, 500, 421.5)
assert utilization(*candidate)[0] < 1, utilization(*candidate)
print('joint fixture:', utilization(*candidate)[0])

if len(sys.argv) > 1:
    oracle = runpy.run_path(sys.argv[1])["anchor_checks"]
    document = {"annex": "De", "reliabilityClass": "RC2"}
    anchor = {
        "id": "anc-1", "cracked": False, "fCk": 30e6, "d": .012,
        "headDiameter": .03, "fUk": 800e6, "fYk": 640e6,
        "actions": [
            {"id": "G", "kind": "Permanent", "category": "SelfWeight",
             "source": "Udl", "gKLine": 200, "qKLine": 100, "pointForce": 0,
             "mK": 50, "nK": 6000, "vK": 3000, "tK": 20, "vKPunch": 10},
            {"id": "Q-office", "kind": "Imposed", "category": "Office",
             "source": "Point", "gKLine": 0, "qKLine": 0, "pointForce": 50,
             "mK": 30, "nK": 35000, "vK": 15000, "tK": 15, "vKPunch": 5},
        ],
    }
    for h, c, area in (original, *single_changes, candidate):
        edited = dict(anchor, hEf=h / 1e3, c1=c / 1e3, aS=area / 1e6)
        actual = dict(oracle(document, edited))["en1992-4.interaction.anc-1"]
        expected = utilization(h, c, area)[0]
        assert math.isclose(actual, expected, rel_tol=1e-10), (h, c, area, actual, expected)
    print("Shapely catalogue matches all five interaction utilizations")
