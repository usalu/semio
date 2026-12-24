"""🪟️ One-shot authoring of the create/delete mutations of glazing panes and gas gaps, with their registrations."""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
A = ROOT / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
M = A / "🧬️schema/🧬️mutations"
DOMAIN = M / "🥂️window-layer"
REL = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer"
T = A / "🧪️tests/🏛️mutate-energy-model-1"

OPTICS = [
    ("thickness_m", "Thickness", "Dicke", "m", 0.006, {"exclusiveMinimum": 0}),
    ("conductivity_w_m_k", "Conductivity", "Wärmeleitfähigkeit", "W/(m·K)", 0.9, {"exclusiveMinimum": 0}),
    ("solar_transmittance", "Solar transmittance", "Solarer Transmissionsgrad", "%", 0.6, {"minimum": 0, "maximum": 1}),
    ("solar_reflectance_front", "Solar reflectance, front", "Solarer Reflexionsgrad vorn", "%", 0.17, {"minimum": 0, "maximum": 1}),
    ("solar_reflectance_back", "Solar reflectance, back", "Solarer Reflexionsgrad hinten", "%", 0.22, {"minimum": 0, "maximum": 1}),
    ("visible_transmittance", "Visible transmittance", "Lichttransmissionsgrad", "%", 0.84, {"minimum": 0, "maximum": 1}),
    ("visible_reflectance_front", "Visible reflectance, front", "Lichtreflexionsgrad vorn", "%", 0.055, {"minimum": 0, "maximum": 1}),
    ("visible_reflectance_back", "Visible reflectance, back", "Lichtreflexionsgrad hinten", "%", 0.078, {"minimum": 0, "maximum": 1}),
    ("infrared_transmittance", "Infrared transmittance", "Infrarot-Transmissionsgrad", "%", 0.0, {"minimum": 0, "maximum": 1}),
    ("infrared_emissivity_front", "Emissivity, front", "Emissionsgrad vorn", "%", 0.84, {"minimum": 0, "maximum": 1}),
    ("infrared_emissivity_back", "Emissivity, back", "Emissionsgrad hinten", "%", 0.1, {"minimum": 0, "maximum": 1}),
]
MATERIALS = {
    "glazing": {"noun": "glazing-material", "Pascal": "GlazingMaterial", "row": "StateGlazingMaterial", "collection": "glazing_materials", "kind": "glazingMaterial", "en": "glazing pane", "de": "Glasscheibe", "create": ("🧊️", "create-glazing"), "delete": ("🫗️", "delete-glazing")},
    "gas": {"noun": "gas-material", "Pascal": "GasMaterial", "row": "StateGasMaterial", "collection": "gas_materials", "kind": "gasMaterial", "en": "gas gap", "de": "Gasfüllung", "create": ("🫧️", "create-gas"), "delete": ("💨️", "delete-gas")},
}
GASES = {"Air": "Luft", "Argon": "Argon", "Krypton": "Krypton", "Xenon": "Xenon"}


def camel(field):
    head, *rest = field.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in rest)


def fields(which):
    out = [("name", "String", "name", "sealed")]
    if which == "glazing":
        out += [(name, "f64", name, "fixed") for name, *_ in OPTICS]
    else:
        out += [("thickness_m", "f64", "thickness_m", "fixed"), ("gas", "crate::model::GasKind", "gas", "sealed-copy")]
    return out


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def dump(value):
    return json.dumps(value, ensure_ascii=False, indent=2) + "\n"


def ui(widget, role, en, de, group, order, **extra):
    return {"widget": widget, "role": role, "label": {"en": en, "de": de}, "group": group, "order": order, **extra}


