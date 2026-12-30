"""🕳️ Forgotten entries of an EN 1993 document: an input that was never entered is stored as zero. The table names, per row and check, the inputs the clause needs; a zero leaves the row open (`en1993.input.<collection>.<row>.<block>`, unverified basis) and keeps every check of the block that would hold from passing, while a check that fails with the most favourable value stays failed. Written from the clauses named in each group, not from the Rust. See https://eurocodes.jrc.ec.europa.eu/."""


def _acts(row):
    """🏋️ Whether any action of the row has a force."""
    return any(a["force"] != 0 for a in row["actions"])


def _twisted(doc, member_id):
    """🌀 Whether a member carries torsion."""
    return any(a["memberId"] == member_id and a["action"]["t"] != 0 for a in doc["memberActions"])


def _is(value, *names):
    """🏷️ Compares an enumeration value without regard to case."""
    return str(value).lower() in {n.lower() for n in names}


def _sheet_pile(p):
    """🧷 Whether the pile is a sheet pile with an environment (EN 1993-5 4 and 5.2)."""
    return not _is(p["environment"], "Unset", "") and p["sectionModulus"] > 0


def _explicit_rows(doc, joint):
    """🔩 The explicit bolt rows of an end plate joint (EN 1993-1-8 6.2.7.2)."""
    return [r for r in doc["jointRows"] if r["jointId"] == joint["id"] and r["bolts"] > 0 and r["lever"] > 0]


def _positive(row, *fields):
    """➕ The named fields with their entered state: above zero."""
    return {f: row[f] > 0 for f in fields}


def _entered(row, *fields):
    """🔢 The named signed fields with their entered state: not zero."""
    return {f: row[f] != 0 for f in fields}


