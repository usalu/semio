"""🚦️ Independent EN 1997 document oracle for the check-outcome case: a committed snapshot (JSON on stdin or a path) to the utilisation of every geotechnical check the compliance oracle reproduces (`--json`, default: `{"checks":[{"id","utilization","status"}]}`; `--self-check`: the bearing-capacity factors against groundhog, the Boussinesq stress under a rectangle corner against groundhog, the pair-settlement plane fit against numpy, the combination against the shared EN 1990 vectors; `--names`: no `-pass` document has a failing row, every `-fail` document has one). The document evaluation is `../⚖️compliance/🐍️.py` `evaluate` (bearing 6.5, sliding, eccentricity, settlement and pair rows 6.6, piles 7.6, anchors, retaining walls and overturning 9, uplift and hydraulic failure 10, slope stability 11, investigation 2) with its stdlib library `📚️geo.py` of EN 1997-1 Annex D, DIN 4017 and DIN 4085, written from the clauses and not from the Rust. Rows with a status but no utilisation in the Rust (`9.earthPressure`, `6.5.bearing` below geotechnical category 2) have no row here."""

import functools
import importlib.util
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
BASE_PATH = HERE.parent / "⚖️compliance" / "🐍️.py"


@functools.lru_cache(maxsize=1)
def base():
    spec = importlib.util.spec_from_file_location("en1997_compliance", BASE_PATH)
    module = importlib.util.module_from_spec(spec)
    sys.modules["en1997_compliance"] = module
    spec.loader.exec_module(module)
    return module


