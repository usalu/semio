"""🚦️ Independent EN 1999 document oracle for the check-outcome case: a committed snapshot (JSON on stdin or a path) to the utilisation of every check family of the spec-trace rows A-02 to A-80 (`--json`, default: `{"checks":[{"id","utilization"[,"status"]}]}`; `--self-check`: section constants against `sectionproperties`, the Ayrton-Perry root against `scipy.optimize.brentq`, the simple-beam deflection against PyNite). It wraps the second implementation `../⚖️compliance/🐍️.py` (class, resistances 6.2, buckling 6.3, patch loading, bolts, welds, fatigue, fire, sheeting, shells, deflection) and adds what that one does not report: the HAZ extent of each weld run (A-02, `en1999.6.1.6.haz.<run>`, reach over element width, status `warning` instead of `fail` above 1) and the welded-member buckling row (A-21, `en1999.6.3.1.haz.<member>`, the worst axis of the buckling rows with the HAZ factors kappa and omega_x). A run's `hazExtent` overrides the table of 6.1.6.3 in the strips as well. Written from EN 1999-1-1, not from the Rust."""

import fnmatch
import importlib.util
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
BASE_PATH = HERE.parent / "⚖️compliance" / "🐍️.py"


def _limit_rule():
    for parent in pathlib.Path(__file__).resolve().parents:
        path = parent / "🔮️oracles" / "🏃️harness" / "📏️tolerance" / "🐍️.py"
        if path.is_file():
            spec = importlib.util.spec_from_file_location("norm_limit_rule", path)
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            return module
    raise FileNotFoundError("oracle tolerance module")


LIMIT = _limit_rule()

WEB_STIFFENER = tuple("web-stiffener." + key for key in ("strip-factor", "inertia-factor-short", "inertia-factor-long", "aspect-limit", "buckling-length-factor"))
STRENGTH = ("alloy.*",)
CLASS = (*STRENGTH, "epsilon-reference", "stress-gradient.*", "class-limit.*", "local-buckling.*")
CURVE = ("buckling-curve.*",)
REGIME = (*STRENGTH, "shell-regime.*", "shell-cx.*", "shell-alpha-x.*")
WEB_SHEAR = (*STRENGTH, "shear-buckling-k-tau", "shear-buckling.*")
TRANSVERSE = (*STRENGTH, *("transverse-load." + key for key in ("kf-base", "kf-slope", "fcr-factor", "chi-const", "m2-factor", "m2-slenderness")))
HOLE = ("hole-clearance.*",)
FASTENER = ("fastener.*", "stress-area.*")
FATIGUE = ("fatigue.*",)
BOLT_SHEAR = (*STRENGTH, *HOLE, *FASTENER, "bolt.alpha-*", "bolt.k1-*", "long-joint.*")
CITES = {
    "1-2.fire": ("gamma-m-fi", *CLASS),
    "1-2.fire.buckling": ("gamma-m-fi", *CLASS, *CURVE, "torsional-curve.*", "ltb-curve.*"),
    "1-2.fire.ltb": ("gamma-m-fi", *CLASS, "ltb-curve.*"),
    "1-3.fat": ("gamma-mf", "gamma-ff", *FATIGUE),
    "1-4": ("gamma-m1", *CLASS),
    "1-4.defl": ("deflection-ratio", *CLASS),
    "1-4.local": ("gamma-m1", *CLASS),
    "1-4.web-crippling": ("gamma-m1", *STRENGTH),
    "1-5.buckle": ("gamma-m1", *REGIME),
    "1-5.int": ("gamma-m1", *REGIME),
    "1-5.ring": ("gamma-m1", *REGIME),
    "1-5.shear": ("gamma-m1", *REGIME),
    "1-5.stiffener": ("ring-stiffener.*",),
    "6": ("gamma-m1", "gamma-m2", *STRENGTH),
    "6.2.3.n": ("gamma-m1", "gamma-m2", *CLASS, "net-section.*"),
    "6.2.5.m": ("gamma-m1", "gamma-m2", *CLASS),
    "6.2.5.mz": ("gamma-m1", "gamma-m2", *CLASS),
    "6.2.7.vt": ("gamma-m1", "gamma-m2", *WEB_SHEAR),
    "6.2.8.mv": ("gamma-m1", "gamma-m2", *CLASS, *WEB_SHEAR),
    "6.2.9.nm": ("gamma-m1", "gamma-m2", *CLASS, "net-section.*"),
    "6.3.1": ("gamma-m1", "gamma-m2", *CLASS, *CURVE),
    "6.3.1.tb": ("gamma-m1", "gamma-m2", *CLASS, *CURVE, "torsional-curve.*"),
    "6.3.2.ltb": ("gamma-m1", "gamma-m2", *CLASS, "ltb-curve.*"),
    "6.3.3.int": ("gamma-m1", "gamma-m2", *CLASS, *CURVE, "torsional-curve.*", "ltb-curve.*"),
    "6.7.4.vb": ("gamma-m1", "gamma-m2", *WEB_SHEAR),
    "6.7.5.patch": ("gamma-m1", "gamma-m2", *TRANSVERSE),
    "6.7.5.web": ("gamma-m1", *TRANSVERSE),
    "6.7.6.web-stiffness": ("gamma-m1", *WEB_STIFFENER, *STRENGTH),
    "6.7.6.web-strength": ("gamma-m1", *WEB_STIFFENER, *CURVE, *WEB_SHEAR, "epsilon-reference"),
    "7.2.defl": ("deflection-ratio", *CLASS),
    "7.2.defl-qp": ("deflection-ratio", *CLASS),
    "7.2.sls-freq": ("stress-ratio", *CLASS),
    "7.2.stress": ("stress-ratio", *CLASS),
    "8": ("gamma-m2",),
    "8.5.block": ("gamma-m1", "gamma-m2", *STRENGTH, *HOLE),
    "8.5.bolt": ("gamma-m2", *BOLT_SHEAR),
    "8.5.edge": ("table-8-2.e-min-over-d0", *HOLE),
    "8.5.emax": ("table-8-2.e-max-offset", "table-8-2.e-max-per-t"),
    "8.5.gauge": ("table-8-2.p2-over-d0", *HOLE),
    "8.5.net": ("gamma-m1", "gamma-m2", *STRENGTH, *HOLE, "net-section.*"),
    "8.5.pin.bearing": ("gamma-m1", *STRENGTH, "pin.bearing-factor"),
    "8.5.pin.bend": ("gamma-m2", "fastener.*", "pin.bending-factor", "pin.yield-ratio"),
    "8.5.pin.int": ("gamma-m2", "fastener.*", "pin.bending-factor", "pin.shear-factor", "pin.yield-ratio"),
    "8.5.pin.shear": ("gamma-m2", "fastener.*", "pin.shear-factor"),
    "8.5.pitch": ("table-8-2.p1-over-d0", *HOLE),
    "8.5.pmax": ("table-8-2.p1-max", "table-8-2.p1-max-per-t"),
    "8.5.punch": ("gamma-m2", *STRENGTH, "bolt.punching-factor", "bolt.mean-diameter-ratio"),
    "8.5.tension": ("gamma-m2", *FASTENER, "bolt.k2"),
    "8.5.vt": ("gamma-m2", *BOLT_SHEAR, "bolt.k2", "bolt.shear-tension-factor"),
    "8.6.length": ("weld.*",),
    "8.6.haz": ("gamma-m1", "gamma-m2", *STRENGTH),
    "8.6.weld": ("gamma-m1", "gamma-m2", "gamma-mw", *STRENGTH, "filler.*"),
}
UNKNOWN_ALLOY = ("en1999.3.2.alloy.", "en1999.8.6.filler.")
UNCOMBINED = {"1-2.fire", "1-2.fire.buckling", "1-2.fire.ltb", "1-3.fat", "1-4.defl", "1-4.local", "1-4.web-crippling", "6.7.5.web", "6.7.6.web-stiffness", "7.2.defl", "7.2.defl-qp", "7.2.sls-freq", "7.2.stress", "8.5.edge", "8.5.emax", "8.5.gauge", "8.5.pitch", "8.5.pmax", "8.6.length"}


