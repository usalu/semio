"""🕳️ Independent rule of the missing inputs of EN 1998, read from the document alone (never from the Rust): a check whose needed input is zero although its subject is described fails at a utilisation of 1, one whose zero may be meant has an unverified basis, and a subject that is not described at all is not applicable.
"""
import json
import pathlib

SCHEMA = pathlib.Path(__file__).resolve().parents[2] / "🧬️schema" / "📸️snapshot" / "🔣️.json"
FAIL, OPEN, NONE = ("fail", 1.0), ("unverifiedBasis", 0.0), ("notApplicable", 0.0)


def covered(ratio):
    """🌀 The accidental eccentricity as entered up to the 0.05 L that the 0.6 of EN 1998-1 4.3.3.2.4(1) contains; a larger one counts as missing."""
    return ratio if ratio <= 0.05 + 1e-9 else 0.0


def described(needs, others=()):
    """🕳️ `None` when every need is entered, `FAIL` when only a part of the subject is, `NONE` when nothing is."""
    if all(v > 0 for v in needs):
        return None
    return FAIL if any(v != 0 for v in [*needs, *others]) else NONE


def foundation(doc, f, out):
    key = f"en1998.5.{f['id']}"
    needs = [f["liqN160"], f["liqDepthM"]]
    state = described(needs + [f["liqUnitWeightNM3"], f["liqMagnitude"]])
    if state and not any(needs + [f["liqLayerThicknessM"], f["liqFinesPercent"]]):
        state = NONE
    out(f"{key}.liquefaction", state)
    state = described([f["footingWidthM"], f["bearingNMaxN"], f["bearingAxialN"]], [f["bearingShearN"], f["bearingMomentNm"]])
    out(f"{key}.annexF", state or (None if f["soilFrictionAngleDeg"] > 0 else OPEN))
    state = described([f["pileDiameterM"], f["pileLengthM"], f["pileModulusPa"], f["pileSubgradeModulusNM3"]], [f["pileAxialLoadN"], f["pileHeadShearN"], f["pileMomentRdNm"], f["pileInterfaceDepthM"]])
    out(f"{key}.pile.moment", state)
    if state is None:
        out(f"{key}.pile.kinematic", described([f["pileInterfaceDepthM"], f["pileUpperVsMS"], f["pileLowerVsMS"]]))
    layers = [l for l in doc.get("soilLayers", []) if l["foundationId"] == f["id"]]
    if layers:
        top, wet = 0.0, {}
        for l in layers:
            top += max(l["thicknessM"], 0.0)
            wet[l["id"]] = top > f["liqWaterDepthM"]
        if not any(l["n160"] > 0 for l in layers):
            out(f"{key}.profile.liquefaction", NONE if not any(wet.values()) else FAIL if doc["site"]["liquefiableLayer"] else OPEN)
        elif f["liqMagnitude"] <= 0 or any(min(l["unitWeightNM3"], l["thicknessM"]) <= 0 for l in layers):
            out(f"{key}.profile.liquefaction", FAIL)
        else:
            for l in layers:
                if l["n160"] <= 0:
                    out(f"{key}.layer.{l['id']}.liquefaction", OPEN if wet[l["id"]] else NONE)
        speeds = [l["shearWaveVelocityMS"] for l in layers]
        if not any(speeds):
            out(f"{key}.profile.siteResponse", NONE)


def modal_gap(b, s=None):
    """🎼️ Whether a declared modal analysis lacks the mass or the stiffness of a storey in the direction of the system, of any direction without one."""
    axes = "XY" if s is None else s["direction"].upper()
    return b.get("analysisMethod", "derived") == "mrs" and any((st["permanentGkN"] <= 0 and not st.get("variables")) or any(st[f"stiffness{axis}"] <= 0 for axis in axes) for st in b["storeys"])