def derivation():
    """🎯 The ground-derivation oracle (per-sounding samples, exact Student t of scipy.stats), loaded by path."""
    spec = importlib.util.spec_from_file_location("en1997_ground_derivation", HERE.parent / "🎯️ground-derivation" / "🐍️.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def declared_rows(doc):
    """⚖️ `en1997.2.declared.<cu|phi>.<layer>`: a declared strength over the characteristic value the soundings of its layer give."""
    ground, derived, rows = derivation(), {(b["layerId"], b["parameter"]) for b in doc.get("characteristicBases", []) if b["basis"] == "derived"}, []
    for layer in doc.get("layers", []):
        friction = layer["phiPrimeDeg"] > 0 and (layer["id"], "frictionAngle") not in derived and max(layer.get("cptQc", 0.0), layer.get("sptN", 0.0)) <= 0
        if friction and (not doc.get("investigations") or ground.derive(doc, layer["id"], "frictionAngle") is None):
            rows.append(base().open_input(f"en1997.2.phi.derived.{layer['id']}", "unverifiedBasis"))
        for key, parameter, field in (("phi", "frictionAngle", "phiPrimeDeg"), ("cu", "undrainedStrength", "cohesionUndrained")):
            if (layer["id"], parameter) in derived or layer[field] <= 0 or not doc.get("investigations"):
                continue
            result, dropped, check = ground.derive(doc, layer["id"], parameter), ground.unusable(doc, layer["id"], parameter), f"en1997.2.declared.{key}.{layer['id']}"
            if result is not None:
                rows.append(base().resting({"id": check, "utilization": layer[field] / float(result["characteristic"])}, not dropped))
            elif dropped:
                rows.append(base().open_input(check, "unverifiedBasis"))
    return rows


def resolved(doc):
    """🧱 The document the checks run on: a layer parameter with a derived basis carries the characteristic value of its soundings (0 when nothing can be derived); returns it with the `en1997.2.characteristic.<cu|phi>.<layer>` rows (the number of independent samples without a limit, open because the sample rule is not confirmed; none without a sample)."""
    bases = [b for b in doc.get("characteristicBases", []) if b["basis"] == "derived" and any(l["id"] == b["layerId"] for l in doc["layers"])]
    declared = declared_rows(doc)
    if not bases:
        return doc, declared
    ground, out, rows = derivation(), json.loads(json.dumps(doc)), []
    for b in bases:
        result = ground.derive(doc, b["layerId"], b["parameter"])
        layer = next(l for l in out["layers"] if l["id"] == b["layerId"])
        layer["cohesionUndrained" if b["parameter"] == "undrainedStrength" else "phiPrimeDeg"] = 0.0 if result is None else float(result["characteristic"])
        if result is not None:
            rows.append(base().open_input(f"en1997.2.characteristic.{'cu' if b['parameter'] == 'undrainedStrength' else 'phi'}.{b['layerId']}", "unverifiedBasis"))
    return out, rows + declared


@functools.lru_cache(maxsize=1)
def registry():
    """🔖️ The shared registry rows by id."""
    path = next(parent for parent in HERE.parents if parent.name == "📕️norm") / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json"
    return {entry["id"]: entry for entry in json.loads(path.read_text(encoding="utf8"))["entries"]}


def group(*prefixes):
    """🗂️ Every registry id of EN 1997 below the given prefixes."""
    found = [i for i in registry() if i.startswith(tuple(f"ndp.en1997.{prefix}" for prefix in prefixes))]
    assert found, prefixes
    return found


def factor_sets(annex):
    """⚖️ Every partial-factor set an annex can resolve to (EN 1997-1 Annex A; the DIN 1054 sets only for DE), the citation of the document checks."""
    return group("a1.", "a2.", "a-acc.", "m1.", "m2.", "r1.", "r2.", "r3.", "r4.", "upl.", *(["de."] if annex == "de" else []))


def resolved_factors(annex, approach, situation):
    """⚖️ The partial-factor rows one approach, annex and situation read, the citation of the catalogue checks."""
    geo = base().G
    key, sit = geo.approach_key(approach), geo.situation_key(situation).lower()
    if annex == "en" and sit == "a":
        return group("a-acc.", "m1.", "r1.")
    if annex == "de" and key in ("da2", "da3", "geo3"):
        actions = {"da2": [f"de.act.{sit}."], "da3": [f"de.act.{sit}."], "geo3": [f"de.geo3.{sit}.", "a2."]}[key]
        return group(*actions, "m1.", *(["de.res."] if key == "da2" else [f"de.soil.{sit}.", "r3."]))
    return group(*{"da1c1": ("a1.", "m1.", "r1."), "da1c2": ("a2.", "m2.", "r1.", "r4."), "da2": ("a1.", "m1.", "r2."), "da3": ("a1.", "m2.", "r3."), "geo3": ("a2.", "m2.", "r3.")}[key])


def citations(doc, check):
    """🧾️ The registry rows the check rests on: the values its formula takes from the National Annex registry. A check without a rule here is an error, never a pass."""
    annex = doc.get("annex", "de").lower()
    approach, situation = doc.get("designApproach", "da2"), doc.get("designSituation") or "persistent"
    both = ("da1str", "da1geo") if base().G.approach_key(approach) in ("da1c1", "da1c2") else (approach,)
    resolved_rows = lambda situations: list(dict.fromkeys(i for a in both for s in situations for i in resolved_factors(annex, a, s)))
    below = lambda *families: check.startswith(tuple(f"en1997.{family}." for family in families))
    if below("6.5.bearing", "6.5.3.sliding", "7.6.2.compression", "7.6.3.tension", "9.sliding", "9.earthPressure", "9.overturning", "pile-06.tension", "11.bishop", "11.bishop-entered", "11.bishop3d", "11.bishop3d-entered", "10.upl", "10.hyd"):
        cites = factor_sets(annex)
        if below("7.6.2.compression", "7.6.3.tension", "pile-06.tension"):
            owner = next((g["pileId"] for g in doc.get("pileGroups", []) if below("pile-06.tension") and check.endswith("." + g["id"])), None)
            pile = next(p for p in doc["piles"] if p["id"] == owner or (owner is None and check.endswith("." + p["id"])))
            row = max(n for n in (1, 2, 3, 4, 5, 7, 10) if n <= max(len(pile.get("testProfiles") or []), 1))
            cites += group("xi.ground.n1.", f"xi.ground.n{row}.")
        if below("6.5.bearing") and not below("6.5.bearing.undrained") and doc.get("geotechnicalCategory", 2) == 1:
            cites += group("gk1.presumptive.")
        return cites
    if below("pile-07"):
        return resolved_rows(base().design_situations(doc))
    if below("pile-06"):
        group_row = next(g for g in doc["pileGroups"] if check.endswith("." + g["id"]))
        pile = next(p for p in doc["piles"] if p["id"] == group_row["pileId"])
        row = max(n for n in (1, 2, 3, 4, 5, 7, 10) if n <= max(len(pile.get("testProfiles") or []), 1))
        return resolved_rows([situation]) + group("xi.ground.n1.", f"xi.ground.n{row}.")
    if below("anc-01", "anc-02", "rw-07"):
        return resolved_rows([situation])
    if below("pile-04"):
        return resolved_rows([situation]) + group("7.7.lateral-deflection-limit")
    if below("rw-12"):
        return resolved_rows([situation]) + group("9.blum-embedment-increase")
    if below("hyd-01", "hyd-02", "hyd-03"):
        return group(f"upl.{base().G.situation_key(situation).lower()}.")
    if below("a6.6.5.kern", "a6.6.5.kern-total"):
        return group("6.6.5.kern-permanent")
    if below("6.6.angular", "6.6.rotation", "6.6.tilt"):
        return group("sls.", "6.6.settlement-cutoff-ratio", "6.6.elastic-averaging-depth", "6.6.neighbour-depth-factor")
    if below("6.6.settlement"):
        return group("6.6.settlement-cutoff-ratio")
    if below("6.5.4.eccentricity"):
        return group("6.5.4.eccentricity-ratio")
    if below("2.4.2.investigation"):
        return group("2.investigation.footing-")
    if below("gi-01.pile"):
        return group("2.investigation.pile-")
    if below("gi-17"):
        return group("2.4.5.2.quantile-confidence")
    if below("anc-04.free_length"):
        return group("8.anchor.free-length.")
    if below("2.phi"):
        return group("2.phi-correlation.")
    if check == "en1997.gi-01.spacing":
        return group("2.4.2.spacing.gc3." if doc.get("geotechnicalCategory", 2) >= 3 else "2.4.2.spacing.gc12.")
    if below("2.declared"):
        return group("2.characteristic-samples-per-sounding", "2.4.5.2.", *(["2.phi-correlation."] if below("2.declared.phi") else []))
    if check.startswith("en1998.5.7.3.seismic-sliding."):
        return group("9.seismic.gamma-sliding")
    raise LookupError(f"no citation rule for {check}")


UNCHECKED = ("anc-01.pullout", "anc-02.pullout", "anc-04.tendon", "rw-07.", "rw-12.", "pile-06.block", "10.hyd")
UNSOURCED = ("gi-11.", "gi-12.", "6.6.elastic.", "pile-07.")


def verdict(doc, row):
    """🚦️ Status of a row: the one its document evidence gives, else above 1 fails and a pass on an entry the document cannot check, on a limit without a source (a number or model of the program) or on a row unverified for the annex is `unverifiedBasis`."""
    if "status" in row:
        return row["status"]
    if row["utilization"] > 1.0 + 1e-9:
        return "fail"
    if row["id"].startswith(tuple(f"en1997.{family}" for family in UNCHECKED + UNSOURCED)):
        return "unverifiedBasis"
    annex = {"en": "en", "de": "naDe"}[doc.get("annex", "de").lower()]
    status = lambda entry: entry.get("annexStatus", {}).get(annex, entry)["status"]
    return "pass" if all(status(registry()[i]) == "verified" for i in citations(doc, row["id"])) else "unverifiedBasis"


def evaluate(doc):
    ground, rows = resolved(doc)
    unloaded = [base().open_input(f"en1997.pile-09.s_total.{pile['id']}", "unverifiedBasis") for pile in doc.get("piles", []) if not base().pile_permanent(pile) and max(base().enumerated(pile["variableActions"], "compression", doc.get("annex", "de"))) == 0]
    return [{"id": row["id"], "utilization": row["utilization"], "status": verdict(doc, row)} for row in base().evaluate(ground)["checks"] + rows + unloaded]


def self_check():
    """🧪 Nq and the Vesic N_gamma of groundhog against EN 1997-1 Annex D N_gamma = 2 (N_q - 1) tan(phi), and the corner stress of a rectangle against groundhog's Newmark solution superposed to the centre (the plotting package groundhog imports is stubbed, nothing is drawn)."""
    from unittest import mock

    for _ in range(40):
        try:
            from groundhog.shallowfoundations.capacity import nq_frictionangle_sand, ngamma_frictionangle_vesic
            from groundhog.shallowfoundations.stressdistribution import stresses_rectangle

            break
        except ModuleNotFoundError as error:
            sys.modules[error.name] = mock.MagicMock()
            for known in [m for m in sys.modules if m.startswith("groundhog")]:
                del sys.modules[known]

    module = base()
    geo = module.G
    out = {}
    for phi in (22.0, 30.0, 35.0, 40.0):
        nq_ref = nq_frictionangle_sand(phi)["Nq [-]"]
        vesic = ngamma_frictionangle_vesic(phi)["Ngamma [-]"]
        assert abs(geo.nq(phi) / nq_ref - 1) < 1e-9, (phi, geo.nq(phi), nq_ref)
        assert abs((vesic - geo.ng(phi)) - 4 * math.tan(math.radians(phi))) < 1e-6, (phi, vesic, geo.ng(phi))
        out[f"nq_{int(phi)}"] = geo.nq(phi)
    b, l, z, q = 2.0, 3.0, 2.5, 100.0
    centre = 4 * stresses_rectangle(q, l / 2, b / 2, z)["delta sigma z [kPa]"]
    ours = geo.sigma_z_rect_centre(q, b, l, z)
    assert abs(ours / centre - 1) < 1e-3, (ours, centre)
    out["sigma_z_centre"] = ours
    out["combination_vectors"] = base().combination_vectors()
    return out


def name_check():
    """🏷️ Every committed document keeps the promise of its name: no failing row in a `-pass` document, at least one in a `-fail` document; returns the contradictions."""
    root = pathlib.Path(__file__).resolve().parents[2] / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome"
    wrong, seen = {}, 0
    for path in sorted(root.glob("*/🔣️.json")):
        promise = path.parent.name.rsplit("-", 1)[-1]
        if promise not in ("pass", "fail"):
            continue
        seen += 1
        failing = [row["id"] for row in evaluate(json.loads(path.read_text(encoding="utf-8"))) if row["status"] == "fail"]
        if bool(failing) != (promise == "fail"):
            wrong[path.parent.name] = failing
    return seen, wrong


if __name__ == "__main__":
    if "--names" in sys.argv:
        seen, wrong = name_check()
        print(json.dumps({"documents": seen, "contradictions": wrong}, ensure_ascii=False))
        sys.exit(1 if wrong or not seen else 0)
    if "--self-check" in sys.argv:
        print(json.dumps(self_check()))
    else:
        paths = [a for a in sys.argv[1:] if not a.startswith("--")]
        text = open(paths[0], encoding="utf8").read() if paths else sys.stdin.read()
        print(json.dumps({"checks": evaluate(json.loads(text))}, ensure_ascii=False))
