"""Moves the hub composition from the catch-all `norm` plugin to six subject plugins. Usage: split-composition.py <tree>"""
import os, re, shutil, sys
tree = sys.argv[1]
base = os.path.join(tree, "🌎️hub/🧩️compositions/📕️norm"); ext = os.path.join(base, "🧩️extensions")
read = lambda p: open(p, encoding="utf8").read()
def put(p, t):
    os.makedirs(os.path.dirname(p), exist_ok=True); open(p, "w", encoding="utf8").write(t)
FOLDER = {"din4108": "🧱️din4108", "din16798": "🌬️din16798", "iso16757": "📇️iso16757", "vdi3805": "🏭️vdi3805", "en1997": "🌍️en1997", "en1998": "🫨️en1998", "en1990": "⚖️en1990", "en1991": "🏋️en1991"}
E = os.path.join(ext, "📗️eurocode"); G = os.path.join(ext, "⛰️eurocode-ground"); P = os.path.join(ext, "📇️product-data"); EN = os.path.join(ext, "📒️energy")
SELF = {"norm": base, "eurocode": E}

def move_app(family, source, target, old_crate, new_crate, new_label):
    src, dst = os.path.join(source, "🗃️apps", FOLDER[family]), os.path.join(target, "🗃️apps", FOLDER[family])
    os.makedirs(os.path.dirname(dst), exist_ok=True); shutil.move(src, dst)
    depth_changed = source == base
    for d, _, fs in os.walk(dst):
        for f in fs:
            p = os.path.join(d, f); t = read(p)
            t = t.replace(f"{old_crate}-{family}", f"{new_crate}-{family}").replace(f"{old_crate.replace('-', '_')}_{family}", f"{new_crate.replace('-', '_')}_{family}")
            if f == "Cargo.toml":
                if depth_changed: t = t.replace('workspace = "../../../../../../.."', 'workspace = "../../../../../../../../.."')
                t = re.sub(r'description = "The (\w+) (editor|viewer) app of the .*?"', rf'description = "The \1 \2 app of the {new_label} Norm plugin, instantiated once"', t)
            t = re.sub(r"app of the `norm(-eurocode)?` plugin", f"app of the `{new_crate.replace('semio-hub-', '')}` plugin", t)
            put(p, t)

for family in ("din4108", "din16798"): move_app(family, base, EN, "semio-hub-norm", "semio-hub-norm-energy", "energy")
for family in ("iso16757", "vdi3805"): move_app(family, base, P, "semio-hub-norm", "semio-hub-norm-product-data", "product data")
for family in ("en1997", "en1998"): move_app(family, E, G, "semio-hub-norm-eurocode", "semio-hub-norm-eurocode-ground", "eurocode ground")
print("moved")


RUST = "📦️packages/🦀️rust"; COMP = "🧩️component"
def camel(f): return f[0].upper() + f[1:]
def edit(p, pairs):
    t = read(p)
    for a, b in pairs:
        if a not in t: raise SystemExit(f"missing in {p}: {a[:90]}")
        t = t.replace(a, b)
    put(p, t)
def drop_lines(t, family): return "".join(l for l in t.splitlines(True) if not re.search(family, l, re.I))

# --- library roots -----------------------------------------------------------------
base_lib, euro_lib, energy_lib = read(f"{base}/🦀️.rs"), read(f"{E}/🦀️.rs"), read(f"{EN}/🦀️.rs")

ground = euro_lib
for f in ("en1990", "en1991"): ground = drop_lines(ground, f)
ground = "//! ⛰️ Norm Eurocode Ground plugin — Eurocode geotechnical and seismic design (EN 1997, EN 1998).\n" + ground.lstrip("\n")
ground = ground.replace("NormEurocodeApps", "NormEurocodeGroundApps").replace("Norm Eurocode editor/viewer", "Norm Eurocode Ground editor/viewer").replace("semio_hub_norm_eurocode_en", "semio_hub_norm_eurocode_ground_en").replace('"norm-eurocode"', '"norm-eurocode-ground"').replace("semio:norm-eurocode", "semio:norm-eurocode-ground").replace('native("Norm Eurocode", "Norm Eurocode")', 'native("Norm Eurocode Ground and Seismic", "Norm Eurocode Baugrund und Erdbeben")').replace("the Norm Eurocode plugin", "the Norm Eurocode Ground plugin")
put(f"{G}/🦀️.rs", ground)