def building(doc, b, following, out):
    key, storeys = f"en1998.1.{b['id']}", b["storeys"]
    if following and b["jointGapM"] <= 0:
        out(f"{key}.joint.gap", OPEN)
    if b["nonstructuralWeightN"] <= 0:
        out(f"{key}.nonstructural.force", FAIL if max(b["nonstructuralHeightM"], b["nonstructuralPeriodS"], b["nonstructuralResistanceN"]) > 0 else NONE)
    if b["beamMomentSumNm"] <= 0 and any(s["systemType"].lower() in ("frame", "dual") and s["ductilityClass"].lower() != "dcl" for s in b["systems"]):
        rows = any(j["buildingId"] == b["id"] for j in doc.get("joints", []))
        out(f"{key}.capacityDesign.nodes", NONE if len(storeys) < 2 or rows else OPEN)
    if any(s["systemType"].lower() in ("frame", "dual") and s["ductilityClass"].lower() != "dcl" for s in b["systems"]):
        for j in doc.get("joints", []):
            exempt = len(storeys) > 1 and j["storeyId"] == storeys[-1]["id"]
            if j["buildingId"] == b["id"] and not exempt and j["beamMomentRdNm"] <= 0:
                out(f"{key}.capacityDesign.joint.{j['id']}", OPEN)
    for s in b["systems"]:
        if modal_gap(b, s):
            for tail in ["modalMass", "baseShear", "overturning", *(f"{row}.{st['id']}" for row in ("storeyForces", "pdelta") for st in storeys)]:
                out(f"{key}.{s['id']}.{tail}", OPEN)
    first = [next((s for s in b["systems"] if s["direction"].lower() == d), None) for d in "xy"]
    if all(first) and any(modal_gap(b, s) for s in first):
        for s in first:
            out(f"{key}.{s['id']}.componentCombination", OPEN)
    for s in b["systems"]:
        if b["t1Method"] == "ct" and b["ct"] <= 0:
            out(f"{key}.t1Given", FAIL)
        if not storeys or any(min(st["permanentGkN"], st["heightM"]) <= 0 for st in storeys) or (b["t1Method"] == "ct" and b["ct"] <= 0):
            out(f"{key}.{s['id']}.baseShear", FAIL)
        for st in storeys:
            if st["driftYM" if s["direction"].lower() == "y" else "driftXM"] == 0:
                out(f"{key}.{s['id']}.drift.{st['id']}", FAIL)
                out(f"{key}.{s['id']}.pdelta.{st['id']}", FAIL)


def bounds(schema, rule, node, path, out):
    """📏️ Walks the document along its schema and fails every number outside the bounds the schema declares; rows are addressed by their id."""
    rule = schema["$defs"][rule["$ref"].rsplit("/", 1)[1]] if "$ref" in rule else rule
    if isinstance(node, dict):
        for key, value in node.items():
            bounds(schema, rule.get("properties", {}).get(key, {}), value, f"{path}.{key}".lstrip("."), out)
    elif isinstance(node, list):
        for value in node:
            if isinstance(value, dict) and "id" in value:
                bounds(schema, rule.get("items", {}), value, f"{path}[id={value['id']}]", out)
    elif rule.get("type") == "number":
        if node < rule.get("minimum", node) or node > rule.get("maximum", node) or node <= rule.get("exclusiveMinimum", node - 1) or node >= rule.get("exclusiveMaximum", node + 1):
            out(f"en1998.integrity.bound.{path}", FAIL)