def groups(doc):
    """📋 One entry per row and block: collection, row id, block, the inputs with their entered state and the check families that compute with them."""
    out = []

    def add(collection, row, block, inputs, *families):
        out.append((collection, row["id"], block, inputs, [f"{family}.{row['id']}" for family in families]))

    materials = {m["id"]: m for m in doc["materials"]}
    members = {m["id"]: m for m in doc["members"]}
    for s in doc["sections"]:
        if _is(s["kind"], "RolledI", "WeldedI") and any(m["sectionId"] == s["id"] and _twisted(doc, m["id"]) for m in doc["members"]):
            add("sections", s, "warping", _positive(s, "iw"))
    for m in doc["members"]:
        if _is(m["torsionLoad"], "Point") and _twisted(doc, m["id"]):
            add("members", m, "torque", _positive(m, "torquePosition"))
        actions = [a for a in doc["memberActions"] if a["memberId"] == m["id"]]
        if actions:
            add("memberActions", actions[0], "effects", {"action": any(v != 0 for a in actions for v in a["action"].values())})
    for b in doc["bucklingLengths"]:
        ends = [field for end, field in (("restraintA", "columnStiffnessA"), ("restraintB", "columnStiffnessB")) if _is(b[end], "Framed")]
        add("bucklingLengths", b, "stiffness", _positive(b, *ends), "en1993.1-1.6.3.1.3.lcr")
    for d in doc["fatigueDetails"]:
        add("fatigueDetails", d, "band", {"spectrum": all(b["deltaSigma"] != 0 and b["cycles"] != 0 for b in d["spectrum"])}, "en1993.1-9.fat")
    for s in doc["fatigueStresses"]:
        add("fatigueStresses", s, "fibre", {"fibreZ": s["fibreZ"] != 0 or s["fibreY"] != 0}, "en1993.1-9.5.range")
    for r in doc["restraints"]:
        if r["hingeToRestraint"] > 0 or r["generalMethod"] == 1 and r["designMoment"] > 0:
            add("restraints", r, "axial", _entered(r, "designAxial"), "en1993.1-1.6.3.4.general", "en1993.1-1.6.3.5.lm")
    for f in doc["fireExposures"]:
        if f["protectionThickness"] > 0:
            add("fireExposures", f, "conductivity", _positive(f, "protectionConductivity"), "en1993.1-2.prot", "en1993.1-2.theta", "en1993.1-2.nfi")
        if _is(materials.get(members.get(f["memberId"], {}).get("materialId"), {}).get("kind"), "Stainless"):
            add("fireExposures", f, "stainless", _positive(f, "designTemperature"), "en1993.1-4.fire")
    for s in doc["storeys"]:
        if s["bracingLoad"] > 0 and s["bracingLength"] > 0:
            add("storeys", s, "deflection", _positive(s, "bracingDeflection"), "en1993.1-1.5.3.3.bracing")
    for j in doc["joints"]:
        families = ("en1993.1-8.6.3.mj", "en1993.1-8.5.2.sj", "en1993.1-8.6.2.comp")
        if _is(j["kind"], "Bolted", "Welded"):
            loaded = j["weldForceLongitudinal"] != 0 or j["weldForceTransverse"] != 0 or any(a["shear"] != 0 or a["tension"] != 0 for a in j["actions"])
            add("joints", j, "actions", {"actions": loaded}, *(f"en1993.1-8.{f}" for f in ("3.6.shear", "3.6.bearing", "3.9.slip", "4.5.simplified", "4.5.directional")))
        elif _is(j["kind"], "EndPlate"):
            rows = _explicit_rows(doc, j)
            geometry = _positive(j, "columnWebDepth", *(() if rows else ("extensionToFlange", "extensionEdge", "boltGripLength")))
            if j["momentDemand"] < 0:
                geometry["momentDemand"] = False
            add("joints", j, "endplate", geometry, *families)
            add("joints", j, "transformation", _positive(j, "transformationParameter"), *families)
            if _is(j["assumedClass"], "Rigid") and j["bracedFrame"] == 0:
                add("joints", j, "ratio", _positive(j, "stiffnessRatio"), "en1993.1-8.5.2.sj")
            dependants = [f"en1993.1-8.6.2.row.{r['id']}" for r in rows]
            for collection, row_id, _, _, checks in out[-3:]:
                if collection == "joints" and row_id == j["id"]:
                    checks += dependants
            for r in rows:
                out.append(("jointRows", r["id"], "tstub.of", _bolt_row(r), [f"{f}.{j['id']}" for f in families] + dependants))
        elif _is(j["kind"], "BasePlate") and j["baseMoment"] != 0:
            add("joints", j, "anchorage", _positive(j, "boltToWeb", "anchorLength"), "en1993.1-8.6.2.base")
    for r in doc["jointRows"]:
        add("jointRows", r, "tstub", _bolt_row(r))
    for b in doc["foundationBlocks"]:
        add("foundationBlocks", b, "grout", _positive(b, "groutThickness"), "en1993.1-8.6.2.grout")
        if b["anchorCount"] > 0 and b["anchorEmbedment"] > 0:
            add("foundationBlocks", b, "cone", _positive(b, "anchorEdgeDistance"), "en1993.1-8.6.2.cone")
    for j in doc["hollowJoints"]:
        add("hollowJoints", j, "braces", _entered(j, "brace1Force", "brace2Force"), "en1993.1-8.7.4.gap")
    for c in doc["coldFormedMembers"]:
        gains = [g for g in doc["formingGains"] if g["memberId"] == c["id"]]
        add("coldFormedMembers", c, "actions", {"actions": _acts(c)}, "en1993.1-3.cf")
        if c["supportReaction"] > 0:
            add("coldFormedMembers", c, "category", {"cripplingCategory": c["cripplingCategory"] in (1, 2)}, "en1993.1-3.6.1.7", "en1993.1-3.6.1.11")
        if c["supportReaction"] > 0 or any(g["bends"] > 0 for g in gains):
            add("coldFormedMembers", c, "corner", _positive(c, "cornerRadius"), "en1993.1-3.6.1.7", "en1993.1-3.6.1.11")
            out[-1][4].extend(f"en1993.1-3.3.2.2.fya.{g['id']}" for g in gains)
        if c["lipLength"] > 0 and c["flangeStress"] > 0 and c["springFactor"] > 0:
            add("coldFormedMembers", c, "spring", _positive(c, "oppositeFlangeWidth"), "en1993.1-3.5.5.dist")
        if c["purlinSpan"] > 0:
            add("coldFormedMembers", c, "lateral", _entered(c, "purlinLateralRatio"), "en1993.1-3.E.purlin")
    for p in doc["platedPanels"]:
        add("platedPanels", p, "actions", {"actions": _acts(p)}, "en1993.1-5.plate")
        if p["stiffenerInertia"] > 0 and p["stiffenerArea"] > 0 and p["compressionStress"] > 0:
            add("platedPanels", p, "imperfection", _positive(p, "stiffenerEccentricity", "stiffenerAlpha"), "en1993.1-5.4.5")
        if p["alphaCr"] > 0:
            add("platedPanels", p, "field", {"stressX": any(p[k] != 0 for k in ("stressX", "stressZ", "shearStress"))})
        if p["shearForce"] != 0 and p["corrugationFlat"] > 0 and p["corrugationDepth"] > 0:
            add("platedPanels", p, "fold", _positive(p, "corrugationProjection"), "en1993.1-5.D.shear")
        if not _is(p["stiffenerShape"], "None", ""):
            flange = () if _is(p["stiffenerShape"], "Flat") else ("stiffenerFlangeWidth", "stiffenerFlangeThickness")
            add("platedPanels", p, "outline", _positive(p, "stiffenerDepth", "stiffenerThickness", *flange))
    for s in doc["siloShells"]:
        add("siloShells", s, "solid", _positive(s, "gamma", "depth", "k"), "en1993.4-1.silo", "en1993.4-1.5.2.ph", "en1993.4-1.5.2.nx")
        pairs = (("meridionalStress", "boundaryFactorAxial"), ("hoopStress", "boundaryFactorHoop"), ("shellShearStress", "boundaryFactorShear"))
        if any(s[stress] != 0 for stress, _ in pairs):
            add("siloShells", s, "component", {stress: s[stress] != 0 or s[factor] == 0 for stress, factor in pairs}, "en1993.1-6.8.5.int", "en1993.1-6.6.2.vm")
        if s["temperatureChange"] != 0:
            add("siloShells", s, "pipe", _positive(s, "internalPressure"))
    for c in doc["tensionComponents"]:
        add("tensionComponents", c, "actions", {"actions": _acts(c)}, "en1993.1-11.tc", "en1993.1-11.6.2.cable", "en1993.1-8.3.6.rod", "en1993.1-8.3.13.pin", "en1993.1-8.3.13.pinb")
    for b in doc["bridgeFatigue"]:
        add("bridgeFatigue", b, "range", _positive(b, "deltaSigmaP", "phi2"), "en1993.2.fat", "en1993.2.9.5", "en1993.2.9.5.deck")
        add("bridgeFatigue", b, "equivalence", _positive(b, "lambda"), "en1993.2.fat")
        if b["secondLaneTraffic"] != 0 or b["secondLaneWeight"] != 0:
            add("bridgeFatigue", b, "lane", _positive(b, "secondLaneTraffic", "secondLaneWeight"), "en1993.2.9.5", "en1993.2.9.5.deck")
    for t in doc["towerLegs"]:
        add("towerLegs", t, "wind", _positive(t, "forceCoefficient", "dynamicFactor"), "en1993.3-1.tower")
        add("towerLegs", t, "actions", {"actions": _acts(t)}, "en1993.3-1.tower")
        if t["shellThickness"] > 0 and t["ringMode"] >= 2:
            add("towerLegs", t, "speed", _positive(t, "meanWindSpeed"), "en1993.3-2.ovalling")
    for p in doc["piles"]:
        add("piles", p, "driving", _positive(p, "drivingStress"), "en1993.5.drive", "en1993.5.comp")
        add("piles", p, "ground", _positive(p, "embeddedLength", "shaftPerimeter"), "en1993.5.comp")
        add("piles", p, "actions", {"actions": _acts(p)}, "en1993.5.comp")
        if _sheet_pile(p):
            add("piles", p, "corrosion", _positive(p, "designLife"), "en1993.5.5.2.m", "en1993.5.5.2.v", "en1993.5.5.2.il")
            add("piles", p, "moment", _positive(p, "designMoment"), "en1993.5.5.2.m")
            add("piles", p, "shear", _positive(p, "designShear"), "en1993.5.5.2.m", "en1993.5.5.2.v")
            add("piles", p, "interlock", _positive(p, "interlockShear"), "en1993.5.5.2.il")
    for c in doc["craneRunways"]:
        add("craneRunways", c, "actions", {"actions": _acts(c)}, "en1993.6.crane")
        if c["maxWheelLoad"] > 0:
            add("craneRunways", c, "eccentricity", _positive(c, "wheelEccentricity"), "en1993.6.5.7.vm")
            add("craneRunways", c, "global", _entered(c, "longitudinalStress"), "en1993.6.5.7.vm")
    return out


