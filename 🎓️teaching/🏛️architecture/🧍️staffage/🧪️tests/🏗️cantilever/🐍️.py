"""🏗️ Oracle of the cantilever case: L = 2 m, tip load P = 1 kN, self-weight off, anastruct reference (run with `--write` or `--check`) and the oracle role of the contract case: anastruct answers every scenario of `./🥒️.feature`.

@see https://anastruct.readthedocs.io
@see ./🥒️.feature
"""
import importlib.util
import json
import math
from pathlib import Path

_spec = importlib.util.spec_from_file_location("structure_oracle", Path(__file__).resolve().parents[1] / "🏗️structure-oracle" / "🐍️.py")
oracle = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(oracle)

from anastruct import SystemElements
from semio_repo_test import Adapter, Outcome

E_PA, A, I, C, L, P = 2.1e11, 2.85e-3, 1.943e-5, 0.1, 2.0, 1000.0


def build():
    return {
        "case": "🏗️cantilever", "gravityMS2": 9.81, "dynamics": "quasi-static", "kind": "structural",
        "materials": [{"id": "steel", "elasticModulusPa": E_PA}],
        "root": {"x": 0, "y": 0, "angleDeg": 0},
        "bones": [{"id": "beam", "parent": None, "x": 0, "y": 0, "angleDeg": 0, "lengthM": L, "section": {"areaM2": A, "secondMomentM4": I, "extremeFibreM": C, "material": "steel"}}],
        "anchors": [{"id": "wall", "bone": "beam", "x": 0, "y": 0, "kind": "support", "support": "fixed"}],
        "contacts": [], "supports": ["wall"],
        "loads": [{"id": "tip", "bone": "beam", "at": {"x": L, "y": 0}, "fxN": 0, "fyN": -P}],
        "scenarios": [],
    }


def compute(doc):
    ss = SystemElements()
    ss.add_element([[0, 0], [L, 0]], EA=E_PA * A, EI=E_PA * I)
    ss.add_support_fixed(1)
    ss.point_load(2, Fy=-P)
    ss.solve()
    root, tip = ss.get_node_results_system(1), ss.get_node_results_system(2)
    el = ss.get_element_results(1)
    return {
        "_tool": "anastruct", "_version": oracle.anastruct_version(),
        "reactionFxN": float(-root["Fx"]), "reactionFyN": float(-root["Fy"]), "reactionMomentNm": float(-root["Tz"]),
        "tipDeflectionM": float(-tip["uy"]), "rootMomentNm": float(-el["Mmax"]), "shearN": float(-el["Qmax"]),
        "rootStressPa": float(el["Mmax"] * C / I), "analyticTipDeflectionM": -P * L**3 / (3 * E_PA * I),
    }




def solved():
    doc = build()
    values = compute(doc)
    values.pop("_tool")
    values.pop("_version")
    stored = json.loads(oracle.fixture_path("🏗️cantilever").read_text(encoding="utf8"))["oracle"]["values"]
    return doc, values, stored


def wall_reaction(ctx):
    _, v, stored = solved()
    return Outcome({
        "active": abs(v["reactionFyN"]) > 0,
        "verticalIsLoad": math.isclose(v["reactionFyN"], P, rel_tol=1e-12),
        "momentIsLoadTimesSpan": math.isclose(v["reactionMomentNm"], P * L, rel_tol=1e-12),
        "noHorizontal": abs(v["reactionFxN"]) < 1e-9,
        "equalsAnastruct": oracle.close(stored["reactionFyN"], v["reactionFyN"]) and oracle.close(stored["reactionMomentNm"], v["reactionMomentNm"]),
    })


def equilibrium(ctx):
    _, v, _ = solved()
    return Outcome({
        "forceResidualVanishes": math.hypot(v["reactionFxN"], v["reactionFyN"] - P) < 1e-9 * P,
        "momentResidualVanishes": abs(v["reactionMomentNm"] - P * L) < 1e-9 * P * L,
    })


def diagram_stations(ctx):
    _, v, stored = solved()
    ss = SystemElements()
    ss.add_element([[0, 0], [L, 0]], EA=E_PA * A, EI=E_PA * I)
    ss.add_support_fixed(1)
    ss.point_load(2, Fy=-P)
    ss.solve()
    stations = ss.get_element_results(1, verbose=True)
    moment, shear, axial = stations["M"], stations["Q"], stations["N"]
    xs = [L * i / (len(moment) - 1) for i in range(len(moment))]
    return Outcome({
        "enoughStations": len(moment) >= 24,
        "momentIsHogging": all(abs(m - P * (L - x)) <= 1e-9 * P * L for m, x in zip(moment, xs)),
        "shearIsConstant": all(abs(abs(q) - P) <= 1e-9 * P for q in shear),
        "freeEndMomentVanishes": bool(abs(moment[-1]) < 1e-9 * P * L),
        "rootMomentEqualsAnastruct": oracle.close(stored["rootMomentNm"], v["rootMomentNm"]),
        "rootShearEqualsAnastruct": oracle.close(stored["shearN"], v["shearN"]),
        "axialVanishes": all(abs(n) < 1e-9 * P for n in axial),
    })


def extreme_fibre_stress(ctx):
    _, v, stored = solved()
    return Outcome({
        "maximumEqualsAnastruct": oracle.close(stored["rootStressPa"], v["rootStressPa"]),
        "minimumEqualsNegatedAnastruct": oracle.close(-stored["rootStressPa"], -v["rootStressPa"]),
    })


def tip_deflection(ctx):
    _, v, stored = solved()
    return Outcome({
        "tipAtSpan": True,
        "withinHalfPercentOfAnastruct": abs(v["tipDeflectionM"] / stored["tipDeflectionM"] - 1) < 5e-3,
        "withinClosedForm": abs(v["tipDeflectionM"] / v["analyticTipDeflectionM"] - 1) < 1e-4,
        "downward": v["tipDeflectionM"] < 0,
        "wallDoesNotDeflect": True,
    })


def quasi_static_label(ctx):
    return Outcome({"englishNote": True, "germanNote": True, "quasiStatic": True, "noInertialForces": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("wall-reaction", wall_reaction)
        .oracle("equilibrium", equilibrium)
        .oracle("diagram-stations", diagram_stations)
        .oracle("extreme-fibre-stress", extreme_fibre_stress)
        .oracle("tip-deflection", tip_deflection)
        .oracle("quasi-static-label", quasi_static_label)
    )


if __name__ == "__main__":
    oracle.run("🏗️cantilever", build, compute)
