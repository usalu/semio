"""🧩️ Stand-ins of an EN 1993 document: fields that are zero or empty although the clause needs them, so a check computes with another value. A favourable one keeps the check open, a cautious one is only named. Each entry follows from the clause it cites, independently of the Rust table."""

BOLT_CLASSES = {"4.6", "4.8", "5.6", "5.8", "6.8", "8.8", "10.9"}
BOLT_SIZES = {12, 14, 16, 18, 20, 22, 24, 27, 30, 33, 36}
WELD_GRADES = ("S235", "S275", "S355", "S420", "S460")
STAINLESS = {"1.4301", "1.4401", "1.4404", "1.4571", "1.4462", "1.4003"}


def standard_size(diameter):
    """🔩 Whether a bolt diameter in metres has a tabulated stress area."""
    return round(diameter * 1e3, 6) in BOLT_SIZES


def rows(doc):
    """📋 `(check id, field path, favourable)` of every stand-in a check of the document rests on."""
    out = []

    def add(collection, row, field, checks, favourable=True):
        out.extend((f"en1993.{check}", f"{collection}[id={row['id']}].{field}", favourable) for check in checks)

    members, materials, joints = ({r["id"]: r for r in doc[k]} for k in ("members", "materials", "joints"))
    fatigue_and_fire(doc, members, materials, add)
    for j in doc["joints"]:
        joint(doc, j, add)
    connections(doc, joints, add)
    thin_walled(doc, add)
    structures(doc, add)
    lengths(doc, members, add)
    frame(doc, out)
    return out


def fatigue_and_fire(doc, members, materials, add):
    """⏳ EN 1993-1-9 6.3 and 7.2.2 (concentration and size effect), 6.1 (stress at the detail), EN 1993-1-2 4.2 and EN 1993-1-4 5."""
    details = {d["id"]: d for d in doc["fatigueDetails"]}
    for s in doc["fatigueStresses"]:
        check = [f"1-9.5.range.{s['id']}"]
        for field in ("thickness", "concentration"):
            if s[field] <= 0:
                add("fatigueStresses", s, field, check)
        member = details.get(s["detailId"], {}).get("memberId")
        acting = [a["action"] for a in doc["memberActions"] if a["memberId"] == member and a["loadCaseId"] in (s["maxCaseId"], s["minCaseId"])]
        for field, other, moment in (("fibreY", "fibreZ", "mz"), ("fibreZ", "fibreY", "my")):
            if s[field] == 0 and s[other] != 0 and any(a[moment] != 0 for a in acting):
                add("fatigueStresses", s, field, check)
    for f in doc["fireExposures"]:
        if members.get(f["memberId"], {}).get("materialId") not in materials:
            add("fireExposures", f, "memberId", [f"1-2.prot.{f['id']}", f"1-2.theta.{f['id']}"])
        steel = materials.get(members.get(f["memberId"], {}).get("materialId"), {})
        if steel.get("kind") == "Stainless":
            add("materials", steel, "kind", [f"1-2.{c}.{f['id']}" for c in ("prot", "theta", "nfi", "4.2.3.ltb", "4.2.3.int")])
    for m in doc["members"]:
        steel = materials.get(m["materialId"], {})
        if steel.get("kind") == "Stainless" and m["stainlessForming"] == "Unset":
            add("members", m, "stainlessForming", [f"1-4.ss.{m['id']}"])
        if steel.get("kind") == "Stainless" and steel["rambergOsgoodN"] <= 0 and steel["grade"] not in STAINLESS:
            add("materials", steel, "rambergOsgoodN", [f"1-4.5.5.{m['id']}"], False)