euro = euro_lib
first = euro.splitlines(True)[0]
for f in ("en1997", "en1998"): euro = drop_lines(euro, f)
euro = "//! 📗️ Norm Eurocode plugin — Eurocode basis of design and actions (EN 1990, EN 1991).\n" + euro.replace(first, "").lstrip("\n")
put(f"{E}/🦀️.rs", euro)

product = euro_lib.replace(first, "")
for f in ("en1990", "en1991"): product = drop_lines(product, f)
for old, new in (("en1997", "iso16757"), ("en1998", "vdi3805")): product = product.replace(old, new).replace(camel(old), camel(new))
product = "//! 📇️ Norm Product Data plugin — building-services product catalogues (ISO 16757, VDI 3805).\n" + product.lstrip("\n")
product = product.replace("NormEurocodeApps", "NormProductDataApps").replace("Norm Eurocode editor/viewer", "Norm Product Data editor/viewer").replace("semio_hub_norm_eurocode_", "semio_hub_norm_product_data_").replace('"norm-eurocode"', '"norm-product-data"').replace("semio:norm-eurocode", "semio:norm-product-data").replace('native("Norm Eurocode", "Norm Eurocode")', 'native("Norm Product Data", "Norm Produktdaten")').replace("the Norm Eurocode plugin", "the Norm Product Data plugin")
product = product.replace("semio_s_artifact_norm_iso16757::definition()", "semio_s_artifact_norm_iso16757_model::definition()")
put(f"{P}/🦀️.rs", product)

def fleet(families, crate):
    enum = "".join(f"        {camel(f)}{r}({crate}_{f}_{r.lower()}::{camel(f)}{r}App),\n" for f in families for r in ("Editor", "Viewer"))
    return enum
wrap = {("din4108", "Editor"): "VcsArtifactApp<EditorApp<semio_s_artifact_norm_din4108_editor::Din4108PlayApp>>"}
macro = euro_lib[euro_lib.index("/// 🪄️ Implements"):euro_lib.index("apps_from_instance! {")].replace("NormEurocodeApps", "NormEnergyApps")
block = base_lib[base_lib.index("apps_from_instance! {"):base_lib.index("//#endregion 🗃️Apps")]
for f in ("iso16757", "vdi3805"): block = drop_lines(block, f)
block = block.replace("semio_hub_norm_din", "semio_hub_norm_energy_din")
en = energy_lib.replace("building energy performance assessment (DIN V 18599), composed with semio members", "thermal protection, indoor environment and energy performance of buildings (DIN 4108, DIN EN 16798, DIN V 18599)")
anchor = "        Din18599Viewer(semio_hub_norm_energy_din18599_viewer::Din18599ViewerApp),\n    }\n}\n"
assert anchor in en
en = en.replace(anchor, anchor.replace("    }\n}\n", fleet(("din4108", "din16798"), "semio_hub_norm_energy") + "    }\n}\n") + "\n" + macro + block)
def section(prefix_test): return "".join(l for l in base_lib[base_lib.index("pub fn plugin()"):].splitlines(True) if prefix_test(l) and re.search("din4108|din16798", l))
en = en.replace("    PluginBuilder::<_, NormEnergyApps>", section(lambda l: l.startswith("    let ")) + "    PluginBuilder::<_, NormEnergyApps>")
en = en.replace("        .artifact(din18599)\n", "        .artifact(din18599)\n" + section(lambda l: l.startswith("        .artifact(")))
tail = "        .viewer_mutation_roster::<semio_s_artifact_norm_din18599_viewer::Din18599Viewer>()\n"; assert tail in en
en = en.replace(tail, tail + section(lambda l: re.match(r"        \.(editor|viewer)", l)))
act = "        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_din18599_model::artifact_kind().id })\n"; assert act in en
en = en.replace(act, act + section(lambda l: l.startswith("        .activation(")))
put(f"{EN}/🦀️.rs", en)

# --- group tags --------------------------------------------------------------------
TAGS = {EN: '"norm", "building-energy"', P: '"norm", "product-data"', E: '"norm", "eurocodes"', G: '"norm", "eurocodes"', f"{ext}/📓️eurocode-structural": '"norm", "eurocodes"', f"{ext}/📙️eurocode-materials": '"norm", "eurocodes"'}
for root, tags in TAGS.items(): edit(f"{root}/🦀️.rs", [('.tags(["norm"])', f".tags([{tags}])")])