def _bolt_row(row):
    """🔩 The T-stub inputs of a bolt row (EN 1993-1-8 Table 6.2 and 6.2.6.5)."""
    return _positive(row, "gripLength", *(("extensionToFlange", "extensionEdge") if _is(row["rowType"], "Extended") else ()))


def rows(doc):
    """🚫 The open rows: `(check id, missing fields)`."""
    return [(f"en1993.input.{collection}.{row}.{block}", [f for f, entered in inputs.items() if not entered]) for collection, row, block, inputs, _ in groups(doc) if block != "tstub.of" and not all(inputs.values())]


def blocked(doc):
    """⛔ The ids of the checks that compute with a forgotten entry."""
    return {check for _, _, _, inputs, checks in groups(doc) if not all(inputs.values()) for check in checks}


EFFECTS = {
    "en1993.6.2.3.nt": ("n",), "en1993.6.2.4.n": ("n",), "en1993.6.3.1.nb": ("n",), "en1993.6.3.1.tf": ("n",), "en1993.5.3.2.bow": ("n",), "en1993.1-2.nfi": ("n",),
    "en1993.6.2.5.my": ("my",), "en1993.6.3.2.mb": ("my",), "en1993.6.3.2.3.rolled": ("my",), "en1993.6.3.2.4.cf": ("my",), "en1993.7.sls": ("my",), "en1993.7.2.3.freq": ("my",), "en1993.1-4.ss": ("my",), "en1993.1-12.hss": ("my",),
    "en1993.6.2.5.mz": ("mz",), "en1993.6.2.6.vy": ("vy",), "en1993.6.2.6.vz": ("vz",), "en1993.1-5.5.vbw": ("vz",), "en1993.6.2.7.t": ("t",), "en1993.6.2.7.w": ("n", "my", "mz", "t"),
    "en1993.6.2.9.mn": ("n", "my", "mz"), "en1993.6.3.3.inta": ("n", "my", "mz"), "en1993.6.3.3.intb": ("n", "my", "mz"), "en1993.1-4.5.5": ("n", "my", "mz"), "en1993.1-10.t": ("n", "my", "mz"), "en1993.1-9.5.range": ("n", "my", "mz"),
    "en1993.2.int": ("n", "my"), "en1993.3-1.tower.nm": ("my", "mz"),
}