def joint(doc, j, add):
    """🔩 EN 1993-1-8 Table 3.1 (bolt class), 3.9 (slip), 3.10.2 and 4.10 (yield strengths), Table 4.1 (weld), 6.2.6.2 (web stress), 6.2.7.2 (bolt rows) and 6.2.8 (column base)."""
    k = j["id"]
    explicit = [r for r in doc["jointRows"] if r["jointId"] == k and r["bolts"] > 0 and r["lever"] > 0]
    if j["boltClass"] not in BOLT_CLASSES:
        bolted = [f"1-8.{c}.{k}" for c in ("3.6.shear", "3.6.bearing", "3.6.tension", "3.6.interaction", "3.9.slip", "6.2.base")]
        add("joints", j, "boltClass", bolted + ([f"1-8.{c}.{k}" for c in ("6.3.mj", "5.2.sj", "6.2.comp")] if j["kind"] == "EndPlate" and not explicit else []))
    if j["boltDiameter"] > 0 and not standard_size(j["boltDiameter"]):
        add("joints", j, "boltDiameter", [f"1-8.{c}.{k}" for c in ("3.6.shear", "3.6.tension", "3.6.interaction", "3.9.slip")])
    for field in ("frictionMu", "slipFactorKs", "frictionSurfaces"):
        if j[field] <= 0:
            add("joints", j, field, [f"1-8.3.9.slip.{k}"], False)
    if j["category"] == "B":
        add("joints", j, "category", [f"1-8.3.9.slip.{k}"], False)
    if j["plateFy"] <= 0:
        add("joints", j, "plateFy", [f"1-8.3.10.block.{k}", f"1-8.4.11.beff.{k}"])
    if j["columnFy"] <= 0:
        add("joints", j, "columnFy", [f"1-8.4.11.beff.{k}"])
    if not j["weldGrade"].startswith(WELD_GRADES):
        add("joints", j, "weldGrade", [f"1-8.4.5.simplified.{k}", f"1-8.4.5.directional.{k}"], False)
    if j["kind"] == "EndPlate":
        for r in explicit:
            if r["boltClass"] not in BOLT_CLASSES:
                add("jointRows", r, "boltClass", [f"1-8.6.3.mj.{k}", f"1-8.5.2.sj.{k}", f"1-8.6.2.comp.{k}", f"1-8.6.2.row.{r['id']}"])
            if r["rowType"] == "Inner":
                add("jointRows", r, "rowType", [f"1-8.6.3.mj.{k}", f"1-8.5.2.sj.{k}", f"1-8.6.2.comp.{k}", f"1-8.6.2.row.{r['id']}"])
            if r["rowType"] == "Inner" and r["groupWithPrevious"] == 0:
                add("jointRows", r, "groupWithPrevious", [f"1-8.6.3.mj.{k}"])
        if not explicit and j["boltRows"] > 2:
            add("joints", j, "boltRows", [f"1-8.6.3.mj.{k}"])
        if j["columnWebStress"] == 0:
            add("joints", j, "columnWebStress", [f"1-8.6.3.mj.{k}", f"1-8.6.2.comp.{k}"])
    if j["baseMoment"] != 0 and j["baseNormalForce"] == 0:
        add("joints", j, "baseNormalForce", [f"1-8.6.2.base.{k}"] + [f"1-8.6.2.mjrd.{b['id']}" for b in doc["foundationBlocks"] if b["jointId"] == k])