def family_rows(name, registry):
    """🔖️ Registry ids of one entry of `CITES`; a pattern stands for every row of a table."""
    return sorted(fnmatch.filter(registry, "ndp.en1999." + name)) if "*" in name else ["ndp.en1999." + name]


def cites(check_id, registry):
    """🔖️ Registry ids the family of `check_id` rests on, by the longest matching key of `CITES`: the factors, ratios and constants a check always uses. Of a table it reads for one document only (class limits, curves, fillers) every row counts, which is on the safe side and exact while the rows of a table share one status (`mixed_tables`). Every family outside `UNCOMBINED` uses the effects of an ultimate limit state combination and also rests on gamma_G."""
    tail = check_id.removeprefix("en1999.")
    keys = [key for key in CITES if tail == key or tail.startswith(key + ".")]
    if not keys:
        return []
    key = max(keys, key=len)
    return [row for name in (*CITES[key], *(() if key in UNCOMBINED else ("gamma-g",))) for row in family_rows(name, registry)]


def mixed_tables(registry):
    """🔖️ The patterns of `CITES` without a row or with rows of different status, for which `cites` would no longer be exact."""
    patterns = {name for names in CITES.values() for name in names if "*" in name}
    states = {name: {json.dumps([registry[row]["status"], registry[row].get("annexStatus")]) for row in family_rows(name, registry)} for name in patterns}
    return sorted(name for name, found in states.items() if len(found) != 1)


DESCRIPTIVE = ("en1999.1-5.regime.", "en1999.6.1.4.class.", "en1999.1-4.local.", "en1999.1-2.fire.theta-cr.")
ASSUMED_LIMIT = ("en1999.7.2.", "en1999.1-4.defl.")