# --- packages, components, tests of the two new plugins ------------------------------
def clone(target, emoji_dir, slug, keep, families, label, description):
    """Derives a plugin directory from the eurocode one; `families` maps the eurocode family names to the new ones."""
    snake = slug.replace("-", "_")
    for rel in (f"{RUST}/Cargo.toml", f"{RUST}/📋️project.json", f"{RUST}/📜️script.ts", f"{COMP}/🦀️.rs", f"{COMP}/{RUST}/Cargo.toml", f"{COMP}/{RUST}/build.rs", "🧪️tests/🖥️app-surface/🦀️.rs"):
        t = EURO_FILES[rel]
        if rel.endswith("Cargo.toml") or rel.endswith("🖥️app-surface/🦀️.rs"):
            if rel == f"{COMP}/{RUST}/Cargo.toml":
                parts = re.split(r"(?=\[\[package\.metadata\.semio\.playground\]\])", t)
                last, rest = parts[-1].split("[[package.metadata.semio.build-script.files]]", 1)
                parts = parts[:-1] + [last, "[[package.metadata.semio.build-script.files]]" + rest]
                t = "".join(p for p in parts if not (p.startswith("[[package.metadata.semio.playground]]") and not any(f'"{f}"' in p for f in keep)))
            elif rel.endswith("🖥️app-surface/🦀️.rs"):
                t = "".join(l for l in t.splitlines(True) if l.startswith("const VARIANTS") or not re.search("en1990|en1991", l))
                t = re.sub(r"const VARIANTS.*", 'const VARIANTS: &[&str] = &[' + ", ".join(f'"{f}"' for f in keep) + "];", t)
            else:
                t = "".join(l for l in t.splitlines(True) if l.startswith("description") or not re.search("en1990|en1991", l))
        t = t.replace("norm-eurocode-ground.", "norm-eurocode.")
        t = t.replace("semio_hub_norm_eurocode", f"semio_hub_norm_{snake}").replace("NormEurocodeApps", label).replace("📗️eurocode", emoji_dir + slug).replace("norm-eurocode", f"norm-{slug}").replace("📗️", emoji_dir)
        for a, b in families.items(): t = t.replace(a, b).replace(camel(a), camel(b))
        t = re.sub(r'description = "Norm Eurocode plugin.*"', f'description = "{description}"', t)
        put(f"{target}/{rel}", t)
EURO_FILES = {rel: read(f"{E}/{rel}") for rel in (f"{RUST}/Cargo.toml", f"{RUST}/📋️project.json", f"{RUST}/📜️script.ts", f"{COMP}/🦀️.rs", f"{COMP}/{RUST}/Cargo.toml", f"{COMP}/{RUST}/build.rs", "🧪️tests/🖥️app-surface/🦀️.rs")}
clone(G, "⛰️", "eurocode-ground", ("en1997", "en1998"), {}, "NormEurocodeGroundApps", "Norm Eurocode Ground plugin — Eurocode geotechnical and seismic design (EN 1997, EN 1998)")
clone(P, "📇️", "product-data", ("en1997", "en1998"), {"en1997": "iso16757", "en1998": "vdi3805"}, "NormProductDataApps", "Norm Product Data plugin — building-services product catalogues (ISO 16757, VDI 3805)")

import json
def statements(text, families):
    """The macro statements of a test file that name one of `families`."""
    parts = re.split(r"(?<=\);\n)", text[re.search(r"^(surface_law|value_tree_case)!", text, re.M).start():])
    return "".join(p.lstrip("\n") for p in parts if any(re.search(rf"(?i)norm_{f}", p) for f in families))
def header(text): return text[:re.search(r"^(surface_law|value_tree_case)!", text, re.M).start()]
for name in ("🔬️surface", "🎯️action-args"):
    rel = f"🧪️tests/{name}/🦀️.rs"; b, e, n = read(f"{base}/{rel}"), read(f"{E}/{rel}"), read(f"{EN}/{rel}")
    put(f"{G}/{rel}", header(e) + statements(e, ("en1997", "en1998")))
    put(f"{P}/{rel}", header(e) + statements(b, ("iso16757", "vdi3805")))
    put(f"{E}/{rel}", header(e) + statements(e, ("en1990", "en1991")))
    put(f"{EN}/{rel}", n.rstrip("\n") + "\n\n" + statements(b, ("din4108", "din16798")))