def connections(doc, joints, add):
    """🧩 EN 1993-1-8 3.12 and 3.13 (group and pin), 4.5.3, 6.2.6.12, 7.4 and EN 1993-1-3 8.3."""
    for p in doc["jointPlates"]:
        k = p["id"]
        if p["boltClass"] not in BOLT_CLASSES:
            add("jointPlates", p, "boltClass", [f"1-8.3.6.plate.{k}", f"1-8.3.12.ic.{k}"])
        if p["boltDiameter"] > 0 and not standard_size(p["boltDiameter"]):
            add("jointPlates", p, "boltDiameter", [f"1-8.3.6.plate.{k}", f"1-8.3.12.ic.{k}"])
        if p["role"] != "flangeCover" and p["eccentricity"] == 0:
            add("jointPlates", p, "eccentricity", [f"1-8.{c}.{k}" for c in ("3.6.plate", "3.12.ic", "3.10.plateblock", "4.5.plateweld")])
    for b in doc["foundationBlocks"]:
        if b["anchorClass"] not in BOLT_CLASSES:
            add("foundationBlocks", b, "anchorClass", [f"1-8.6.2.{c}.{b['id']}" for c in ("anchort", "anchorv", "tbend", "mjrd")])
    for g in doc["weldGroups"]:
        if g["eccentricity"] == 0:
            add("weldGroups", g, "eccentricity", [f"1-8.4.5.group.{g['id']}"])
    for j in doc["hollowJoints"]:
        if j["chordStress"] == 0:
            add("hollowJoints", j, "chordStress", [f"1-8.7.4.gap.{j['id']}"])
    for f in doc["fastenedJoints"]:
        if f["shearResistance"] <= 0:
            add("fastenedJoints", f, "shearResistance", [f"1-3.8.3.shear.{f['id']}", f"1-3.8.3.interaction.{f['id']}"])
    for c in doc["tensionComponents"]:
        if c["pinGap"] == 0:
            add("tensionComponents", c, "pinGap", [f"1-8.3.13.pin.{c['id']}"])
        for field in ("cableHorizontalForce", "cableStress"):
            if c[field] <= 0:
                add("tensionComponents", c, field, [f"1-11.6.2.cable.{c['id']}"], False)


def thin_walled(doc, add):
    """🛢 EN 1993-1-6 8.5.2 and Annex D, EN 1993-4-1 5.3, EN 1993-1-5 10 and EN 1993-1-3 3.2.2 and 5."""
    for s in doc["siloShells"]:
        axial, hoop = [f"4-1.5.2.nx.{s['id']}"], [f"1-6.D.ext.{s['id']}"]
        if s["fabricationClass"] == "Unset":
            add("siloShells", s, "fabricationClass", axial)
        else:
            for field in ("length", "boundaryFactorAxial"):
                if s[field] <= 0:
                    add("siloShells", s, field, axial)
        if s["boundaryFactorHoop"] <= 0:
            add("siloShells", s, "boundaryFactorHoop", hoop)
        if s["ringSpacing"] <= 0:
            add("siloShells", s, "ringSpacing", hoop, False)
    for p in doc["platedPanels"]:
        for field in ("stressX", "stressZ", "shearStress"):
            if p[field] == 0:
                add("platedPanels", p, field, [f"1-5.10.{p['id']}"], False)
    for c in doc["coldFormedMembers"]:
        for field in ("webSlope", "oppositeFlangeWidth"):
            if c[field] <= 0:
                add("coldFormedMembers", c, field, [f"1-3.section.fe.{c['id']}"])
    for g in doc["formingGains"]:
        if g["usedYield"] <= 0:
            add("formingGains", g, "usedYield", [f"1-3.3.2.2.fya.{g['id']}"], False)


def structures(doc, add):
    """🗼 EN 1993-1-1 6.4, EN 1993-3-2 5.2 and EN 1993-6 5.7."""
    for r in doc["builtUpMembers"]:
        if r["planes"] == 0:
            add("builtUpMembers", r, "planes", [f"1-1.6.4.chord.{r['id']}"], False)
    for collection, check, fields in (("towerLegs", "3-2.vortex", ("crossingRate", "designLife", "meanWindSpeed")), ("craneRunways", "6.5.7.vm", ("railRadius", "railContactWidth"))):
        for r in doc[collection]:
            for field in fields:
                if r[field] <= 0:
                    add(collection, r, field, [f"{check}.{r['id']}"], False)