def schema(which, verb, spec):
    kind = f"{verb}-{spec['noun']}"
    variant = f"{verb.title()}{spec['Pascal']}"
    identifier = {"type": "integer", "minimum": 0, "x-semio-ui": ui("reference" if verb == "delete" else "stepper", "target" if verb == "delete" else "value", "ID", "ID", "identity", 10)}
    if verb == "delete":
        identifier["x-semio-ui"]["ref"] = {"kind": spec["kind"], "domain": "energyModel", "granularity": spec["kind"]}
    properties = {"mutation": {"const": camel(kind.replace("-", "_"))}}
    if verb == "create":
        properties["index"] = {"type": "integer", "minimum": 0, "x-semio-ui": ui("stepper", "value", "Position", "Position", "order", 5)}
    properties["id"] = identifier
    if verb == "create":
        properties["name"] = {"type": "string", "x-semio-ui": ui("text", "value", "Name", "Name", "identity", 15)}
        if which == "glazing":
            for order, (name, en, de, unit, _, bounds) in enumerate(OPTICS):
                extra = {"displayUnit": "%", "displayFactor": 100} if unit == "%" else {"unit": unit}
                properties[camel(name)] = {"type": "number", **bounds, "x-semio-ui": ui("stepper", "value", en, de, "thermal", 20 + order, **extra)}
        else:
            properties["thicknessM"] = {"type": "number", "exclusiveMinimum": 0, "x-semio-ui": ui("stepper", "value", "Thickness", "Dicke", "thermal", 20, unit="m")}
            properties["gas"] = {"enum": list(GASES), "x-semio-ui": ui("select", "value", "Fill gas", "Füllgas", "thermal", 30, options={k: {"en": k, "de": v} for k, v in GASES.items()})}
    title_en = f"{verb.title()} {spec['en']}"
    title_de = f"{spec['de']} {'erstellen' if verb == 'create' else 'löschen'}"
    semantics = {"verb": verb, "entity": spec["noun"], "kind": kind, "record": f"{verb.title()}d{spec['Pascal']}"}
    common = {"row": spec["row"], "branchType": "ModelMaterialState", "branch": "materials", "collection": spec["collection"], "key": "id"}
    out = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "$id": f"https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/{kind}/schema.json",
        "title": variant,
        "type": "object",
        "additionalProperties": False,
        "required": list(properties),
        "properties": properties,
    }
    removal = {"level": "error", "code": "mutation.target-missing", "message": f"The addressed {spec['en']} does not exist."}
    if verb == "create":
        out["x-semio-energy-row-birth"] = {"row": spec["row"], "fields": [{"field": "id", "input": "id", "storage": "fixed"}] + [{"field": f, "input": i, "storage": s} for f, _, i, s in fields(which)], "recreation": "exact"}
        out["x-semio-energy-operation"] = {
            "category": "create-row", **common, "inverse": f"Delete{spec['Pascal']}", "labels": {"en": title_en, "de": title_de}, "semantics": semantics,
            "diagnostics": {
                "invalid": {"level": "fatal", "code": "mutation.invariant", "message": "The authored row violates its declared field bounds."},
                "duplicate": {"level": "fatal", "code": "mutation.duplicate-id", "message": "An object with this identity already exists."},
                "missing": {"level": "error", "code": "mutation.target-missing", "message": "The authored insertion rank is past the end of the collection."},
                "unchanged": {"level": "warning", "code": "mutation.no-op", "message": "The creation makes no change."},
                "reference": {"level": "error", "code": "mutation.target-missing", "message": "The original referenced entity does not exist."},
            },
            "validationBeforeRank": False, "defaultRank": "explicit", "name": "name", "nameValidation": "verbatim", "unique": False,
        }
    else:
        out["x-semio-energy-operation"] = {
            "category": "delete-row", **common, "inverse": f"Create{spec['Pascal']}",
            "restriction": {"row": "StateConstruction", "branch": "materials", "collection": "constructions", "field": "layer_material_ids", "storage": "shared-array", "kind": "references"},
            "labels": {"en": title_en, "de": title_de}, "semantics": semantics,
            "diagnostics": {
                "invalid": {"level": "fatal", "code": "mutation.invariant", "message": "The authored removal violates its declared row invariant."},
                "missing": removal,
                "unchanged": {"level": "warning", "code": "mutation.no-op", "message": "The removal makes no change."},
                "referenced": {"level": "error", "code": "mutation.target-referenced", "message": "The addressed row is still referenced."},
            },
        }
    return out