def open_unless_failed(doc):
    """🕳️ The ids of the checks that stay open for a missing input unless the entered values already prove a failure."""
    found = set()

    def out(key, *values):
        if any(v <= 0 for v in values):
            found.add(key)

    resistance = {b["id"]: b["vRdN"] for b in doc.get("bridges", [])}
    for s in doc.get("isolationSystems", []):
        if s["bridgeId"] in resistance:
            out(f"en1998.2.isolation.{s['id']}.shear", resistance[s["bridgeId"]])
    buildings = doc.get("buildings", [])
    for index, b in enumerate(buildings):
        key, plan = f"en1998.1.{b['id']}", (b["planWidthM"], b["planLengthM"])
        ductile = [s["ductilityClass"].lower() for s in b["systems"] if s["ductilityClass"].lower() != "dcl"]
        out(f"{key}.plan.slenderness", *plan)
        if b["planRegular"]:
            out(f"{key}.regularity.derived", *plan)
        if index + 1 < len(buildings):
            out(f"{key}.joint.gap", *(abs(st[f"drift{axis}M"]) for x in (b, buildings[index + 1]) for st in x["storeys"] for axis in "XY"))
        if b["nonstructuralWeightN"] > 0:
            out(f"{key}.nonstructural.force", b["nonstructuralHeightM"], b["nonstructuralPeriodS"])
        for s in b["systems"]:
            for st in b["storeys"]:
                out(f"{key}.{s['id']}.drift.{st['id']}", b["nu"])
                out(f"{key}.{s['id']}.storeyForces.{st['id']}", covered(b["accidentalEccentricityRatio"]), abs(st["driftYM" if s["direction"].lower() == "y" else "driftXM"]))
        roles = {m["id"]: m["role"].lower() for m in b["members"]}
        for r in doc.get("criticalRegions", []):
            if r["buildingId"] == b["id"] and roles.get(r["memberId"]) == "column" and ductile:
                out(f"{key}.region.{r['id']}.length", r["clearLengthM"])
                if "dch" in ductile:
                    out(f"{key}.region.{r['id']}.hoopDiameter", r["longitudinalBarMaxDiameterM"])
    for p in doc.get("piers", []):
        out(f"en1998.2.{p['bridgeId']}.pier.{p['id']}.shear", p["momentRdNm"])
    for s in doc.get("silos", []):
        out(f"en1998.4.{s['id']}.wall", s["fillingRatio"], s["heightM"], s["radiusM"])
        out(f"en1998.4.{s['id']}.anchor", s["fillingRatio"])
    for t in doc.get("tanks", []):
        out(f"en1998.4.{t['id']}.shear", t["fillingRatio"])
    for w in doc.get("retainingWalls", []):
        out(f"en1998.5.{w['id']}.thrust", w["heightM"], w["phiDeg"], w["soilGamma"])
    for b in doc.get("bridges", []):
        out(f"en1998.2.{b['id']}.periodRatio", b["periodRatio"])
    for f in doc.get("foundations", []):
        out(f"en1998.5.{f['id']}.radiationDamping", f["kFoundation"], f["kSoil"])
        if min(f["footingWidthM"], f["bearingNMaxN"], f["bearingAxialN"], f["soilFrictionAngleDeg"]) > 0:
            out(f"en1998.5.{f['id']}.annexF", abs(f["bearingShearN"]), abs(f["bearingMomentNm"]))
    for t in doc.get("tieBeams", []):
        out(f"en1998.5.{t['id']}.displacement", abs(t["relativeDisplacement"]))
    return found