GATE = "🧪️tests/🚦️compliance-gate/🦀️.rs"
b, e, n = read(f"{base}/{GATE}"), read(f"{E}/{GATE}"), read(f"{EN}/{GATE}")
def rows(text, families): return "".join(p for p in re.findall(r"    results\.push\(.*?\n    \)\);\n", text, re.S) if any(f'"{f}",' in p for f in families))
def gate(text, body, count):
    start = text.index("    results.push("); end = text.index("    let mut summary")
    text = text[:start] + body + "\n" + text[end:]
    return re.sub(r"\{failed\}/\d+ families", f"{{failed}}/{count} families", re.sub(r"results\.len\(\), \d+, \"gate must cover all \d+ families", f'results.len(), {count}, "gate must cover all {count} families', text))
scan = b[b.index("/// 🚫 Forbidden"):b.index("/// 🏷️ Artifact folders")] + b[b.index("/// 🗂️ Walk artifact"):b.index('include!("🧰️harness')]
scan = scan.replace('"../../../../../✏️s', '"../../../../../../../✏️s')
put(f"{base}/🧪️tests/🚦️compliance-gate/🔎️gaming/🦀️.rs", "use semio_framework_test_fixtures::fixture_path;\nuse std::path::{Path, PathBuf};\n\n" + scan.rstrip() + "\n\n#[test]\nfn evaluate_paths_hold_no_gaming() {\n    let hits = scan_evaluate_gaming();\n    assert!(hits.is_empty(), \"evaluate-path gaming source-scan failed ({} hits):\\n{}\", hits.len(), hits.join(\"\\n\"));\n}\n")
def scanned(text, dirs):
    inc = 'include!("../../../../🧪️tests/🚦️compliance-gate/🧰️harness/🦀️.rs");\n'
    return text.replace(inc, inc + 'include!("../../../../🧪️tests/🚦️compliance-gate/🔎️gaming/🦀️.rs");\n\n/// 🏷️ Artifact folders of the families this composition gates.\nconst OWNED_FAMILY_DIRS: &[&str] = &[' + ", ".join(f'"{d}"' for d in dirs) + "];\n")
plain = re.sub(r"/// 🖨️ Leak a printed.*?\n}\n\n", "", e, flags=re.S)
put(f"{G}/{GATE}", gate(e, rows(e, ("en1997", "en1998")), 2))
put(f"{E}/{GATE}", gate(plain, rows(e, ("en1990", "en1991")), 2))
put(f"{P}/{GATE}", scanned(gate(plain, rows(b, ("iso16757", "vdi3805")), 2), ("📇️iso16757", "🏭️vdi3805")))
put(f"{EN}/{GATE}", scanned(gate(n, rows(n, ("din18599",)) + rows(b, ("din4108", "din16798")), 3), ("🧱️din4108", "🌬️din16798")))

SURF = "🧪️tests/🖥️app-surface/🦀️.rs"
b, n = read(f"{base}/🖥️app-surface/{SURF}"), read(f"{EN}/{SURF}")
pairs = "".join(l for l in b.splitlines(True) if re.search("norm_(din4108|din16798) =>", l))
line = [l for l in n.splitlines(True) if "norm_din18599 =>" in l][0]
put(f"{EN}/{SURF}", n.replace(line, line + pairs).replace('&["din18599"]', '&["din18599", "din4108", "din16798"]'))
e = EURO_FILES[SURF]
put(f"{E}/{SURF}", drop_lines(drop_lines(e.replace(', "en1997", "en1998"', ""), "norm_en1997"), "norm_en1998"))

# --- manifests ---------------------------------------------------------------------
m = f"{RUST}/Cargo.toml"
t = read(f"{E}/{m}"); d = 'description = "Norm Eurocode plugin — Eurocode basis of design and actions (EN 1990, EN 1991)"'
put(f"{E}/{m}", "".join(d + "\n" if l.startswith("description") else l for l in t.splitlines(True) if l.startswith("description") or not re.search("en199[78]", l)))
bt, nt = read(f"{base}/{m}"), read(f"{EN}/{m}")
runtime, dev = bt.split("[dev-dependencies]")
pick = lambda text: "".join(l.replace("semio-hub-norm-din", "semio-hub-norm-energy-din") for l in text.splitlines(True) if re.match(r"semio-\S*norm-(din4108|din16798)", l))
nt = nt.replace("building energy performance assessment (DIN V 18599), composed with semio members", "thermal protection, indoor environment and energy performance of buildings (DIN 4108, DIN EN 16798, DIN V 18599)")
nt = nt.replace("semio-s-artifact-norm-din18599 = { workspace = true }\n", "semio-s-artifact-norm-din18599 = { workspace = true }\n" + pick(runtime), 1).replace("semio-s-artifact-norm-din18599-examples = { workspace = true }\n", "semio-s-artifact-norm-din18599-examples = { workspace = true }\n" + pick(dev), 1)
put(f"{EN}/{m}", nt)
pt = read(f"{P}/{m}")
extra = [l for l in dev.splitlines(True) if re.match(r"semio-s-artifact-norm-(iso16757|vdi3805)\S*examples", l)]
pt = re.sub(r"semio-s-artifact-norm-(iso16757|vdi3805)-examples = .*\n", "", pt).replace("[dev-dependencies]\n", "[dev-dependencies]\n" + "".join(extra))
put(f"{P}/{m}", pt)
c = f"{COMP}/{RUST}/Cargo.toml"
def playgrounds(text): return re.findall(r"\[\[package\.metadata\.semio\.playground\]\]\n(?:[^\[\n].*\n)+\n", text)
bp = playgrounds(read(f"{base}/{c}"))
of = lambda blocks, fams: "".join(x for x in blocks if any(f'variant = "{f}"' in x for f in fams))
t = read(f"{E}/{c}")
for x in playgrounds(t):
    if "en1997" in x or "en1998" in x: t = t.replace(x, "")