def rust(which, verb, spec):
    kind = f"{verb}-{spec['noun']}"
    variant = f"{verb.title()}{spec['Pascal']}"
    function = kind.replace("-", "_")
    other = f"{'delete' if verb == 'create' else 'create'}_{spec['noun'].replace('-', '_')}"
    Other = f"{'Delete' if verb == 'create' else 'Create'}{spec['Pascal']}"
    emoji = spec[verb][0]
    collection = spec["collection"]
    record = spec["Pascal"]
    params = [("index", "u32"), ("id", "crate::model::EntityId")] + [(f, t) for f, t, *_ in fields(which)] if verb == "create" else [("id", "crate::model::EntityId")]
    purpose = f"Adds one {spec['en']} at a stated position of the model's list." if verb == "create" else f"Removes one {spec['en']}; refused while a construction still names it as a layer."
    birth_derive = " semio_s_artifact_energy_model_native_derive::EnergyNativeRowBirth," if verb == "create" else ""
    birth_attr = '#[energy_native_birth(schema="🧬️schema/🔣️.json")]\n' if verb == "create" else ""
    struct = "".join(f"    pub {f}: {t},\n" for f, t in params)
    args = ", ".join(f"{f}: {t}" for f, t in params)
    names = ", ".join(f for f, _ in params)
    component = f"""//! {emoji} Energy model mutation — `{variant}`: {purpose}

use semio_framework_value_derive::{{FromValue as FromValueDerive, ToValue as ToValueDerive}};

//#region 🔖️Mutation
/// {emoji} `{kind}` payload. {purpose}
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::NativeReceive,{birth_derive} semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
{birth_attr}#[value(rename_all = "camelCase")]
#[dsl(keyword = "{kind}")]
pub struct {variant} {{
{struct}}}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn {function}<Op: From<{variant}>>({args}) -> Op {{
    {variant} {{ {names} }}.into()
}}
//#endregion 🔖️Mutation
"""
    missing = f'protocol::MutationOutcome::error("mutation.target-missing", format!("{record} {{}} does not exist.", payload.id.0), [payload.id.0.to_string()])'
    if verb == "create":
        values = "".join(f"            {f}: payload.{f}{'.clone()' if t == 'String' else ''},\n" for f, t, *_ in fields(which))
        diff_body = f"""    if base.model.{collection}.iter().any(|item| item.id == payload.id) {{
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("{record} {{}} already exists.", payload.id.0), [payload.id.0.to_string()]);
    }}
    if payload.index as usize > base.model.{collection}.len() {{
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {{}} is past the end of the list of {{}}.", payload.index, base.model.{collection}.len()), [payload.id.0.to_string()]);
    }}
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch {{ {collection}: Rows::inserting(payload.index as usize, crate::model::{record} {{
            id: payload.id,
{values}        }}), ..Default::default() }}))"""
        inverse_body = f"""    if base.model.{collection}.iter().any(|item| item.id == payload.id) || payload.index as usize > base.model.{collection}.len() {{
        return Vec::new();
    }}
    vec![vocabulary::{other}(payload.id)]"""
        label_en = f'&format!("Create {spec["en"]} {{}} at index {{}}", self.id.0, self.index)'
        label_de = f'&format!("{spec["de"]} {{}} an Index {{}} erstellen", self.id.0, self.index)'
    else:
        values = "".join(f"        existing.{f}{'.clone()' if t == 'String' else ''},\n" for f, t, *_ in fields(which))
        diff_body = f"""    if !base.model.{collection}.iter().any(|item| item.id == payload.id) {{
        return {missing};
    }}
    if base.model.constructions.iter().any(|construction| construction.layer_material_ids.contains(&payload.id)) {{
        return protocol::MutationOutcome::error("mutation.target-referenced", format!("{record} {{}} is still a layer of a construction.", payload.id.0), [payload.id.0.to_string()]);
    }}
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch {{ {collection}: Rows::removing(&base.model.{collection}, &payload.id), ..Default::default() }}))"""
        inverse_body = f"""    let Some(index) = base.model.{collection}.iter().position(|item| item.id == payload.id) else {{
        return Vec::new();
    }};
    if base.model.constructions.iter().any(|construction| construction.layer_material_ids.contains(&payload.id)) {{
        return Vec::new();
    }}
    let existing = &base.model.{collection}[index];
    vec![vocabulary::{other}(
        index as u32,
        existing.id,
{values}    )]"""
        label_en = f'&format!("Delete {spec["en"]} {{}}", self.id.0)'
        label_de = f'&format!("{spec["de"]} {{}} löschen", self.id.0)'
    diff = f"""//! 🔺️ Sparse diff builder for `{variant}`, built from the payload and BASE.

use crate::diff::{{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch}};
use crate::diff_patch::{{Rows}};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::{variant}, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {{
{diff_body}
}}
//#endregion 🔖️Diff
"""
    inverse = f"""//! ↩️ Inverse for `{variant}`, always computed from BASE.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::{variant}, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::{variant}> + From<crate::{Other}>,
{{
    Ok((|| {{
{inverse_body}
    }})())
}}
//#endregion 🔖️Inverse
"""
    reference = f"""//! 🧊️ Reference mutation behavior requires its actual concrete cold capabilities.
use super::{variant};
use crate::{{diff::ReferenceEnergyModelDiff as EnergyModelDiff,snapshot::reference::EnergyModelSnapshot}};
impl<Op> protocol::MutationKind<EnergyModelSnapshot, Op> for {variant}
where
    Op: protocol::Mutation<EnergyModelSnapshot, Diff = EnergyModelDiff> + From<{variant}> + From<crate::{Other}>,
{{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {{ verb: "{verb}", entity: "{spec['noun']}", kind: "{kind}", record: "{verb.title()}d{spec['Pascal']}" }};

    fn label(&self) -> semio_ui_locale::LocalizedLabel {{
        semio_ui_locale::LocalizedLabel::native({label_en}, {label_de})
    }}

    fn target(&self) -> Vec<String> {{
        vec![self.id.0.to_string()]
    }}
}}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for {variant}
where
    Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + From<{variant}> + From<crate::{Other}>,
{{
    fn diff(&self, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {{
        super::diff::diff(self, base)
    }}

    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{
        super::inverse::inverse(self, base)
    }}
}}
"""
    return component, diff, inverse, reference