def verdict(check_id, utilisation, registry, annex):
    """⚖️ Status of a row: a row that only describes or classifies is `info`; a row against a limit that no clause sets is `unverifiedBasis` on both sides of it; an unknown alloy is a fail; above its limit a row is a fail; a row that does not fail is `unverifiedBasis` while a cited registry row is unverified for the annex of the document."""
    if check_id.startswith(DESCRIPTIVE):
        return "info"
    if check_id.startswith(ASSUMED_LIMIT):
        return "unverifiedBasis"
    if check_id.startswith(UNKNOWN_ALLOY) or not LIMIT.within_limit(utilisation):
        return "fail"
    return rested(utilisation, cites(check_id, registry), registry, annex)


def rested(utilisation, names, registry, annex):
    """⚖️ Status of a utilisation that rests on the registry rows `names`: `fail` above the limit, and `unverifiedBasis` instead of a pass while one of the rows is unverified for the annex."""
    status = "pass" if LIMIT.within_limit(utilisation) else "fail"
    side = {"en": "en", "de": "naDe"}[annex.lower()]
    unverified = any(registry[name].get("annexStatus", {}).get(side, registry[name])["status"] != "verified" for name in names)
    return "unverifiedBasis" if unverified and status != "fail" else status


def base():
    spec = importlib.util.spec_from_file_location("en1999_compliance", BASE_PATH)
    module = importlib.util.module_from_spec(spec)
    sys.modules["en1999_compliance"] = module
    spec.loader.exec_module(module)
    original_apply, original_width = module.apply_runs, module.haz_width_for

    def apply_runs(member, section, runs):
        m, s = original_apply(member, section, runs)
        for run in runs:
            if run.get("hazExtent", 0.0) > 0:
                for el in s.get("elements", []):
                    if el["id"] == run["elementId"]:
                        el["hazOverride"] = max(el.get("hazOverride", 0.0), run["hazExtent"])
        return m, s

    module.apply_runs = apply_runs
    module.haz_width_for = lambda el: max(el.get("hazOverride", 0.0), original_width(el))
    return module


def haz_rows(doc, module):
    """🧵 A-02: reach of the HAZ of each weld run (both sides of a longitudinal run, the full width of a transverse one) over the element width, a description that no clause limits; an entered extent counts where it is wider."""
    sections = {s["id"]: s for s in doc.get("sections", [])}
    members = {m["id"]: m for m in doc.get("members", [])}
    rows = []
    for run in doc.get("weldRuns", []):
        member = members.get(run["memberId"])
        section = sections.get(member["sectionId"]) if member else None
        element = next((e for e in section.get("elements", []) if e["id"] == run["elementId"]), None) if section else None
        if element is None or run["process"] not in ("mig", "tig"):
            continue
        b_haz = max(run["hazExtent"], module.haz_width(element["thickness"]) * (1.5 if run["process"] == "tig" else 1.0) * (1.33 if run["tJunction"] else 1.0))
        reach = element["width"] if run["direction"] == "transverse" else 2 * b_haz
        u = reach / max(element["width"], 1e-9)
        rows.append({"id": f"en1999.6.1.6.haz.{run['id']}", "utilization": u, "status": "info"})
    return rows


def edge_rows(doc, module):
    """🪝 6.7.7: a flat-bar lip d x t_s on an outstand b x t is a Winkler strut on the cantilever strip K = E t^3 / (4 (1 - nu^2) b^3) (tip stiffness 3 E I_p / b^3 of the strip per metre, I_p = t^3 / (12 (1 - nu^2))): A_s = d t_s, I_s = t_s d^3 / 12, sigma_cr,s = 2 sqrt(K E I_s) / A_s, utilisation (f_o / sigma_cr,s) / lambda_s,max^2 with the registry row for lambda_s,max; E = 70 GPa, nu = 0.3."""
    e_mod, nu = 70e9, 0.3
    limit = module.NDP["ndp.en1999.stiffener.edge-slenderness-limit"]["recommended"]
    sections = {s["id"]: s for s in doc.get("sections", [])}
    materials = {m["id"]: m for m in doc.get("materials", [])}
    rows = []
    for member in doc.get("members", []):
        section = sections.get(member["sectionId"])
        material = materials.get(member.get("materialId"))
        alloy = module.alloy_for_section(material, section) if section and material else None
        if alloy is None:
            continue
        for el in section.get("elements", []):
            if not (el.get("edgeStiffenerDepth", 0) > 0 and el.get("edgeStiffenerThickness", 0) > 0 and el.get("outstand") and el["width"] > 0 and el["thickness"] > 0):
                continue
            k = e_mod * el["thickness"] ** 3 / (4.0 * (1.0 - nu * nu) * el["width"] ** 3)
            a_s, i_s = el["edgeStiffenerDepth"] * el["edgeStiffenerThickness"], el["edgeStiffenerThickness"] * el["edgeStiffenerDepth"] ** 3 / 12.0
            sigma_cr = 2.0 * math.sqrt(k * e_mod * i_s) / a_s
            u = alloy["fo"] / sigma_cr / limit ** 2
            rows.append({"id": f"en1999.6.7.7.edge.{member['id']}.{el['id']}", "utilization": u, "status": "unverifiedBasis"})
    return rows