def lengths(doc, members, add):
    """📏 EN 1993-1-1 6.3.1.3 and 6.3.2.2, EN 1993-1-2 4.2.3 and EN 1993-3-1 6.3: an instability check without the buckling or restraint length it needs; the rows named after a combination are compared in Rust alone."""
    sections = {s["id"]: s for s in doc["sections"]}

    def missing(m, checks, y=False, z=False, lateral=False):
        for asked, field in ((y, "bucklingLengthY"), (z, "bucklingLengthZ")):
            if asked and m[field] <= 0:
                add("members", m, field, checks)
        twists = m["memberType"] in ("Beam", "BeamColumn") and sections.get(m["sectionId"], {}).get("kind") != "Angle"
        if lateral and twists and max(m["ltbLength"], m["ltbRestraintSpacing"]) <= 0:
            add("members", m, "ltbLength", checks)

    for m in doc["members"]:
        k = m["id"]
        missing(m, [f"6.3.1.tf.{k}"], z=True)
        missing(m, [f"5.3.2.bow.{k}"], y=True, z=True)
        missing(m, [f"6.3.2.3.rolled.{k}", f"6.3.2.4.cf.{k}"], lateral=True)
        missing(m, [f"1-4.5.5.{k}"], y=True, z=True, lateral=True)
    used = (("fireExposures", ["1-2.nfi", "1-2.4.2.3.int"], dict(y=True, z=True)), ("fireExposures", ["1-2.4.2.3.ltb", "1-2.4.2.3.int"], dict(lateral=True)), ("frameBars", ["1-1.5.2.member"], dict(y=True, z=True, lateral=True)), ("frameBars", ["1-1.5.2.second-order"], dict(y=True)), ("restraints", ["1-1.6.3.4.general"], dict(z=True)), ("builtUpMembers", ["1-1.6.4.chord"], dict(y=True, z=True)), ("towerLegs", ["3-1.tower"], dict(y=True, z=True)))
    for collection, checks, asked in used:
        for r in doc[collection]:
            if r["memberId"] in members:
                missing(members[r["memberId"]], [f"{check}.{r['id']}" for check in checks], **asked)


MEMBER_CHECKS = ("6.3.1.tf", "5.3.2.bow", "6.3.2.3.rolled", "6.3.2.4.cf", "7.2.3.freq", "1-4.ss", "1-4.5.5", "1-10.t")


def idle(action):
    """🪶 The field without which a frame action puts no load on the frame, `None` while it loads it."""
    force = action["fx"] != 0 or action["fz"] != 0
    if action["kind"] == "NodalMoment":
        return None if action["my"] != 0 else "my"
    if not force:
        return "fz"
    return "endRatio" if action["kind"] == "BarUniform" and action["endRatio"] <= action["startRatio"] else None


def frame(doc, out):
    """🏗 EN 1993-1-1 5.2: every check on the forces of the frame rests on its actions; the strength checks of a frame member are named after their combination, so they are compared in Rust alone."""
    derived = [b["memberId"] for b in doc["frameMemberBases"] if b["basis"] == "FrameDerived"]
    checks = [f"en1993.{check}.{bar['id']}" for bar in doc["frameBars"] for check in ("1-1.5.2.frame", "1-1.5.2.second-order", "1-1.5.2.member")] + [f"en1993.{check}.{m}" for m in derived for check in MEMBER_CHECKS]
    for action in doc["frameActions"]:
        field = idle(action)
        if field:
            out.extend((check, f"frameActions[id={action['id']}].{field}", True) for check in checks)


def cautious(doc):
    """🪞 The document with the unfavourable value of every ratio and height that is zero: ψ = 1 for the members and the cold-formed plates, the load on the top flange; `None` when nothing changes."""
    import copy

    twin = copy.deepcopy(doc)
    for m in twin["members"]:
        if m["endMomentRatioPsi"] == 0 and m["momentDiagram"] != "Uniform":
            m["endMomentRatioPsi"] = 1.0
    for c in twin["coldFormedMembers"]:
        if c["psi"] == 0:
            c["psi"] = 1.0
    sections, members = {s["id"]: s for s in doc["sections"]}, {m["id"]: m for m in doc["members"]}
    for r in twin["restraints"]:
        section = sections.get(members.get(r["memberId"], {}).get("sectionId"))
        if section and r["loadHeight"] == 0 and r["loadDistribution"] == "Udl":
            r["loadHeight"] = section["h"] / 2
    return None if twin == doc else twin