PANE = {f: v for f, _, _, _, v, _ in OPTICS}


def rust_row(which, identifier, name):
    if which == "glazing":
        body = ", ".join(f"{f}: {float(PANE[f])!r}" for f, *_ in OPTICS)
        return f'crate::model::GlazingMaterial {{ id: crate::model::EntityId({identifier}), name: "{name}".into(), {body} }}'
    return f'crate::model::GasMaterial {{ id: crate::model::EntityId({identifier}), name: "{name}".into(), thickness_m: 0.0127, gas: crate::model::GasKind::Argon }}'


def test(which, verb, spec, case):
    applies = case == "✅️applies"
    collection = spec["collection"]
    kind = f"{verb}-{spec['noun']}"
    function = kind.replace("-", "_")
    lines = [f"    model.{collection}.push({rust_row(which, 1, 'FIRST')});", f"    model.{collection}.push({rust_row(which, 2, 'SECOND')});"]
    if verb == "create":
        identifier = 3 if applies else 1
        values = [f"2", f"crate::model::EntityId({identifier})", '"THIRD".to_string()']
        if which == "glazing":
            values += [repr(float(PANE[f])) for f, *_ in OPTICS]
        else:
            values += ["0.0127", "crate::model::GasKind::Argon"]
        call = f"super::{function}({', '.join(values)})"
    else:
        if not applies:
            lines.append('    model.constructions.push(crate::model::Construction { id: crate::model::EntityId(10), name: "STACK".into(), layer_material_ids: vec![crate::model::EntityId(1)] });')
        call = f"super::{function}(crate::model::EntityId({2 if applies else 1}))"
    what = "applies the change" if applies else ("refuses a taken id" if verb == "create" else "refuses while a construction still references it")
    body = "\n".join(lines)
    directory = f"🥂️window-layer/{spec[verb][0]}{spec[verb][1]}/{case}"
    laws = "".join(f"""
#[semio_framework_async_macros::async_test]
async fn {name}() {{
    fixtures::{law}(&case()){wait};
}}
""" for name, law, wait in [("writes_the_committed_vector_when_requested", "write_when_requested", ""), ("forward_reaches_the_committed_after_snapshot", "assert_forward", ""), ("inverse_restores_the_committed_before_snapshot", "assert_inverse", ""), ("committed_documents_are_canonical", "assert_canonical", ""), ("declared_outcome_holds", "assert_outcome", ""), ("produces_the_committed_diff", "assert_diff", ""), ("committed_diff_is_canonical", "assert_diff_canonical", ""), ("committed_diff_alone_carries_before_to_after", "assert_diff_applies", ""), ("semantic_descriptor_and_inverse_are_complete", "assert_semantics", ".await"), ("inverse_and_absorb_laws_hold", "assert_laws", ".await"), ("inverse_diffs_sum_to_the_negative_diff", "assert_inverse_sum", "")])
    return f"""//! 🧪️ `{kind}` fixture — `{case}`: {what}.

use crate::fixtures::{{self, snapshot, zone, Case}};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;

#[allow(unused_mut)]
fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {{
    let mut model = crate::model::Model {{ name: "BESTEST 600".into(), ..crate::model::Model::default() }};
    model.zones.push(zone(1, "ZONE ONE"));
{body}
    (snapshot(model), {call})
}}

fn case() -> Case {{
    Case::load("{kind}", "{directory}", scenario)
}}
{laws}"""


