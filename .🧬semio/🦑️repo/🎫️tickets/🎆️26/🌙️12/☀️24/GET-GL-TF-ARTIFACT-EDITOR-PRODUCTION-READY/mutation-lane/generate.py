"""🏭️ Writes the leaf files, fixtures and registry rows of the kinds in `kinds.py`. Rerunnable."""
import json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from kinds import KINDS

REPO = pathlib.Path(__file__).resolve()
while not (REPO / "✏️s").is_dir():
    REPO = REPO.parent
SUBSETS = REPO / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets"
ANY = SUBSETS / "♾️any"
MUT = ANY / "🧬️schema/🧬️mutations"
FIX = ANY / "🧪️tests/🧫️fixtures/🧬️mutations"
FIRST = "--rows" in sys.argv

def snake(n): return re.sub(r"(?<!^)(?=[A-Z])", "_", n).lower()
def kebab(n): return snake(n).replace("_", "-")
def camel(n): return n[0].lower() + n[1:]
def scream(n): return snake(n).upper()
def lower_camel(n):
    head, *tail = n.split("_")
    return head + "".join(t.title() for t in tail)

def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text if text.endswith("\n") else text + "\n", encoding="utf-8")

def dump(value): return json.dumps(value, indent=2, ensure_ascii=False)

def payload_name(k): return f"Gltf{k['variant']}Payload"

def rust_leaf(k):
    V, P, m = k["variant"], payload_name(k), snake(k["variant"])
    body = k["body"]
    support = "crate::standards::v2_0::subsets::any::schema::modules::mutation_support"
    model = "semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema"
    everything = body + k.get("inverse_rows", "") + k.get("extra", "") + k.get("previous", "")
    imports = [f"use {model}::diff::*;", f"use {model}::snapshot::*;", f"use {model}::snapshot::GltfSnapshot;", f"use {support}::top_level::rejection_outcome;"]
    imports.append(f"use {support}::top_level::{{{'reject, ' if 'reject(' in body else ''}GltfTopLevelMutationRejection}};")
    if "checked_index" in body: imports.append(f"use {support}::structure_geometry::checked_index;")
    if "patch(" in body or "GltfTopLevelFamily" in body: 
        names = [n for n in ["patch", "GltfTopLevelFamily"] if re.search(rf"\b{n}\b", body)]
        imports.append(f"use {support}::top_level_collections::{{{', '.join(names)}}};")
    if "unit_interval" in body: imports.append(f"use {support}::material_animation::unit_interval;")
    imports += [f"use {support}::{i};" for i in k.get("imports", [])]
    imports += [f"use {u};" for u in k.get("uses", []) + k.get("extra_uses", [])]
    fields = "\n".join(f"    pub {f['name']}: {f['rust']}," for f in k["fields"])
    froms = [f"crate::standards::v2_0::subsets::any::schema::mutations::{x}" for x in k.get("inverse_from", [])]
    own = f"crate::standards::v2_0::subsets::any::schema::mutations::{m}::{V}Mutation"
    bounds = " + ".join(f"From<{x}>" for x in ([] if k.get("no_self_inverse") else [own]) + froms)
    if "inverse_rows" in k:
        rows = k["inverse_rows"]
    else:
        rows = f"    vec![mutation({k['previous']})]"
    cold_bounds = " + ".join([f"From<{V}Mutation>"] + [f"From<{x}>" for x in froms])
    return f'''//! 🧬️ Direct {kebab(V)} mutation owner: payload, validation, typed diff, inverse, and outcomes.
{chr(10).join(imports)}

pub const ID: &str = "s.stdio.gltf.mutation.{kebab(V)}.v1";

{k.get('extra', '')}
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct {P} {{
{fields}
}}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &{P}, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {{
{body}
}}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &{P}, base: &GltfSnapshot) -> Vec<Op>
where
    Op: {bounds},
{{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {{
        return Vec::new();
    }}
{rows}
}}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum {V}Mutation {{
    Apply({P}),
}}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: {P}) -> Op
where
    Op: From<{own}>,
{{
    Op::from({V}Mutation::Apply(payload))
}}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for {V}Mutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<{V}Mutation>,
{{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {{ verb: "{k['variant_verb']}", entity: "{k['entity']}", kind: "{kebab(V)}", record: "{k['record']}" }};

    fn label(&self) -> semio_ui_locale::LocalizedLabel {{
        semio_ui_locale::LocalizedLabel::native("{k['en']}", "{k['de']}")
    }}

    fn target(&self) -> Vec<String> {{
        vec!["{kebab(V)}".to_string()]
    }}
}}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for {V}Mutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + {cold_bounds},
{{
    fn diff(&self, base: &GltfSnapshot) -> protocol::MutationOutcome<GltfDiff> {{
        match self {{
            Self::Apply(payload) => match plan(payload, base) {{
                Ok(diff) => protocol::MutationOutcome::new(diff),
                Err(error) => rejection_outcome(&error.code, &error.path, error.detail),
            }},
        }}
    }}
    fn inverse(&self, base: &GltfSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{
        match self {{
            Self::Apply(payload) => Ok(inverse(payload, base)),
        }}
    }}
}}
//#endregion 🧬️DirectMutation
'''