put(f"{E}/{c}", t)
t = read(f"{EN}/{c}"); x = playgrounds(t)[0]; put(f"{EN}/{c}", t.replace(x, x + of(bp, ("din4108", "din16798"))))
t = read(f"{P}/{c}"); old = playgrounds(t); t = t.replace(old[0], of(bp, ("iso16757", "vdi3805")))
for x in old[1:]: t = t.replace(x, "")
put(f"{P}/{c}", t)

SOURCES = '[package.metadata.semio.sources]\nartifacts = ["../../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts"]\n\n'
for root in TAGS:
    t = read(f"{root}/{c}"); k = "[[package.metadata.semio.build-script.files]]"
    if SOURCES not in t: put(f"{root}/{c}", t.replace(k, SOURCES + k, 1))
    t = read(f"{root}/🦀️.rs").replace(",\n/// split from `norm` so each component stays below the wasm function-count limit.", ".")
    put(f"{root}/🦀️.rs", re.sub(r"\A(//!.*\n)(?=#!)", r"\1\n", t))
# --- owner roster ------------------------------------------------------------------
owner = lambda id, root, tags, en, de, families: {"id": id, "root": root, "tags": tags, "label": {"en": en, "de": de}, "dependencies": [], "families": families}
roster = {"schema": "semio.norm.composition-owners/v1", "owners": [
    owner("norm-energy", "🧩️extensions/📒️energy", ["norm", "building-energy"], "Norm Energy", "Norm Energie", ["din18599", "din4108", "din16798"]),
    owner("norm-product-data", "🧩️extensions/📇️product-data", ["norm", "product-data"], "Norm Product Data", "Norm Produktdaten", ["iso16757", "vdi3805"]),
    owner("norm-eurocode", "🧩️extensions/📗️eurocode", ["norm", "eurocodes"], "Norm Eurocode", "Norm Eurocode", ["en1990", "en1991"]),
    owner("norm-eurocode-ground", "🧩️extensions/⛰️eurocode-ground", ["norm", "eurocodes"], "Norm Eurocode Ground and Seismic", "Norm Eurocode Baugrund und Erdbeben", ["en1997", "en1998"]),
    owner("norm-eurocode-structural", "🧩️extensions/📓️eurocode-structural", ["norm", "eurocodes"], "Norm Eurocode Structural", "Norm Eurocode Tragwerk", ["en1992", "en1993", "en1994"]),
    owner("norm-eurocode-materials", "🧩️extensions/📙️eurocode-materials", ["norm", "eurocodes"], "Norm Eurocode Materials", "Norm Eurocode Werkstoffe", ["en1995", "en1996", "en1999"])]}