KINDS = []
for which, spec in MATERIALS.items():
    for verb in ("create", "delete"):
        KINDS.append((which, verb, spec))


def author_leaves():
    for index, (which, verb, spec) in enumerate(KINDS):
        emoji, slug = spec[verb]
        directory = DOMAIN / f"{emoji}{slug}"
        kind = f"{verb}-{spec['noun']}"
        component, diff, inverse, reference = rust(which, verb, spec)
        write(directory / "🦀️.rs", component)
        write(directory / "🔺️diff/🦀️.rs", diff)
        write(directory / "↩️inverse/🦀️.rs", inverse)
        write(directory / "🧊️reference/🦀️.rs", reference)
        write(directory / "🧬️schema/🔣️.json", dump(schema(which, verb, spec)))
        write(directory / "🔣️.json", dump({
            "schemaVersion": 1, "owner": f"{REL}/{emoji}{slug}", "semanticKind": kind, "displayName": f"{verb.title()} {spec['en'].title()}", "emoji": emoji, "aggregateVariant": f"{verb.title()}{spec['Pascal']}",
            "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": kind, "binaryTag": TAG + index, "invertibility": "explicit-mutation", "diffParticipation": "detect", "outcomeClasses": ["applied", "rejected"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "json-schema", "text", "binary"],
        }))
        for case in ("✅️applies", "⛔️refuses"):
            write(directory / f"🧪️tests/{case}/🦀️.rs", test(which, verb, spec, case))


def edit(path, anchor, addition, after=True, count=1):
    text = path.read_text(encoding="utf-8")
    assert text.count(anchor) >= 1, (path, anchor)
    text = text.replace(anchor, anchor + addition if after else addition + anchor, count)
    path.write_text(text, encoding="utf-8")