def schema(k):
    props = {}
    for order, f in enumerate(k["fields"], 1):
        ui = {"widget": f["widget"]} if f["widget"] else {}
        ui["label"] = {"en": f["label"][0], "de": f["label"][1]}
        ui["group"] = f["group"]
        ui["order"] = order * 10
        props[lower_camel(f["name"])] = dict(f["schema"], **{"x-semio-ui": ui})
    V = k["variant"]
    defs = {f"{V}Mutation": {"description": f"The whole wire of {V}Mutation: the editable apply payload (this document's root).", "type": "object", "additionalProperties": False, "required": ["phase", "value"], "properties": {"phase": {"const": "apply"}, "value": {"$ref": "#"}}}}
    defs.update(k.get("defs", {}))
    return {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"https://json.schemas.assets.semio-tech.com/s/stdio/gltf/2.0/any/mutation/{kebab(V)}/schema.json", "title": payload_name(k), "type": "object", "additionalProperties": False, "required": list(props), "properties": props, "$defs": defs}

def typescript(k):
    V, P = k["variant"], payload_name(k)
    used, types = {"gltfWireObject", "gltfWireRequired"}, set()
    for f in k["fields"]:
        for name in re.findall(r"(?:gltfWire\w+|parseGltf\w+)", f["tsp"]):
            used.add(name)
        types.update(re.findall(r"Gltf\w+", f["ts"]))
    used.update(n for n in k.get("ts_imports", []) if not n.startswith("type "))
    types.update(n[5:] for n in k.get("ts_imports", []) if n.startswith("type "))
    extra = k.get("ts_extra", "")
    local = set(re.findall(r"export (?:type|const) (\w+)", extra))
    used -= local
    types -= local
    names = sorted([f"type {t}" for t in types]) + sorted(used)
    fields = "\n".join(f"  {lower_camel(f['name'])}: {f['ts']};" for f in k["fields"])
    readers = ", ".join(f"{lower_camel(f['name'])}: gltfWireRequired({f['tsp']})" for f in k["fields"])
    binary = 'import type {Binary64} from "@semio-tech/framework/value/ieee754";\n' if "Binary64" in fields + extra else ""
    return f'''{binary}/** {k['emoji']} `{kebab(V)}` wire twin: the flat `Apply` payload `{P}` and the phase wire `{V}Mutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import {{ {", ".join(names)} }} from "../../../📸️snapshot/🟦️.ts";
import {{ type GltfApplyPhase, gltfWireApplyPhase }} from "../../../🔺️diff/🟦️.ts";

{extra + chr(10) if extra else ''}export interface {P} {{
{fields}
}}

export type {V}Mutation = GltfApplyPhase<{P}>;

export const parse{P} = gltfWireObject<{P}>({{ {readers} }});
export const parse{V}Mutation = gltfWireApplyPhase(parse{P});
'''

def graphql(k):
    V = k["variant"]
    fields = "\n".join(f"  {lower_camel(f['name'])}: {f['gql']}" for f in k["fields"])
    extra = k.get("gql_extra", "")
    return f"# {kebab(V)} mutation facet.\n{extra + chr(10) if extra else ''}input {payload_name(k)}V1 {{\n{fields}\n}}\ntype Gltf{V}MutationV1 {{ id: ID!, version: Int!, accepted: Boolean!, touchedPaths: [String!]!, rejectionCode: String }}\n"

def proto(k):
    V = k["variant"]
    lines = []
    for i, f in enumerate(k["fields"], 1):
        lines.append(f"  {f['proto']} {f['name']} = {i};")
    extra = k.get("proto_extra", "")
    return f"// {kebab(V)} mutation facet.\nsyntax = \"proto3\";\npackage stdio.gltf.mutation;\n{extra + chr(10) if extra else ''}message {payload_name(k)}V1 {{\n" + "\n".join(lines) + f"\n}}\nmessage Gltf{V}MutationV1 {{ string id = 1; uint32 version = 2; bool accepted = 3; repeated string touched_paths = 4; string rejection_code = 5; }}\n"

def snapshot(document, buffers):
    return {"schema": "stdio.gltf", "document": dict({"asset": {"version": "2.0"}}, **document), "buffers": buffers, "sourceForm": "json"}

