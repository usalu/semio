import re, sys, pathlib
SRC = pathlib.Path(sys.argv[1])
OUT = pathlib.Path(sys.argv[2])
V = "️"
MODS = {
    "site": [("🪨", "ground", "DeGroundCombo EnGroundType EnSpectrumType", "ground classification of the site"), ("📡", "subject", "ImportanceClass En1998Site", "importance class and the seismic site subject")],
    "loads": [],
    "geotechnical": [("🏗", "foundation", "En1998Foundation", "foundations"), ("🛡", "retaining-wall", "En1998RetainingWall", "retaining walls"), ("🟫", "soil-layer", "En1998SoilLayer", "soil layers"), ("🏔", "slope", "En1998Slope", "slopes"), ("📈", "accelerogram", "En1998Accelerogram", "accelerograms")],
    "buildings": [("🧭", "system", "AnalysisDirection SystemType StructuralMaterial DuctilityClass En1998System", "lateral force resisting systems"), ("🪜", "storey", "En1998Storey", "storeys"), ("🧱", "member", "MemberKind StiffnessBasis En1998Member", "members"), ("🏠", "building", "T1Method DriftLimitClass En1998Building", "buildings"), ("🧩", "diaphragm", "DiaphragmMaterial En1998Diaphragm", "diaphragms"), ("🔩", "joint", "En1998Joint", "beam-column joints"), ("🎯", "critical-region", "En1998CriticalRegion", "critical regions"), ("🔗", "tie-beam", "En1998TieBeam", "tie beams")],
    "bridges": [("🛣", "bridge", "En1998Bridge", "bridges"), ("🗼", "pier", "PierStiffnessBasis En1998Pier", "piers"), ("🧸", "bearing", "BearingDevice En1998Bearing", "bearings"), ("🛞", "isolation-system", "En1998IsolationSystem", "isolation systems"), ("🦶", "pier-base", "En1998PierBase", "pier bases")],
    "assets": [("🧾", "assessment", "LimitState AnalysisMethodChoice KnowledgeLevel En1998Assessment", "assessments"), ("🌾", "silo", "En1998Silo", "silos"), ("🛢", "tank", "En1998Tank", "tanks"), ("🏰", "tower", "En1998Tower", "towers"), ("📍", "placement", "En1998Placement", "placements")],
}
DOMAINS = {
    "site": ("🌍"+V, "DeGroundCombo EnGroundType EnSpectrumType ImportanceClass En1998Site", "site and ground: the seismic site subject and its ground classification"),
    "loads": ("📊"+V, "ImposedCategory En1998VariableAction", "variable actions shared by storeys, bridges and assets"),
    "geotechnical": ("⛰"+V, "En1998Foundation En1998RetainingWall En1998SoilLayer En1998Slope En1998Accelerogram", "geotechnical rows: foundations, retaining walls, soil layers, slopes and accelerograms"),
    "buildings": ("🏢"+V, "AnalysisDirection SystemType StructuralMaterial DuctilityClass En1998System En1998Storey MemberKind StiffnessBasis En1998Member T1Method DriftLimitClass En1998Building DiaphragmMaterial En1998Diaphragm En1998Joint En1998CriticalRegion En1998TieBeam", "building rows: systems, storeys, members, diaphragms, joints, critical regions and tie beams"),
    "bridges": ("🌉"+V, "PierStiffnessBasis En1998Pier BearingDevice En1998Bearing En1998Bridge En1998IsolationSystem En1998PierBase", "bridge rows: bridges, piers, bearings, isolation systems and pier bases"),
    "assets": ("🏭"+V, "LimitState AnalysisMethodChoice KnowledgeLevel En1998Assessment En1998Silo En1998Tank En1998Tower En1998Placement", "asset rows: assessments, silos, tanks, towers and placements"),
}
OWNER = {n: d for d, (_, names, _) in DOMAINS.items() for n in names.split()}
text = SRC.read_text(encoding="utf-8")
lines = text.split("\n")
start = next(i for i, l in enumerate(lines) if l.startswith("pub const EN1998_DOCUMENT_SCHEMA")) + 2
head, body = lines[:start], "\n".join(lines[start:])
blocks = [b for b in re.split(r"\n\s*\n", body.strip("\n")) if b.strip()]
by = {d: [] for d in DOMAINS}
keep = []
for b in blocks:
    m = re.search(r"^(?:pub (?:struct|enum) |impl )(\w+)", b, re.M)
    if b.lstrip().startswith("#[path") or not m:
        keep.append(b); continue
    by[OWNER[m.group(1)]].append((m.group(1), b))