text = {"type": "string", "minLength": 1}; slug = {"type": "string", "pattern": "^[a-z][a-z0-9]*(-[a-z0-9]+)*$"}
unique = lambda items, least=0: {"type": "array", "minItems": least, "uniqueItems": True, "items": items}
schema = {"$schema": "http://json-schema.org/draft-07/schema#", "$id": "https://json.schemas.assets.semio-tech.com/hub/compositions/norm/composition/schema.json", "type": "object", "additionalProperties": False, "required": ["schema", "owners"], "properties": {"schema": {"const": "semio.norm.composition-owners/v1"}, "owners": {"type": "array", "minItems": 1, "items": {"type": "object", "additionalProperties": False, "required": ["id", "root", "tags", "label", "dependencies", "families"], "properties": {"id": {"type": "string", "pattern": "^norm-[a-z0-9]+(-[a-z0-9]+)*$"}, "root": {"type": "string", "pattern": "^🧩️extensions/[^/]+$"}, "tags": {**unique(slug, 1), "contains": {"const": "norm"}}, "label": {"type": "object", "additionalProperties": False, "required": ["en", "de"], "properties": {"en": text, "de": text}}, "dependencies": unique(slug), "families": unique({"type": "string", "pattern": "^[a-z]+[0-9]+$"}, 1)}}}}}
put(f"{base}/🧩️composition/🔣️.json", json.dumps(roster, ensure_ascii=False, indent=2) + "\n")
put(f"{base}/🧩️composition/🧬️schema/🔣️.json", json.dumps(schema, ensure_ascii=False, indent=2) + "\n")
put(f"{base}/🧪️tests/🧩️composition/🦀️.rs", """//! 🧩️ Every norm plugin declares exactly the families, tags, label and prerequisites the owner roster gives it.

#[test]
fn composition_matches_the_owner_roster() {
    let plugin = crate::plugin().unwrap();
    let roster: serde_json::Value = serde_json::from_str(include_str!("../../🧩️composition/🔣️.json")).unwrap();
    let id = plugin.manifest.plugin_id.as_str();
    let owner = roster["owners"].as_array().unwrap().iter().find(|owner| owner["id"] == id).expect("the roster names this plugin");
    let texts = |key: &str| owner[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(plugin.manifest.tags, texts("tags"));
    assert_eq!(plugin.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.as_str().to_owned()).collect::<Vec<_>>(), texts("dependencies"));
    let declared: std::collections::BTreeSet<_> = plugin.artifact_definitions().definitions().map(|definition| definition.identity().as_str().to_owned()).collect();
    assert_eq!(declared, texts("families").iter().map(|family| format!("s.{id}.{family}")).collect());
}
""")
os.remove(f"{base}/🧪️tests/🧩️composition/🔣️.json")
edit(f"{base}/🧪️tests/🛂️descriptor/🦀️.rs", [('serde_json::json!(["norm"])', 'serde_json::json!(crate::plugin().expect("plugin").manifest.tags)')])

# --- the catch-all plugin goes ------------------------------------------------------
for rel in ("🦀️.rs", f"{RUST}/Cargo.toml", "🧪️tests/🔬️surface", "🧪️tests/🎯️action-args", GATE, f"🖥️app-surface/{SURF}", COMP, "🗃️apps"):
    p = os.path.join(base, rel); shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
shutil.rmtree(os.path.dirname(f"{base}/🖥️app-surface/{SURF}"), ignore_errors=True)
shutil.move(f"{base}/{RUST}", f"{base}/📦️packages/🟦️typescript")

# --- hub workspace -----------------------------------------------------------------
h = os.path.join(tree, "🌎️hub/Cargo.toml"); out = []
for l in read(h).splitlines(True):
    if '"🧩️compositions/📕️norm/📦️packages/🦀️rust"' in l or '"🧩️compositions/📕️norm/🧩️component/📦️packages/🦀️rust"' in l: continue
    for f in ("din4108", "din16798"): l = l.replace(f"📕️norm/🗃️apps/{FOLDER[f]}", f"📕️norm/🧩️extensions/📒️energy/🗃️apps/{FOLDER[f]}").replace(f"semio-hub-norm-{f}", f"semio-hub-norm-energy-{f}")
    for f in ("iso16757", "vdi3805"): l = l.replace(f"📕️norm/🗃️apps/{FOLDER[f]}", f"📕️norm/🧩️extensions/📇️product-data/🗃️apps/{FOLDER[f]}").replace(f"semio-hub-norm-{f}", f"semio-hub-norm-product-data-{f}")
    for f in ("en1997", "en1998"): l = l.replace(f"📗️eurocode/🗃️apps/{FOLDER[f]}", f"⛰️eurocode-ground/🗃️apps/{FOLDER[f]}").replace(f"semio-hub-norm-eurocode-{f}", f"semio-hub-norm-eurocode-ground-{f}")
    out.append(l)
    for member in ("📦️packages/🦀️rust", "🧩️component/📦️packages/🦀️rust"):
        if l.strip() == f'"🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/{member}",':
            out += [l.replace("📗️eurocode", x) for x in ("⛰️eurocode-ground", "📇️product-data")]
put(h, "".join(out))
print("split done")