for k in KINDS:
    V = k["variant"]
    words = re.findall(r"[A-Z][a-z]*", V)
    k["variant_verb"] = words[0].lower()
    k["entity"] = "-".join(w.lower() for w in words[1:])
    k["record"] = {"Change": "Changed", "Append": "Appended", "Truncate": "Truncated"}[words[0]] + "".join(words[1:])
    if k.get("json_slot"):
        value = {"KHR_materials_unlit": {}}
        k["payload"]["data"]["value"] = value
        k["after"]["materials"][0]["extensions"] = value
        k["diff"]["materials"]["modified"][0]["diff"]["extensions"] = {"state": "present", "value": value}
    leaf = MUT / k["dir"]
    write(leaf / "🦀️.rs", rust_leaf(k))
    write(leaf / "🔣️.json", dump({"schemaVersion": 1, "owner": str(leaf.relative_to(REPO)), "semanticKind": kebab(V), "displayName": k["en"], "emoji": k["emoji"], "aggregateVariant": V, "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": None, "binaryTag": None, "invertibility": "explicit-mutation", "diffParticipation": "detect", "outcomeClasses": ["applied", "no-op", "rejected"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "typescript", "graphql", "protobuf", "json-schema"]}))
    write(leaf / "🧬️schema/🔣️.json", dump(schema(k)))
    write(leaf / "🟦️.ts", typescript(k))
    write(leaf / "🔗️.graphql", graphql(k))
    write(leaf / "🛰️.proto", proto(k))
    write(leaf / "📜️contract/🔣️.json", dump({"id": f"s.stdio.gltf.mutation.{kebab(V)}.v1", "laws": ["typed validation rejection", "direct sparse diff", "exact-base inverse", "apply/replay/undo determinism"], "referencePolicy": "reject"}))
    name = f"{k['dir']}/{k['case']}"
    write(leaf / "🧪️tests" / k["case"] / "🦀️.rs", f'''//! {k['emoji']} `{kebab(V)}` implementation case `{k['case']}`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/{name}/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::{snake(V)}::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {{
    assert_eq!(<{V}Mutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "{kebab(V)}");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("{name}");
}}
''')
    case = FIX / name
    write(case / "🦠️mutation/🔣️.json", dump({"mutation": camel(V), "payload": {"phase": "apply", "value": k["payload"]}}))
    write(case / "🎯️outcome/🔣️.json", dump({"status": "applied"}))
    if k["diff"] != "__COMPUTED__":
        write(case / "🔺️diff/🔣️.json", dump(k["diff"]))
    elif not (case / "🔺️diff/🔣️.json").exists():
        write(case / "🔺️diff/🔣️.json", "{}")
    write(case / "📸️snapshot/⬅️before/🔣️.json", dump(snapshot(k["before"], k.get("before_bytes", []))))
    write(case / "📸️snapshot/➡️after/🔣️.json", dump(snapshot(k["after"], k.get("after_bytes", []))))

#region registries
def edit(path, fn):
    old = path.read_text(encoding="utf-8")
    new = fn(old)
    if new != old:
        path.write_text(new, encoding="utf-8")

def before_last(text, marker, addition, start=0):
    at = text.index(marker, start)
    return text[:at] + addition + text[at:]

def missing(text, needle): return needle not in text

new = KINDS
def aggregate_rust(t):
    rows = [k for k in new if missing(t, f"{snake(k['variant'])}::{k['variant']}Mutation;")]
    if not rows: return t
    uses = "".join(f"pub use crate::standards::v2_0::subsets::any::schema::mutations::{snake(k['variant'])}::{k['variant']}Mutation;\n" for k in rows)
    t = before_last(t, "\n/// 🧬️ The complete glTF", uses)
    end = t.index("\n}\n", t.index("pub enum GltfMutation {"))
    return t[:end] + "".join(f"\n    {k['variant']}({k['variant']}Mutation)," for k in rows) + t[end:]
edit(MUT / "🦀️.rs", aggregate_rust)

def mounted(t):
    rows = [k for k in new if missing(t, f"pub mod {snake(k['variant'])};")]
    add = "".join(f'                        #[path = "../../../../{k["dir"]}/🦀️.rs"]\n                        pub mod {snake(k["variant"])};\n' for k in rows)
    return before_last(t, "                        pub use semio_s_artifact_stdio_gltf_mutations_add_required::standards::v2_0::subsets::any::schema::mutations::remove_used_extension;", add) if rows else t
edit(MUT / "🪪️asset/🧾️change-extras/📦️packages/🦀️rust/🦀️.rs", mounted)