def register():
    mods, uses, variants, mounts = "", "", "", ""
    for which, verb, spec in KINDS:
        emoji, slug = spec[verb]
        function = f"{verb}-{spec['noun']}".replace("-", "_")
        variant = f"{verb.title()}{spec['Pascal']}"
        folder = f"{emoji}{slug}"
        mods += f'''#[path = "."]
pub mod {function} {{
    #[path = "{folder}/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "{folder}/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "{folder}/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "{folder}/↩️inverse/🦀️.rs"]
    pub mod inverse;
}}

'''
        uses += f"pub use {function}::{{{function}, {variant}}};\n"
        variants += f"    {variant}(crate::window_layer_mutations::{variant}),\n"
        mounts += f'''#[path = "."]
mod {function} {{
    pub use crate::window_layer_mutations::{function}::*;
    #[path = "../../🥂️window-layer/{folder}/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🥂️window-layer/{folder}/🧪️tests/✅️applies/🦀️.rs"]
    mod tests_applies;
}}

'''
    root = DOMAIN / "🦀️.rs"
    edit(root, '#[path = "."]\npub mod rename_gas_material {', mods, after=False)
    edit(root, "pub use rename_gas_material::{rename_gas_material, RenameGasMaterial};\n", uses)
    cargo = DOMAIN / "📦️packages/🦀️rust/Cargo.toml"
    edit(cargo, "semio-s-artifact-energy-model-native-mutations = { workspace = true }\n", "semio-s-artifact-energy-model-native-mutations-lifecycle = { workspace = true }\n")
    edit(M / "🦀️.rs", "    ChangePvSystemMounting(crate::pv_system_mutations::ChangePvSystemMounting),\n", variants)
    edit(M / "🧪️tests/🔬️window-layer/🦀️.rs", '#[path = "."]\nmod rename_gas_material {', mounts, after=False)

    fixtures = M / "🧪️tests/🔬️fixtures"
    ids = [f"{verb}-{spec['noun']}" for _, verb, spec in KINDS]
    edit(fixtures / "🗂️directories/🦀️.rs", '    ("rename-gas-material", "🥂️window-layer/🔘️rename-gas"),\n', "".join(f'    ("{verb}-{spec["noun"]}", "🥂️window-layer/{spec[verb][0]}{spec[verb][1]}"),\n' for _, verb, spec in KINDS))
    for kinds in (fixtures / "🏷️kinds/🦀️.rs", T / "🏷️kinds/🦀️.rs"):
        edit(kinds, '    "rename-gas-material",\n', "".join(f'    "{k}",\n' for k in ids))
    corpus = fixtures / "🧵️probe-corpus/🦀️.rs"
    edit(corpus, "rename_gas_material, rename_glazing_material", ", create_glazing_material, delete_glazing_material, create_gas_material, delete_gas_material")
    probes = "".join(
        f"        create_glazing_material(0, crate::model::EntityId(91), \"PROBE PANE\".to_string(), {', '.join(repr(float(PANE[f])) for f, *_ in OPTICS)}),\n"
        if (which, verb) == ("glazing", "create")
        else "        create_gas_material(0, crate::model::EntityId(92), \"PROBE GAP\".to_string(), 0.0127, crate::model::GasKind::Argon),\n"
        if (which, verb) == ("gas", "create")
        else f"        delete_{spec['noun'].replace('-', '_')}(crate::model::EntityId({1 if which == 'glazing' else 2})),\n"
        for which, verb, spec in KINDS
    )
    edit(corpus, '        rename_gas_material(crate::model::EntityId(2), "ARGON GAP 16MM".to_string()),\n', probes)

    union = M / "🔣️.json"
    edit(union, '"$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/rename-gas-material/schema.json"\n    }', "".join(f',\n    {{\n      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/{k}/schema.json"\n    }}' for k in ids))

    proto = M / "🛰️.proto"
    number = max(int(n) for n in re.findall(r"= (\d+);", proto.read_text(encoding="utf-8")))
    oneof, messages, types, unions, ts, ts_names, grammar, records = "", "", "", "", "", [], "", ""
    for index, (which, verb, spec) in enumerate(KINDS):
        kind = f"{verb}-{spec['noun']}"
        variant = f"{verb.title()}{spec['Pascal']}"
        params = ([("index", "u32"), ("id", "u32")] + [(f, t) for f, t, *_ in fields(which)]) if verb == "create" else [("id", "u32")]
        proto_type = {"u32": "uint32", "String": "string", "f64": "double", "crate::model::GasKind": "string"}
        oneof += f"    {variant} {kind.replace('-', '_')} = {number + 1 + index};\n"
        messages += f"message {variant} {{ " + " ".join(f"{proto_type[t]} {f} = {i + 1};" for i, (f, t) in enumerate(params)) + " }\n"
        gql = {"u32": "Int!", "String": "String!", "f64": "Float!", "crate::model::GasKind": "String!"}
        types += f"type {variant} {{\n" + "".join(f"  {camel(f)}: {gql[t]}\n" for f, t in params) + "}\n\n"
        unions += f"  | {variant}\n"
        ts_type = {"u32": "number", "String": "string", "f64": "number", "crate::model::GasKind": '"Air" | "Argon" | "Krypton" | "Xenon"'}
        ts += f"\n/** {spec[verb][0]} `{kind}` payload. */\nexport interface {variant} {{\n  readonly mutation: \"{camel(kind.replace('-', '_'))}\";\n" + "".join(f"  readonly {camel(f)}: {ts_type[t]};\n" for f, t in params) + "}\n"
        ts_names.append(variant)
        token = {"u32": "NUMBER", "String": "TEXT", "f64": "NUMBER", "crate::model::GasKind": "TEXT"}
        grammar += f'{kind} = "{kind}" ' + " ".join(f'"{f.replace("_", "-")}" "=" {token[t]}' for f, t in params) + "\n"
        records += f"record {kind} tag={TAG + index}\nfield payload bytes\n"
    text = proto.read_text(encoding="utf-8")
    last = f"    ChangePvSystemMounting change_pv_system_mounting = "
    start = text.index(last)
    end = text.index("\n", start) + 1
    proto.write_text(text[:end] + oneof + text[end:].rstrip("\n") + "\n" + messages, encoding="utf-8")
    graphql = M / "🔗️.graphql"
    edit(graphql, "  | ChangePvSystemMounting\n", unions)
    edit(graphql, "type DeleteMaterial {\n", types, after=False)
    edit(DOMAIN / "🟦️.ts", "/** 🔘️ `rename-gas-material` payload. */", ts.lstrip("\n") + "\n", after=False)
    aggregate = M / "🟦️.ts"
    edit(aggregate, "RenameGasMaterial, RenameGlazingMaterial", ", " + ", ".join(ts_names))
    edit(aggregate, "  | RenameGasMaterial\n", "".join(f"  | {n}\n" for n in ts_names))
    for path in (A / "🚪️io/📝️text/🧬️mutations/📖️.grammar.semio", A / "🚪️io/📝️text/🧬️mutations/📖️mutations.grammar.semio"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"(?m)^(op = .*)$", lambda m: m.group(1) + " | " + " | ".join(ids), text, count=1)
        path.write_text(text.rstrip("\n") + "\n" + grammar, encoding="utf-8")
    protocol = A / "🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio"
    protocol.write_text(protocol.read_text(encoding="utf-8").rstrip("\n") + "\n" + records, encoding="utf-8")

    oracles = A / "🔮️oracles/🔣️.json"
    document = json.loads(oracles.read_text(encoding="utf-8"))
    catalog, manifest = document["mutationCatalogs"][0], document["mutationManifests"][0]
    at = next(i for i, v in enumerate(catalog["vectors"]) if v["mutationId"] == "rename-gas-material") + 1
    for offset, (which, verb, spec) in enumerate(KINDS):
        kind = f"{verb}-{spec['noun']}"
        folder = f"{spec[verb][0]}{spec[verb][1]}"
        catalog["vectors"].insert(at + offset, {"mutationId": kind, "sourceMutationDirectoryName": folder, "mutationDirectoryName": folder, "scenarios": [{"id": f"{kind}-applies", "directoryName": "✅️applies"}, {"id": f"{kind}-refuses", "directoryName": "⛔️refuses"}]})
        catalog["kinds"].insert(catalog["kinds"].index("rename-gas-material") + 1 + offset, kind)
        row = json.loads(json.dumps(next(m for m in manifest["mutations"] if m["id"] == "rename-gas-material")))
        row["id"] = kind
        row["productionDispatch"].update(operation=kind, variant=f"{verb.title()}{spec['Pascal']}")
        manifest["mutations"].insert([m["id"] for m in manifest["mutations"]].index("rename-gas-material") + 1 + offset, row)
    oracles.write_text(dump(document), encoding="utf-8")

    rows = "".join(f"      | {verb}-{spec['noun']}-{case[1]} | 🥂️window-layer/{spec[verb][0]}{spec[verb][1]} | {case[0]} |\n" for _, verb, spec in KINDS for case in (("✅️applies", "applies"), ("⛔️refuses", "refuses")))
    feature = T / "🥒️.feature"
    text = feature.read_text(encoding="utf-8")
    text = re.sub(r"(?m)^(      \| rename-gas-material-refuses .*\n)", lambda m: m.group(1) + rows, text)
    feature.write_text(text, encoding="utf-8")

    scenarios = T / "📆️schedules-and-layers/🦀️.rs"
    vectors = ""
    for _, verb, spec in KINDS:
        kind = f"{verb}-{spec['noun']}"
        for case, word in (("✅️applies", "applies"), ("⛔️refuses", "refuses")):
            base = f"../../🧫️fixtures/🧬️mutations/🥂️window-layer/{spec[verb][0]}{spec[verb][1]}/{case}"
            vectors += f'''        Vector {{
            id: "{kind}-{word}",
            kind: "{kind}",
            before: include_str!("{base}/📸️snapshot/⬅️before/🔣️.json"),
            mutation: include_str!("{base}/🦠️mutation/🔣️.json"),
            after: include_str!("{base}/📸️snapshot/➡️after/🔣️.json"),
            diff: include_str!("{base}/🔺️diff/🔣️.json"),
            outcome: include_str!("{base}/🎯️outcome/🔣️.json"),
        }},
'''
    text = scenarios.read_text(encoding="utf-8")
    marker = text.index('id: "change-material-roughness-applies"')
    start = text.rindex("        Vector {", 0, marker)
    scenarios.write_text(text[:start] + vectors + text[start:], encoding="utf-8")


