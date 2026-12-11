"""🪢️ Oracle of the tied canopy: pin at the wall plus a tie rod to a wall point 1 m above, UDL self-weight and a point load, anastruct truss reference.

@see https://anastruct.readthedocs.io
@see ./🥒️.feature
"""
import importlib.util
import math
from pathlib import Path

_spec = importlib.util.spec_from_file_location("structure_oracle", Path(__file__).resolve().parents[1] / "🏗️structure-oracle" / "🐍️.py")
oracle = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(oracle)

from anastruct import SystemElements

from semio_repo_test import Adapter, Outcome

E_PA, A, I, C, L, H, P, G = 2.1e11, 2.85e-3, 1.943e-5, 0.1, 2.0, 1.0, 500.0, 9.81
Q = 800.0
ROD_DEG = math.degrees(math.atan2(-H, L))


def build():
    return {
        "case": "🪢️tied-canopy", "gravityMS2": G, "dynamics": "quasi-static", "kind": "structural",
        "materials": [{"id": "steel", "elasticModulusPa": E_PA}],
        "root": {"x": 0, "y": 0, "angleDeg": 0},
        "bones": [{"id": "canopy", "parent": None, "x": 0, "y": 0, "angleDeg": 0, "lengthM": L, "mass": {"kg": Q * L / G, "comX": L / 2, "comY": 0, "distribution": "uniform"}, "section": {"areaM2": A, "secondMomentM4": I, "extremeFibreM": C, "material": "steel"}}],
        "anchors": [
            {"id": "wall-pin", "bone": "canopy", "x": 0, "y": 0, "kind": "support", "support": "pin"},
            {"id": "tie-rod", "bone": "canopy", "x": L, "y": 0, "kind": "support", "support": "roller", "normalDeg": ROD_DEG},
        ],
        "contacts": [], "supports": ["wall-pin", "tie-rod"],
        "loads": [{"id": "snow", "bone": "canopy", "at": {"x": L / 2, "y": 0}, "fxN": 0, "fyN": -P}],
        "scenarios": [],
    }


def solved():
    ss = SystemElements()
    ss.add_element([[0, 0], [L / 2, 0]], EA=E_PA * A, EI=E_PA * I)
    ss.add_element([[L / 2, 0], [L, 0]], EA=E_PA * A, EI=E_PA * I)
    ss.add_truss_element([[L, 0], [0, H]], EA=E_PA * 5e-4)
    ss.add_support_hinged([1, 4])
    ss.q_load(q=-Q, element_id=[1, 2])
    ss.point_load(2, Fy=-P)
    ss.solve()
    return ss


SS = solved()
ROD = SS.get_element_results(3)
PIN = SS.get_node_results_system(1)
WALL = SS.get_node_results_system(4)
BEAM = SS.get_element_results(1)
TIP = SS.get_element_results(2)


def rod_tension(ctx):
    rad = math.radians(ROD_DEG)
    fx, fy = float(-WALL["Fx"]), float(-WALL["Fy"])
    return Outcome({"tensionN": float(abs(ROD["Nmax"])), "analyticTensionN": (Q * L**2 / 2 + P * L / 2) * math.hypot(L, H) / L, "acrossN": -fx * math.sin(rad) + fy * math.cos(rad)})


def pin_reaction(ctx):
    return Outcome({"pinFxN": float(-PIN["Fx"]), "pinFyN": float(-PIN["Fy"])})


def equilibrium(ctx):
    total = float(-PIN["Fy"] - WALL["Fy"])
    return Outcome({"balanced": abs(total - (Q * L + P)) < 1e-6 * (Q * L + P) and abs(float(PIN["Fx"] + WALL["Fx"])) < 1e-6 * (Q * L + P)})


def canopy_axial(ctx):
    return Outcome({"axialN": float(-abs(BEAM["Nmax"])), "compressed": float(BEAM["Nmax"]) < 0 and float(TIP["Nmax"]) < 0})


def support_moments(ctx):
    return Outcome({"pinNm": float(PIN["Tz"]), "tipNm": float(TIP["Mmax"])})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("rod-tension", rod_tension)
        .oracle("pin-reaction", pin_reaction)
        .oracle("equilibrium", equilibrium)
        .oracle("canopy-axial", canopy_axial)
        .oracle("support-moments", support_moments)
    )