def crippling_resistance(t, f_o, r, s_s, phi_deg, coefficients, gamma_m1, e_mod):
    """🧱 1-4 6.1.7: R_w,Rd = alpha t^2 sqrt(f_o E) (1 - c_r sqrt(r/t)) (c_a + sqrt(c_l s_s/t)) (c_phi + (phi/90)^2) / gamma_M1 for the registry coefficients (alpha, c_r, c_a, c_l, c_phi) of a load position; the web angle phi in degrees."""
    alpha, c_r, c_a, c_l, c_phi = coefficients
    return alpha * t * t * math.sqrt(f_o * e_mod) * (1.0 - c_r * math.sqrt(r / t)) * (c_a + math.sqrt(c_l * s_s / t)) * (c_phi + (phi_deg / 90.0) ** 2) / gamma_m1


def crippling_rows(doc, module):
    """🧱 1-4 6.1.7: a patch load on a cold-formed sheet is checked against `crippling_resistance` (utilisation |F_Ed| / R_w,Rd, web angle default 90 degrees) once the five registry coefficients of its end or interior position are numbers; while any is null the row is `unverifiedBasis` without a resistance (utilisation 0), as the registry awaits the reviewer."""
    sheets = {c["id"]: c for c in doc.get("coldFormed", [])}
    materials = {m["id"]: m for m in doc.get("materials", [])}
    rows = []
    for load in doc.get("patchLoads", []):
        sheet = sheets.get(load["subjectId"])
        material = materials.get(sheet["materialId"]) if sheet else None
        alloy = module.alloy(material, sheet["thickness"]) if material else None
        if alloy is None:
            continue
        position = "end" if load["position"] == "end" else "interior"
        coefficients = [module.NDP[f"ndp.en1999.web-crippling.{position}.{key}"]["recommended"] for key in ("alpha", "c-r", "c-a", "c-l", "c-phi")]
        row = {"id": f"en1999.1-4.web-crippling.{load['id']}", "utilization": 0.0, "status": "unverifiedBasis"}
        if load["load"] != 0 and all(c is not None for c in coefficients):
            phi = math.degrees(load["webAngle"]) if load.get("webAngle", 0.0) > 0 else 90.0
            resistance = crippling_resistance(sheet["thickness"], alloy["fo"], load.get("cornerRadius", 0.0), load["bearingLength"], phi, coefficients, module.GM1, module.E)
            row["utilization"] = abs(load["load"]) / resistance
            row["status"] = verdict(row["id"], row["utilization"], module.NDP, doc["annex"])
        rows.append(row)
    return rows


EFFECTS = ("gKLine", "qKLine", "nK", "vYK", "vZK", "mYK", "mZK", "torsionK", "localLoadK")
UNREAD = {"torsionK": "torsion", "localLoadK": "local-load"}
UNREAD_BY_PIN = {"mYK": "moment-y", "mZK": "moment-z"}


def input_rows(doc):
    """🕳️ Inputs whose absence would leave a demand of zero: a part without an acting load, a fire of no duration and a fatigue detail without cycles or range fail (a fail without a calculated value reports a utilisation of 1); an entered load that no check of its owner reads is an unverified basis."""
    rows = []
    row = lambda check_id, status: rows.append({"id": check_id, "utilization": 1.0 if status == "fail" else 0.0, "status": status})
    for collection in ("members", "connections", "coldFormed", "shells"):
        for owner in doc.get(collection, []):
            acting = [a for a in owner["actions"] if a["kind"] != "fire"]
            by_member = collection == "connections" and not owner["actions"]
            if not by_member and not any(a[field] for a in acting for field in EFFECTS):
                row(f"en1999.ref.actions.{owner['id']}", "fail")
            unread = {} if collection == "members" else {**UNREAD, **(UNREAD_BY_PIN if owner.get("kind") == "pinned" else {})}
            for action in acting:
                for field, tag in unread.items():
                    if action[field]:
                        row(f"en1999.ref.unread.{tag}.{owner['id']}.{action['id']}", "unverifiedBasis")
    for fire in doc.get("fireScenarios", []):
        if not fire["durationS"] > 0:
            row(f"en1999.ref.input.duration.{fire['id']}", "fail")
    for detail in doc.get("fatigueDetails", []):
        for tag, value in (("cycles", detail["nCycles"]), ("stress-range", abs(detail["deltaSigmaEd"]))):
            if not value > 0:
                row(f"en1999.ref.input.{tag}.{detail['id']}", "fail")
    return rows


PLATES = {"extrudedI": {False, True}, "channel": {False, True}, "angle": {True}, "rhs": {False}, "box": {False}}


def missing_plates(section):
    """🧩 Whether a section lacks the internal or outstand plates that its shape has and that 6.1.4 classifies."""
    return bool(PLATES.get(section["kind"], set()) - {bool(plate["outstand"]) for plate in section["elements"]})