def rows(doc):
    """🕳️ The rows that replace the numeric verdicts of the document, by check id."""
    found = {}

    def out(key, state):
        if state:
            found[key] = {"id": key, "utilization": state[1], "status": state[0]}

    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    bounds(schema, schema, doc, "", out)
    buildings = doc.get("buildings", [])
    loads = {b["id"]: sum(st["permanentGkN"] for st in b["storeys"]) for b in buildings}
    for index, b in enumerate(buildings):
        building(doc, b, index + 1 < len(buildings), out)
    gaps = {b["id"]: any(modal_gap(b, s) for s in b["systems"] or [None]) for b in buildings}
    for table, part, checks in (("foundations", 5, ("bearing", "sliding")), ("assessments", 3, ("capacity",))):
        for row in doc.get(table, []):
            if gaps.get(row["supportedBuildingId"] or next(iter(gaps), "")):
                for check in checks:
                    out(f"en1998.{part}.{row['id']}.{check}", OPEN)
    for f in doc.get("foundations", []):
        foundation(doc, f, out)
        if loads.get(f["supportedBuildingId"] or next(iter(loads), ""), 0) <= 0:
            for check in ("bearing", "sliding"):
                out(f"en1998.5.{f['id']}.{check}", FAIL)
    supported = {p["bridgeId"] for table in ("piers", "bearings") for p in doc.get(table, [])}
    for b in doc.get("bridges", []):
        if b["id"] not in supported:
            out(f"en1998.2.{b['id']}.pier.shear", described([b["pierHeightM"], b["pierMomentRdNm"]], [b["pierShearRdN"]]))
        if b["permanentGkN"] <= 0 or (b["id"] not in supported and b["fundamentalPeriodS"] <= 0):
            out(f"en1998.2.{b['id']}.totalShear", FAIL)
    for a in doc.get("assessments", []):
        section = [a[k] for k in ("sectionDepthM", "sectionWidthM", "effectiveDepthM", "shearSpanM", "tensionSteelAreaM2", "steelYieldMpa", "concreteStrengthMpa")]
        capacities = [a[k] for k in ("chordRotationYieldRad", "chordRotationUltimateRad", "retrofitChordRotationYieldRad", "retrofitChordRotationUltimateRad")]
        if a["chordRotationDemandRad"] == 0:
            out(f"en1998.3.{a['id']}.chordRotation", OPEN if max(section[:5]) > 0 or max(capacities) > 0 else NONE)
        if a["shearForceDemandN"] == 0:
            out(f"en1998.3.{a['id']}.cyclicShear", OPEN if a["sectionDepthM"] > 0 else NONE)
        elif min(section) <= 0 or a["effectiveDepthM"] >= a["sectionDepthM"]:
            out(f"en1998.3.{a['id']}.cyclicShear", FAIL)
        if loads.get(a["supportedBuildingId"] or next(iter(loads), ""), 0) <= 0:
            out(f"en1998.3.{a['id']}.capacity", FAIL)
    for s in doc.get("silos", []):
        if s["permanentGkN"] <= 0 or (s["fillingRatio"] > 0 and s["contentQkN"] <= 0):
            out(f"en1998.4.{s['id']}.wall", FAIL)
            out(f"en1998.4.{s['id']}.anchor", FAIL)
    for t in doc.get("tanks", []):
        if min(t["permanentGkN"], t["heightM"], t["radiusM"]) <= 0 or (t["fillingRatio"] > 0 and t["contentQkN"] <= 0):
            out(f"en1998.4.{t['id']}.shear", FAIL)
        if t["fillingRatio"] <= 0 or min(t["contentQkN"], t["heightM"], t["radiusM"]) <= 0:
            for name in ("pressure", "slosh"):
                out(f"en1998.4.{t['id']}.{name}", OPEN if t["fillingRatio"] <= 0 else FAIL)
    for t in doc.get("towers", []):
        if min(t["permanentGkN"], t["heightM"]) <= 0:
            out(f"en1998.6.{t['id']}.overturning", FAIL)
    layers = {l["id"]: l for l in doc.get("soilLayers", [])}
    for s in doc.get("slopes", []):
        layer = layers.get(s["governingLayerId"])
        if layer and (min(s["height"], s["angle"], layer["unitWeightNM3"]) <= 0 or max(s["cohesion"], s["frictionAngle"]) <= 0):
            out(f"en1998.5.{s['id']}.slope", OPEN)
    for w in doc.get("retainingWalls", []):
        if min(w["heightM"], w["phiDeg"], w["soilGamma"]) <= 0 and w["waterHeightM"] <= 0:
            out(f"en1998.5.{w['id']}.thrust", OPEN)
    return list(found.values())