def reexport(t):
    rows = [k for k in new if missing(t, f"schema::mutations::{snake(k['variant'])};")]
    add = "".join(f"                        pub use semio_s_artifact_stdio_gltf_mutations_mut_any::standards::v2_0::subsets::any::schema::mutations::{snake(k['variant'])};\n" for k in rows)
    marker = "                        pub use semio_s_artifact_stdio_gltf_mutations_mut_any::standards::v2_0::subsets::any::schema::mutations::change_material_alpha_mode;"
    return before_last(t, marker, add) if rows else t
edit(MUT / "📦️packages/🦀️rust/🦀️.rs", reexport)
edit(MUT / "🔤️primitive/🔗️bind/📦️packages/🦀️rust/🪞️mirror/🦀️.rs", reexport)

def json_rows(t, rows):
    value = json.loads(t)
    have = {o["properties"]["mutation"]["const"] for o in value["oneOf"]}
    add = [k for k in rows if camel(k["variant"]) not in have]
    for k in add:
        value["oneOf"].append({"type": "object", "additionalProperties": False, "required": ["mutation", "payload"], "properties": {"mutation": {"const": camel(k["variant"])}, "payload": {"$ref": f"https://json.schemas.assets.semio-tech.com/s/stdio/gltf/2.0/any/mutation/{kebab(k['variant'])}/schema.json#/$defs/{k['variant']}Mutation"}}})
    return dump(value) + "\n" if add else t
edit(MUT / "🔣️.json", lambda t: json_rows(t, new))

def aggregate_ts(t):
    rows = [k for k in new if missing(t, f"parse{k['variant']}Mutation,")]
    if not rows: return t
    imports = "".join(f'import {{ parse{k["variant"]}Mutation, type {k["variant"]}Mutation }} from "./{k["dir"]}/🟦️.ts";\n' for k in rows)
    at = t.index("import ", t.index("import ") + 1)
    t = t[:at] + imports + t[at:]
    union = "".join(f'\n  | {{ readonly mutation: "{camel(k["variant"])}"; readonly payload: {k["variant"]}Mutation }}' for k in rows)
    start = t.index("export type GltfMutation")
    end = t.index(";\n\n", t.rindex("  | { readonly mutation:"))
    t = t[:end] + union + t[end:]
    entries = "".join(f"  {camel(k['variant'])}: parse{k['variant']}Mutation,\n" for k in rows)
    return before_last(t, "};\nconst mutations", entries)
edit(MUT / "🟦️.ts", aggregate_ts)

def graphql_rows(t, rows):
    add = [k for k in rows if missing(t, f"# {kebab(k['variant'])}\n")]
    if not add: return t
    at = t.index("enum Gltf")
    t = t[:at] + "".join(f"# {kebab(k['variant'])}\n" for k in add) + t[at:]
    end = t.index("\n}\n", t.index("enum Gltf"))
    return t[:end] + "".join(f"\n  {scream(k['variant'])}" for k in add) + t[end:]
edit(MUT / "🔗️.graphql", lambda t: graphql_rows(t, new))

def proto_rows(t, rows):
    add = [k for k in rows if missing(t, f'import "{k["dir"]}/🛰️.proto";')]
    if not add: return t
    at = t.index("\nmessage ")
    t = t[:at] + "".join(f'import "{k["dir"]}/🛰️.proto";\n' for k in add) + t[at:]
    number = max(int(n) for n in re.findall(r"= (\d+);", t[t.index("oneof mutation"):]))
    end = t.index("\n  }\n}", t.index("oneof mutation"))
    return t[:end] + "".join(f"\n    Gltf{k['variant']}MutationV1 {snake(k['variant'])} = {number + i};" for i, k in enumerate(add, 1)) + t[end:]
edit(MUT / "🛰️.proto", lambda t: proto_rows(t, new))

for subset in {k["subset"] for k in new}:
    rows = [k for k in new if k["subset"] == subset]
    base = SUBSETS / subset / "🧬️schema/🧬️mutations"
    edit(base / "🔣️.json", lambda t: json_rows(t, rows))
    edit(base / "🔗️.graphql", lambda t: graphql_rows(t, rows))
    edit(base / "🛰️.proto", lambda t: proto_rows(t, rows))
    def subset_ts(t):
        add = [k for k in rows if missing(t, f'"{camel(k["variant"])}"')]
        if not add: return t
        names = "".join(f' | "{camel(k["variant"])}"' for k in add)
        t = re.sub(r'(readonly mutation: [^}]*?)( \}>)', lambda m: m.group(1) + names + m.group(2), t, count=1)
        return re.sub(r'(const members: [^\n]*?)\];', lambda m: m.group(1) + "".join(f', "{camel(k["variant"])}"' for k in add) + "];", t, count=1)
    edit(base / "🟦️.ts", subset_ts)
#endregion
print(len(KINDS), "kinds written")