def bare_owners(doc):
    """🕳️ The members on a section with missing plates or on an angle and the fires of these members: the class behind their rows is open or their moments are not resolved into the inclined axes, so none of them passes."""
    bare = {section["id"] for section in doc.get("sections", []) if missing_plates(section) or section["kind"] == "angle"}
    members = {member["id"] for member in doc.get("members", []) if member["sectionId"] in bare}
    return members, {fire["id"] for fire in doc.get("fireScenarios", []) if fire["memberId"] in members}


def favourable_lengths(doc, used, geometry):
    """📏️ The rows that rest on a length nobody entered and that is or can be too short. Buckling lengths of a continuous member (0.7 L by fixed ends): flexural buckling about its axis, the welded row and buckling in fire on all three, torsional buckling on its own length if the section warps, the interaction on both axes; on a free outline, a channel or an angle torsional buckling and the interaction take all three, and an angle reads both lengths about each of its inclined axes. The lateral-torsional length (the member length between forks, load at the shear centre) of a member that is not held laterally: a free end or a transverse load at an unknown height, for the lateral-torsional row, the interaction and the fire. `used` are the utilisations by id: without compression no buckling length is used, but M_z reads that about z in the exponent of the interaction; without M_y no lateral length is used."""
    rows = set()
    sections = {section["id"]: section for section in doc.get("sections", [])}
    acts = lambda row: used.get(row, 0.0) > 0
    for member in (m for m in doc.get("members", []) if m["sectionId"] in sections):
        name, section = member["id"], sections[member["sectionId"]]
        free = section["kind"] == "free"
        shape = None if free else geometry(section)
        fires = [fire["id"] for fire in doc.get("fireScenarios", []) if fire["memberId"] == name]
        interaction = f"en1999.6.3.3.int.{name}"
        if member["support"] == "continuous":
            y, z, twist = (not member[f"bucklingLength{axis}"] > 0 for axis in "YZT")
            twist = twist and (free or shape["iw"] > 0)
            pressed = acts(f"en1999.6.3.1.fb.{name}")
            inclined, off_centre = section["kind"] == "angle", free or section["kind"] in ("angle", "channel")
            coupled = y or z or (off_centre and twist)
            by_row = {"fb": y or (inclined and z), "fb.z": z or (inclined and y), "haz": y or z, "tb": coupled if off_centre else twist}
            rows |= {f"en1999.6.3.1.{row}.{name}" for row, missing in by_row.items() if pressed and missing}
            if (pressed and coupled) or (z and acts(f"en1999.6.2.5.mz.{name}")):
                rows.add(interaction)
            if y or z or twist:
                rows |= {row for row in (f"en1999.1-2.fire.buckling.{fire}" for fire in fires) if acts(row)}
        slender = free or shape["iy"] > shape["iz"] * (1 + 1e-9)
        loose = member["support"] == "cantilever" or any(a["gKLine"] + a["qKLine"] != 0 or a["localLoadK"] != 0 for a in member["actions"])
        if not member["ltbLength"] > 0 and not member["restrainedLtb"] and slender and loose:
            lateral = f"en1999.6.3.2.ltb.{name}"
            rows |= {row for row in (lateral, *(f"en1999.1-2.fire.ltb.{fire}" for fire in fires)) if acts(row)}
            if acts(lateral):
                rows.add(interaction)
    return rows


def dimension_rows(doc):
    """📐 Geometry without which a resistance does not exist: every size of a used section, its plate elements, a sheet, a shell and a ring stiffener is above zero, otherwise the row fails (utilisation 1)."""
    needed = []
    used = {m["sectionId"] for m in doc.get("members", [])}
    for section in (s for s in doc.get("sections", []) if s["id"] in used and s["kind"] != "free"):
        size = {"height": section["height"], "width": section["width"], "flange-thickness": section["flangeThickness"], "web-thickness": section["webThickness"]}
        if section["kind"] == "chs":
            size = {"outer-diameter": max(section["outerDiameter"], section["width"]), "web-thickness": section["webThickness"]}
        elif section["kind"] == "angle":
            size = {"height": section["height"], "width": section["width"], "web-thickness": max(section["webThickness"], section["flangeThickness"])}
        needed += [(tag, section["id"], value) for tag, value in size.items()]
        if section["kind"] != "chs":
            needed += [(f"element-{field}.{plate['id']}", section["id"], plate[field]) for plate in section["elements"] for field in ("width", "thickness")]
    needed += [(field, sheet["id"], sheet[field]) for sheet in doc.get("coldFormed", []) for field in ("thickness", "width")]
    needed += [("thickness", shell["id"], shell["thickness"]) for shell in doc.get("shells", [])]
    needed += [(f"ring-{field}", ring["id"], ring[field]) for ring in doc.get("ringStiffeners", []) for field in ("depth", "thickness")]
    return [{"id": f"en1999.ref.input.{tag}.{owner}", "utilization": 1.0, "status": "fail"} for tag, owner, value in needed if not value > 0]