def python_oracle():
    path = T / "📆️schedules-and-layers/🧊️glazing-and-materials/🐍️.py"
    roots, functions, vocabulary, inverses = "", "", "", ""
    for which, verb, spec in KINDS:
        kind = f"{verb}-{spec['noun']}"
        function = kind.replace("-", "_")
        collection = spec["collection"]
        for case, word in (("✅️applies", "applies"), ("⛔️refuses", "refuses")):
            roots += f'    "{kind}-{word}": "shared://🧬️mutations/🥂️window-layer/{spec[verb][0]}{spec[verb][1]}/{case}",\n'
        keys = [f for f, *_ in fields(which)]
        if verb == "create":
            row = ", ".join(f'"{f}": payload["{camel(f)}"]' for f in keys)
            functions += f'''def {function}(before, payload):
    """{spec[verb][0]} `{kind}{{index,…}}` — Inserts one {spec["en"]} at a stated position."""
    rows = before["model"]["{collection}"]
    if any(row["id"] == payload["id"] for row in rows):
        return unchanged(before), rejected("mutation.duplicate-id", [str(payload["id"])])
    if payload["index"] > len(rows):
        return unchanged(before), rejected("mutation.target-missing", [str(payload["id"])])
    after = copy.deepcopy(before)
    after["model"]["{collection}"].insert(payload["index"], {{"id": payload["id"], {row}}})
    return after, applied()


def _invert_{function}(before, payload):
    """↩️ Creation is undone by deleting exactly the inserted row."""
    return [("delete-{spec["noun"]}", {{"id": payload["id"]}})]


'''
        else:
            back = ", ".join(f'"{camel(f)}": item["{f}"]' for f in keys)
            functions += f'''def {function}(before, payload):
    """{spec[verb][0]} `{kind}{{id}}` — Removes one {spec["en"]}, refused while a construction names it as a layer."""
    if not any(row["id"] == payload["id"] for row in before["model"]["{collection}"]):
        return unchanged(before), rejected("mutation.target-missing", [str(payload["id"])])
    if any(payload["id"] in row["layer_material_ids"] for row in before["model"]["constructions"]):
        return unchanged(before), rejected("mutation.target-referenced", [str(payload["id"])])
    after = copy.deepcopy(before)
    after["model"]["{collection}"] = [row for row in after["model"]["{collection}"] if row["id"] != payload["id"]]
    return after, applied()


def _invert_{function}(before, payload):
    """↩️ Re-creates the removed row at the index it held."""
    index, item = next((position, row) for position, row in enumerate(before["model"]["{collection}"]) if row["id"] == payload["id"])
    return [("create-{spec["noun"]}", {{"index": index, "id": item["id"], {back}}})]


'''
        vocabulary += f'    "{kind}": {function},\n'
        inverses += f'    "{kind}": _invert_{function},\n'
    edit(path, '    "rename-gas-material-refuses": "shared://🧬️mutations/🥂️window-layer/🔘️rename-gas/⛔️refuses",\n', roots)
    edit(path, "def change_material_roughness(before, payload):", functions, after=False)
    edit(path, '    "rename-gas-material": rename_gas_material,\n', vocabulary)
    edit(path, '    "rename-gas-material": _invert_rename_gas_material,\n', inverses)


TAG = 1 + max(json.loads(p.read_text(encoding="utf-8")).get("binaryTag", 0) for p in M.glob("*/*/🔣️.json"))
assert not (DOMAIN / "🧊️create-glazing").exists(), "already authored"
author_leaves()
register()
python_oracle()
print("authored", len(KINDS), "kinds from tag", TAG)