SYMBOLS = {"n": "N", "vy": "V_y", "vz": "V_z", "my": "M_y", "mz": "M_z", "t": "T"}


def notes(doc, member_id, family, cases=None):
    """🔕 The English and German sentences about actions of the member that are 0 in an effect the check rests on while another action has it; the 0 is a load case without that effect, so the result stays."""
    if any(b["memberId"] == member_id and _is(b["basis"], "FrameDerived") for b in doc["frameMemberBases"]):
        return "", ""
    actions = [a for a in doc["memberActions"] if a["memberId"] == member_id and (cases is None or a["loadCaseId"] in cases)]
    en, de = "", ""
    for effect in EFFECTS[family]:
        zero = [a["id"] for a in actions if a["action"][effect] == 0]
        if not zero or len(zero) == len(actions):
            continue
        many = len(zero) > 1
        en += f" Action{'s' if many else ''} {', '.join(zero)} {'have' if many else 'has'} {SYMBOLS[effect]} = 0 beside other values; 0 is taken as none."
        de += f" Einwirkung{'en' if many else ''} {', '.join(zero)} {'haben' if many else 'hat'} {SYMBOLS[effect]} = 0 neben anderen Werten; 0 gilt als keine."
    return en, de


def unloaded(doc):
    """🪶 Members without any action: open, unless the forces are entered at a tower leg of the member or follow from the frame."""
    sections, materials = {s["id"] for s in doc["sections"]}, {m["id"] for m in doc["materials"]}
    loaded = {a["memberId"] for a in doc["memberActions"]} | {b["memberId"] for b in doc["frameMemberBases"] if _is(b["basis"], "FrameDerived")}
    legs = {t["memberId"] for t in doc["towerLegs"] if _acts(t)}
    return [(f"en1993.6.2.uls.{m['id']}", "notApplicable" if m["id"] in legs else "unverifiedBasis") for m in doc["members"] if m["id"] not in loaded and m["sectionId"] in sections and m["materialId"] in materials]