def zero_rows(doc):
    """❔ Zeros that favour a check and may be meant or forgotten stay open (`unverifiedBasis`, utilisation 0): an action that acts on nothing beside one that acts, a transverse weld at the member end (omega_x = 1), a fire from 0 degrees, a sharp corner under a patch load, and a shape without the internal or outstand plates that 6.1.4 classifies."""
    names = []
    for collection in ("members", "connections", "coldFormed", "shells"):
        for owner in doc.get(collection, []):
            empty = [a["id"] for a in owner["actions"] if not any(a[field] for field in EFFECTS)]
            if any(a["kind"] != "fire" and a["id"] not in empty for a in owner["actions"]):
                names += [f"ref.input.action.{owner['id']}.{action}" for action in empty]
    sections = {s["id"]: s for s in doc.get("sections", [])}
    crossing = [run for run in doc.get("weldRuns", []) if run["direction"] == "transverse"]
    for member in doc.get("members", []):
        by_run = sections.get(member["sectionId"], {}).get("kind", "free") != "free" and any(run["memberId"] == member["id"] for run in crossing)
        if member["transverseWeld"] and member["transverseWeldOffset"] == 0 and not by_run:
            names.append(f"ref.input.transverse-weld-offset.{member['id']}")
    names += [f"ref.weldrun.position.{run['id']}" for run in crossing if run["start"] == 0]
    names += [f"ref.input.theta-a.{fire['id']}" for fire in doc.get("fireScenarios", []) if fire["thetaA"] == 0]
    sheets = {sheet["id"] for sheet in doc.get("coldFormed", [])}
    names += [f"ref.input.corner-radius.{load['id']}" for load in doc.get("patchLoads", []) if load["subjectId"] in sheets and load["cornerRadius"] == 0]
    for identity in sorted({m["sectionId"] for m in doc.get("members", [])} & sections.keys()):
        if missing_plates(sections[identity]):
            names.append(f"6.1.4.unclassified.{identity}")
    return [{"id": f"en1999.{name}", "utilization": 0.0, "status": "unverifiedBasis"} for name in names]


def evaluate(doc):
    refused = dimension_rows(doc)
    if any(not row["id"].startswith("en1999.ref.input.ring-") for row in refused):
        return {"checks": refused + zero_rows(doc)}
    module = base()
    idle = {f"en1999.6.7.5.web.{load['id']}" for load in doc.get("patchLoads", []) if load["load"] == 0}
    rows = module.evaluate(doc)["checks"]
    by_id = {r["id"]: r["utilization"] for r in rows}
    sections = {s["id"]: s for s in doc.get("sections", [])}
    runs = doc.get("weldRuns", [])
    for member in doc.get("members", []):
        section = sections.get(member["sectionId"])
        if section is None or section["kind"] == "free":
            continue
        welded = any(e.get("welded") for e in section.get("elements", [])) or any(r["memberId"] == member["id"] for r in runs) or member.get("transverseWeld")
        keys = [f"en1999.6.3.1.fb.{member['id']}", f"en1999.6.3.1.fb.z.{member['id']}"]
        if welded and all(k in by_id for k in keys):
            rows.append({"id": f"en1999.6.3.1.haz.{member['id']}", "utilization": max(by_id[k] for k in keys)})
    members, fires = bare_owners(doc)
    bare = tuple(f".{member}" for member in members)
    burnt = {f"en1999.1-2.fire{kind}.{fire}" for kind in ("", ".buckling", ".ltb") for fire in fires}
    assumed = favourable_lengths(doc, by_id, module.geometry)
    pressed = {f"en1999.1-4.{row}.{sheet['id']}" for sheet in doc.get("coldFormed", []) if any(a["nK"] < 0 for a in sheet["actions"]) for row in ("axial", "nm")}
    for row in rows:
        if row["id"] in assumed or row["id"] in pressed or (bare and row["id"].startswith("en1999.6.") and row["id"].endswith(bare)) or row["id"] in burnt:
            row["partlyCovered"] = True
        if "status" not in row:
            row["status"] = verdict(row["id"], row["utilization"], module.NDP, doc["annex"])
        if (row.pop("partlyCovered", False) or row["id"] in idle) and row["status"] == "pass":
            row["status"] = "unverifiedBasis"
    return {"checks": rows + input_rows(doc) + refused + zero_rows(doc) + haz_rows(doc, module) + edge_rows(doc, module) + crippling_rows(doc, module)}


def broken_promises():
    """🏷️ The name rule of the committed outcome documents: `-pass` has no failing row, `-fail` has at least one; the names that break it with their failing rows."""
    folder = pathlib.Path(__file__).resolve().parents[2] / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome"
    fails = {path.parent.name: [row["id"] for row in evaluate(json.loads(path.read_text(encoding="utf8")))["checks"] if row["status"] == "fail"] for path in sorted(folder.glob("*/🔣️.json"))}
    return {name: rows for name, rows in fails.items() if (name.endswith("-pass") and rows) or (name.endswith("-fail") and not rows)}