mapping = {}
for d, items in by.items():
    for n, _ in items:
        mapping[n] = d
assert set(mapping) == set(OWNER), set(OWNER) ^ set(mapping)
DEPS = {}
for d, items in by.items():
    own = {n for n, _ in items}
    code = "\n".join(b for _, b in items)
    DEPS[d] = sorted({OWNER[n] for n in OWNER if OWNER[n] != d and re.search(r"\b" + n + r"\b", code)})
def crate(d): return "semio_s_artifact_norm_en1998_model_" + d
for d, items in by.items():
    emoji, _, what = DOMAINS[d]
    blocks = dict()
    for n, b in items: blocks.setdefault(n, []).append(b)
    mods = MODS[d]
    assigned = {n for _, _, ns, _ in mods for n in ns.split()}
    if mods: assert assigned == {n for n, _ in items}, (d, assigned ^ {n for n, _ in items})
    def imports(code, own):
        out = []
        for dep in DEPS[d]:
            used = sorted({n for n in OWNER if OWNER[n] == dep and re.search(r"\b" + n + r"\b", code)})
            if used: out.append(f"use {crate(dep)}::{{{', '.join(used)}}};".replace("{" + used[0] + "}", used[0]) if len(used) == 1 else f"use {crate(dep)}::{{{', '.join(used)}}};")
        local = sorted({n for n in OWNER if OWNER[n] == d and n not in own and re.search(r"\b" + n + r"\b", code)})
        if local: out.append(f"use crate::{{{', '.join(local)}}};" if len(local) > 1 else f"use crate::{local[0]};")
        return out
    root = [f"//! {emoji} EN 1998 {what}.", "", "extern crate semio_framework_value_derive as value_derive;", ""]
    base = OUT / d
    base.mkdir(parents=True, exist_ok=True)
    if not mods:
        code = "\n\n".join(b for _, b in items)
        imp = imports(code, {n for n, _ in items})
        root += imp + ([""] if imp else []) + [code]
    else:
        for e, name, ns, desc in mods:
            names = ns.split()
            code = "\n\n".join(b for n, b in items if n in names)
            imp = imports(code, set(names))
            used = {re.match(r"\s*///\s*(\S+)", l).group(1).replace(V, "") for l in code.split("\n") if re.match(r"\s*///\s*\S", l)}
            he = next(x for x in [e, "🗂", "📚", "📖", "🪪", "🔖", "🧾"] if x not in used)
            body = [f"//! {he}{V} EN 1998 {desc}.", ""] + imp + ([""] if imp else []) + [code]
            p = base / f"{e}{V}{name}" / "🦀️.rs"
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text("\n".join(body) + "\n", encoding="utf-8")
            pubs = [n for n, b in items if n in names and re.search(r"^pub (struct|enum) " + n + r"\b", b, re.M)]
            ident = name.replace("-", "_")
            lst = pubs[0] if len(pubs) == 1 else "{" + ", ".join(pubs) + "}"
            root += [f'#[path = "{e}{V}{name}/🦀️.rs"]', f"mod {ident};", f"pub use {ident}::{lst};", ""]
    (base / "🦀️.rs").write_text("\n".join(root).rstrip("\n") + "\n", encoding="utf-8")
reexports = []
for d, items in by.items():
    pub = [n for n, b in items if re.search(r"^pub (struct|enum) " + n + r"\b", b, re.M)]
    reexports.append(f"pub use {crate(d)}::{{{', '.join(pub)}}};")
model = "\n".join(head) + "\n" + "\n".join(reexports) + "\n\n" + "\n\n".join(keep) + "\n"
(OUT / "model.rs").write_text(model, encoding="utf-8")
print({d: DEPS[d] for d in DEPS})
for d in by: print(d, sum(len(p.read_bytes()) for p in (OUT / d).rglob("*.rs")), len((OUT / d / "🦀️.rs").read_text(encoding="utf-8").split("\n")))
print("model", len(model.encode()))
print(keep and [k[:60] for k in keep])