def uncited():
    """🔒️ The closing law on the oracle side: the rows of the outcome documents that compare a value with a limit and whose family in `CITES` names no registry row besides partial and combination factors, without the rows on entered values and required inputs."""
    folder = pathlib.Path(__file__).resolve().parents[2] / "🧪️tests" / "🧫️fixtures" / "🚦️check-outcome"
    registry = base().NDP
    inputs = ("en1999.ref.", "en1999.3.2.alloy.", "en1999.1-2.insulation", "en1999.1-3.fat.site-location.", "en1999.1-4.profile", "en1999.1-5.stiffener-position.", "en1999.6.7.6.web-position.")
    rows = {row["id"] for path in sorted(folder.glob("*/🔣️.json")) for row in evaluate(json.loads(path.read_text(encoding="utf8")))["checks"] if row["status"] not in ("info", "notApplicable") and row["utilization"] > 0 and not row["id"].startswith(inputs)}
    return sorted(row for row in rows if all(name.startswith("ndp.en1999.gamma-") for name in cites(row, registry)))


def self_check():
    """📐 Section constants, the buckling root and the beam deflection against the libraries."""
    from sectionproperties.analysis import Section
    from sectionproperties.pre.library import i_section
    import numpy as np
    from scipy.optimize import brentq

    broken = broken_promises()
    assert not broken, broken
    assert not uncited(), uncited()
    module = base()
    assert not mixed_tables(module.NDP), mixed_tables(module.NDP)
    s = dict(kind="extrudedI", height=0.14, width=0.07, flangeThickness=0.01, webThickness=0.008, outerDiameter=0.0, elements=[])
    geo = module.geometry(s)
    section = Section(i_section(d=0.14, b=0.07, t_f=0.01, t_w=0.008, r=0.0, n_r=1).create_mesh(mesh_sizes=[1e-5]))
    section.calculate_geometric_properties()
    section.calculate_warping_properties()
    area, (ixx, iyy, _) = section.get_area(), section.get_ic()
    j, gamma = section.get_j(), section.get_gamma()
    result = {"area": abs(geo["a"] / area - 1), "iy": abs(geo["iy"] / ixx - 1), "iz": abs(geo["iz"] / iyy - 1), "it": abs(geo["it"] / j - 1), "iw": abs(geo["iw"] / gamma - 1)}
    assert max(result["area"], result["iy"], result["iz"]) < 1e-9 and result["it"] < 0.06 and result["iw"] < 0.02, result
    for lam, alpha, lam0 in [(0.5, 0.2, 0.1), (1.2, 0.2, 0.1), (2.0, 0.32, 0.0), (0.15, 0.2, 0.1)]:
        k = alpha * (lam - lam0)
        root = brentq(lambda x: (1 - x) * (1 - x * lam * lam) - k * x, 1e-9, 1.0) if lam > lam0 else 1.0
        got = module.chi_ap(lam, alpha, lam0)
        result[f"chi_{lam}"] = abs(got - root)
        assert abs(got - root) < 1e-9 or root == 1.0 and got == 1.0, (lam, got, root)
    from sectionproperties.pre.library import angle_section, channel_section

    corner = dict(kind="angle", height=0.1, width=0.05, flangeThickness=0.008, webThickness=0.008)
    trough = dict(kind="channel", height=0.14, width=0.06, flangeThickness=0.008, webThickness=0.006)
    for shape, outline in ((corner, angle_section(d=0.1, b=0.05, t=0.008, r_r=0.0, r_t=0.0, n_r=1)), (trough, channel_section(d=0.14, b=0.06, t_f=0.008, t_w=0.006, r=0.0, n_r=1))):
        solved = Section(outline.create_mesh(mesh_sizes=[5e-6]))
        solved.calculate_geometric_properties()
        solved.calculate_warping_properties()
        major, minor, y0, z0 = module.buckling_shape(shape)
        moments, centre = solved.get_ip(), solved.get_sc_p()
        result[shape["kind"]] = max(abs(major / moments[0] - 1), abs(minor / moments[1] - 1))
        result[f"{shape['kind']}_centre"] = abs(math.hypot(y0, z0) / math.hypot(*centre) - 1)
        assert result[shape["kind"]] < 1e-6 and result[f"{shape['kind']}_centre"] < 0.08, result
    from sectionproperties.pre import Geometry
    from shapely.geometry import box

    r, t, depth, bar_t = 0.5, 0.01, 0.06, 0.01
    b_e = module.ndp("ring-stiffener.effective-width-factor") * math.sqrt(r * t)
    ring = Section(Geometry(box(-b_e / 2, -t / 2, b_e / 2, t / 2).union(box(-bar_t / 2, t / 2, bar_t / 2, t / 2 + depth))).create_mesh(mesh_sizes=[2e-6]))
    ring.calculate_geometric_properties()
    a_s, a_b = b_e * t, depth * bar_t
    z_b = 0.5 * t + 0.5 * depth
    z_c = a_b * z_b / (a_s + a_b)
    i_ring = b_e * t ** 3 / 12 + a_s * z_c ** 2 + bar_t * depth ** 3 / 12 + a_b * (z_b - z_c) ** 2
    w_cr = min((n * n - 1) * module.E * ring.get_ic()[0] / r ** 3 for n in range(2, 12))
    result["ring_inertia"] = abs(i_ring / ring.get_ic()[0] - 1)
    result["ring_w_cr"] = abs(3 * module.E * i_ring / r ** 3 / w_cr - 1)
    assert result["ring_inertia"] < 1e-3 and result["ring_w_cr"] < 1e-3, result
    from shapely.geometry import LineString
    from scipy.integrate import solve_ivp

    p_, top, bot, h_, t_ = 0.2, 0.06, 0.06, 0.04, 0.001
    proj = (p_ - top - bot) / 2
    outline = LineString([(0.0, 0.0), (bot, 0.0), (bot + proj, h_), (bot + proj + top, h_), (bot + 2 * proj + top, 0.0)]).buffer(t_ / 2, cap_style=2, join_style=2)
    rib_section = Section(Geometry(outline).create_mesh(mesh_sizes=[(t_ / 3) ** 2]))
    rib_section.calculate_geometric_properties()
    area_r, zc_r, i_r, _, _ = module.rib_sections((p_, top, bot, h_), t_, [1.0, 1.0, 1.0], 1500)
    result["rib_area"], result["rib_zc"], result["rib_inertia"] = abs(area_r / rib_section.get_area() - 1), abs(zc_r / rib_section.get_c()[1] - 1), abs(i_r / rib_section.get_ic()[0] - 1)
    assert result["rib_area"] < 1e-6 and result["rib_zc"] < 1e-3 and result["rib_inertia"] < 1e-3, result
    ins = dict(thickness=0.02, conductivity=0.2, specificHeat=1200.0, density=800.0)
    k1, k2 = module.ndp("fire-protected-denominator"), module.ndp("fire-protected-exponent")

    def rate(t, y):
        ca = 0.41 * y[0] + 903
        phi = ins["specificHeat"] * ins["density"] / (ca * 2700) * ins["thickness"] * 200.0
        g_dot = 345 * 8 / 60 / ((8 * t / 60 + 1) * math.log(10))
        return [max(ins["conductivity"] / ins["thickness"] * 200.0 / (ca * 2700) * (module.gas(t) - y[0]) / (1 + phi / k1) - (math.exp(phi / k2) - 1) * g_dot, 0.0)]

    ode = solve_ivp(rate, (0, 900), [20.0], t_eval=[900], max_step=1.0, rtol=1e-8).y[0][0]
    result["protected_fire"] = abs((module.protected_temperature(200.0, 900.0, 20.0, ins) - 20.0) / (ode - 20.0) - 1)
    assert result["protected_fire"] < 0.02, result
    t_c, f_c, r_c, s_c, phi_c, k_c, g_c = 0.001, 200e6, 0.003, 0.05, 60.0, (0.9, 0.12, 0.6, 1.7, 0.3), 1.1
    hand = k_c[0] * t_c ** 2 * (f_c * 70e9) ** 0.5 * (1 - k_c[1] * (r_c / t_c) ** 0.5) * (k_c[2] + (k_c[3] * s_c / t_c) ** 0.5) * (k_c[4] + (phi_c / 90) ** 2) / g_c
    result["crippling"] = abs(crippling_resistance(t_c, f_c, r_c, s_c, phi_c, k_c, g_c, 70e9) / hand - 1)
    assert result["crippling"] < 1e-12 and abs(hand - 17727.4816) < 1e-3, (result, hand)
    from Pynite import FEModel3D

    length, e, m_ed = 6.0, 70e9, 40e3
    model = FEModel3D()
    model.add_material("Al", e, 27e9, 0.3, 2700)
    for name, x in (("A", 0.0), ("B", length)):
        model.add_node(name, x, 0, 0)
    model.add_section("Sec", geo["a"], geo["iy"], geo["iy"], geo["it"])
    model.add_member("M", "A", "B", "Al", "Sec")
    model.def_support("A", True, True, True, True, False, False)
    model.def_support("B", False, True, True, False, False, False)
    model.add_member_dist_load("M", "Fy", -8 * m_ed / length ** 2, -8 * m_ed / length ** 2)
    model.analyze()
    theirs = abs(model.members["M"].deflection("dy", 0.5 * length))
    ours = 5 / 48 * m_ed * length ** 2 / (e * geo["iy"])
    result["deflection"] = abs(ours / theirs - 1)
    assert result["deflection"] < 1e-3, result
    return result


if __name__ == "__main__":
    if "--self-check" in sys.argv:
        print(json.dumps(self_check()))
        sys.exit(0)
    paths = [a for a in sys.argv[1:] if not a.startswith("--")]
    document = json.load(open(paths[0], encoding="utf8")) if paths else json.load(sys.stdin)
    print(json.dumps(evaluate(document)))
