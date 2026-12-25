#!/usr/bin/env python3
"""🧬️ Writes the Rust leaves and packages of `mut-any-194`…`216` into the private copy. Run with `python3 -I`."""
import json
import pathlib
import re

ROOT = pathlib.Path.home() / ".frz/features1223"
ANY = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
MUTATIONS = ROOT / ANY / "🧬️schema/🧬️mutations"
DIRS = {d.name.split("️", 1)[-1]: d.name for d in MUTATIONS.iterdir() if d.is_dir() and "️" in d.name}

CRATE = "semio_s_artifact_bim_model_"
SCHEMA_PATH = "standards::v1::subsets::any::schema"
MODEL_DIFF = f"{CRATE}diff::{SCHEMA_PATH}::diff::ModelDiff"
SNAPSHOT = f"{CRATE}snapshot::{SCHEMA_PATH}::snapshot"
VALUES = f"{CRATE}schema::{SCHEMA_PATH}::snapshot::values"
ALGEBRA = f"{CRATE}authored::{SCHEMA_PATH}::diff::algebra"
PATCHES = f"{CRATE}drawing_patches::{SCHEMA_PATH}::diff::patches::drawing"
RULES = f"{CRATE}drawing_rules::{SCHEMA_PATH}::mutations::drawing_rules"
CASCADE = f"{CRATE}diff::{SCHEMA_PATH}::mutations::cascade"
PIN_NUMBERS = 8191
DELETE_ROWS = 4096

DERIVE = "#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[mutation_leaf(contract = ::protocol)]\n"
OPTIONAL = '    #[value(default, skip_serializing_if = "Option::is_none")]\n'

LEAVES = {}


def stem(kind):
    return kind.replace("-", "_")


def pascal(kind):
    return "".join(word.title() for word in kind.split("-"))


def emoji(kind):
    return DIRS[kind][: len(DIRS[kind]) - len(kind)]


def module(number, kind):
    """The path of a leaf module, seen from another crate (`number`) or from the own crate (`None`)."""
    head = "crate" if number is None else f"{CRATE}mut_any_{number}"
    return f"{head}::{SCHEMA_PATH}::mutations::{stem(kind)}"


def payload_type(number, kind):
    return f"{module(number, kind)}::{pascal(kind)}"


def leaf(kind, *, tag, head, fields, label, target, verb, entity, diff, inverse, others=(), extra="", uses=(), diff_uses=(), inverse_uses=(), diff_head=None, inverse_head=None, cascade=False):
    LEAVES[kind] = dict(tag=tag, head=head, fields=fields, label=label, target=target, verb=verb, entity=entity, diff=diff, inverse=inverse, others=others, extra=extra, uses=uses, diff_uses=diff_uses, inverse_uses=inverse_uses, diff_head=diff_head, inverse_head=inverse_head, cascade=cascade)


def bound(kind, spec, trait):
    parts = [f"From<{pascal(kind)}>"] + [f"From<{payload_type(n, k)}>" for n, k in spec["others"]]
    if spec["cascade"]:
        parts.append(f"{CASCADE}::RemovalInverse")
    return f"    Op: {trait} + " + " + ".join(parts) + ",\n"


def mutation_source(kind, spec):
    name = pascal(kind)
    uses = [MODEL_DIFF, f"{SNAPSHOT}::ModelSnapshot", *spec["uses"]]
    body = f"//! {emoji(kind)} `{kind}` payload. {spec['head']}\n\n"
    body += "".join(f"use {path};\n" for path in uses) + "use protocol::{MutationKind, SemanticDescriptor};\n\n"
    body += DERIVE + f"pub struct {name} {{\n"
    for field, kind_of, optional in spec["fields"]:
        body += (OPTIONAL if optional else "") + f"    pub {field}: {kind_of},\n"
    body += "}\n\n" + spec["extra"]
    body += f"impl<Op> MutationKind<ModelSnapshot, Op> for {name}\nwhere\n" + bound(kind, spec, "protocol::Mutation<ModelSnapshot, Diff = ModelDiff>")
    body += "{\n"
    body += f'    const SEMANTICS: SemanticDescriptor = SemanticDescriptor {{ verb: "{spec["verb"]}", entity: "{spec["entity"]}", kind: "{kind}", record: "{name}" }};\n\n'
    body += f"    fn label(&self) -> semio_ui_locale::LocalizedLabel {{\n        semio_ui_locale::LocalizedLabel::native({spec['label'][0]}, {spec['label'][1]})\n    }}\n"
    body += f"    fn target(&self) -> Vec<String> {{\n        {spec['target']}\n    }}\n}}\n\n"
    body += f"impl<Op> protocol::ColdMutationKind<ModelSnapshot, Op> for {name}\nwhere\n" + bound(kind, spec, "protocol::ColdMutation<ModelSnapshot, ReferenceDiff = ModelDiff>")
    body += "{\n    fn diff(&self, base: &ModelSnapshot) -> protocol::MutationOutcome<ModelDiff> {\n"
    body += f"        {module(None, kind)}::diff::diff(self, base)\n    }}\n"
    body += "    fn inverse(&self, base: &ModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {\n"
    body += f"        Ok({module(None, kind)}::inverse::inverse(self, base))\n    }}\n}}\n"
    return body


def diff_source(kind, spec):
    name = pascal(kind)
    uses = [payload_type(None, kind), MODEL_DIFF, f"{SNAPSHOT}::ModelSnapshot", *spec["diff_uses"]]
    body = f"//! 🔺️ Diff of `{kind}`: {spec['diff_head']}\n\n" + "".join(f"use {path};\n" for path in uses) + "use protocol::{MutationOutcome, OutcomeCode};\n\n"
    return body + spec["diff"].strip("\n") + "\n"


def inverse_source(kind, spec):
    name = pascal(kind)
    uses = [payload_type(None, kind), *[payload_type(n, k) for n, k in spec["others"]], f"{SNAPSHOT}::ModelSnapshot", *spec["inverse_uses"]]
    body = f"//! ↩️ Inverse of `{kind}`: {spec['inverse_head']}\n\n" + "".join(f"use {path};\n" for path in uses) + "\n"
    ops = [name] + [pascal(k) for _, k in spec["others"]]
    bounds = [f"From<{op}>" for op in ops] + ([f"{CASCADE}::RemovalInverse"] if spec["cascade"] else [])
    if spec["cascade"]:
        bounds = [f"{CASCADE}::RemovalInverse"]
    body += f"pub fn inverse<Op>(payload: &{name}, base: &ModelSnapshot) -> Vec<Op>\nwhere\n    Op: {' + '.join(bounds)},\n{{\n"
    return body + spec["inverse"].strip("\n") + "\n}\n"


def descriptor(kind, spec):
    return json.dumps(
        {
            "schemaVersion": 1,
            "owner": f"{ANY}/🧬️schema/🧬️mutations/{DIRS[kind]}",
            "semanticKind": kind,
            "displayName": " ".join(word.title() for word in kind.split("-")),
            "emoji": emoji(kind),
            "aggregateVariant": pascal(kind),
            "payloadSchema": "🧬️schema/🔣️.json",
            "textOpcode": None,
            "binaryTag": spec["tag"],
            "invertibility": "explicit-mutation",
            "diffParticipation": "detect",
            "outcomeClasses": ["applied", "no-op", "rejected"],
            "composition": "atomic",
            "requiredLanguageSurfaces": ["rust", "json-schema", "text", "binary"],
        },
        ensure_ascii=False,
        indent=2,
    ) + "\n"


def root_source(kind):
    return f"""//! {emoji(kind)} `{kind}` mutation leaf: mounts the payload and its behavior facets under one module.

//#region 🔖️Leaves
#[path = "🦠️mutation/🦀️.rs"]
mod component;
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
pub use component::*;
//#endregion 🔖️Leaves
"""


# region 📌️ Pins

leaf(
    "pin-elements",
    tag=26000,
    head="Pins elements so that they cannot be moved, reshaped or deleted; a pinned element takes the new reason.",
    fields=[("ids", "Vec<String>", False), ("reason", "String", False)],
    label=('&format!("Pin {} element(s)", self.ids.len())', '&format!("{} Element(e) fixieren", self.ids.len())'),
    target="self.ids.clone()",
    verb="set",
    entity="pins",
    others=[(None, "unpin-elements")],
    diff_head="one created or patched pin per element whose pin really changes.",
    diff_uses=[f"{ALGEBRA}::{{Entry, KeyedDelta}}", f"{PATCHES}::PinPatch", f"{SNAPSHOT}::entities::Pin", f"{CASCADE}::INVERSE_ROWS", "std::collections::BTreeMap"],
    diff="""
/// 📌️ Whether `id` names a record a pin can hold in place: one that a leaf could move, reshape or delete.
pub fn pinnable(base: &ModelSnapshot, id: &str) -> bool {
    macro_rules! any {
        ($($collection:ident),+) => {
            false $(|| base.$collection.contains_key(id))+
        };
    }
    any!(sites, buildings, storeys, grids, walls, curtain_walls, columns, beams, slabs, ceilings, roofs, openings, wall_sweeps, stairs, railings, ramps, components, mep_elements, spaces, foundations, terrains, building_pads, scope_boxes)
}

pub fn diff(payload: &PinElements, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if payload.ids.is_empty() {
        return MutationOutcome::refuse(OutcomeCode::Invariant, "Pinning needs at least one element.", ["ids"]);
    }
    if let Some(id) = payload.ids.iter().find(|id| !pinnable(base, id)) {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("Element \\"{id}\\" does not exist."), [id.clone()]);
    }
    let rows: BTreeMap<_, _> = payload
        .ids
        .iter()
        .filter_map(|id| match base.pins.get(id) {
            Some(pin) if pin.reason == payload.reason => None,
            Some(_) => Some((id.clone(), Entry::Patched(PinPatch { reason: Some(payload.reason.clone()) }))),
            None => Some((id.clone(), Entry::Created(Pin { reason: payload.reason.clone() }))),
        })
        .collect();
    if rows.is_empty() {
        return MutationOutcome::refuse(OutcomeCode::NoOp, "These elements are already pinned for this reason.", ["ids"]);
    }
    if rows.len() > INVERSE_ROWS {
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("One gesture pins at most {INVERSE_ROWS} elements."), ["ids"]);
    }
    let mut diff = ModelDiff::default();
    diff.pins = Some(KeyedDelta(rows));
    MutationOutcome::new(diff)
}
""",
    inverse_head="the newly pinned elements are unpinned and the others get their former reason back.",
    inverse_uses=["std::collections::BTreeMap"],
    inverse="""
    let outcome = crate::standards::v1::subsets::any::schema::mutations::pin_elements::diff::diff(payload, base);
    let Some(delta) = &outcome.diff().pins else {
        return Vec::new();
    };
    let mut fresh = Vec::new();
    let mut former: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for id in delta.0.keys() {
        match base.pins.get(id) {
            Some(pin) => former.entry(pin.reason.as_str()).or_default().push(id.clone()),
            None => fresh.push(id.clone()),
        }
    }
    let mut rows: Vec<Op> = former.into_iter().map(|(reason, ids)| Op::from(PinElements { ids, reason: reason.to_string() })).collect();
    if !fresh.is_empty() {
        rows.push(Op::from(UnpinElements { ids: fresh }));
    }
    rows
""",
)

leaf(
    "unpin-elements",
    tag=26001,
    head="Releases the pins of elements; an element without a pin is left alone.",
    fields=[("ids", "Vec<String>", False)],
    label=('&format!("Unpin {} element(s)", self.ids.len())', '&format!("{} Element(e) lösen", self.ids.len())'),
    target="self.ids.clone()",
    verb="remove",
    entity="pins",
    others=[(None, "pin-elements")],
    diff_head="one deleted pin per pinned element named.",
    diff_uses=[f"{ALGEBRA}::{{Entry, KeyedDelta}}", f"{CASCADE}::INVERSE_ROWS", "std::collections::BTreeMap"],
    diff="""
pub fn diff(payload: &UnpinElements, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    let rows: BTreeMap<_, _> = payload.ids.iter().filter(|id| base.pins.contains_key(*id)).map(|id| (id.clone(), Entry::Deleted)).collect();
    if rows.is_empty() {
        return MutationOutcome::refuse(OutcomeCode::NoOp, "None of these elements is pinned.", ["ids"]);
    }
    if rows.len() > INVERSE_ROWS {
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("One gesture unpins at most {INVERSE_ROWS} elements."), ["ids"]);
    }
    let mut diff = ModelDiff::default();
    diff.pins = Some(KeyedDelta(rows));
    MutationOutcome::new(diff)
}
""",
    inverse_head="the released elements are pinned again, one gesture per former reason.",
    inverse_uses=["std::collections::BTreeMap"],
    inverse="""
    let outcome = crate::standards::v1::subsets::any::schema::mutations::unpin_elements::diff::diff(payload, base);
    let Some(delta) = &outcome.diff().pins else {
        return Vec::new();
    };
    let mut former: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for id in delta.0.keys() {
        if let Some(pin) = base.pins.get(id) {
            former.entry(pin.reason.as_str()).or_default().push(id.clone());
        }
    }
    former.into_iter().map(|(reason, ids)| Op::from(PinElements { ids, reason: reason.to_string() })).collect()
""",
)

# endregion 📌️ Pins

# region 🧱️ Record triples


def create_leaf(kind, *, tag, noun, de, field, record, collection, fault, delete, head, delete_number=None):
    name = pascal(kind)
    leaf(
        kind,
        tag=tag,
        head=head,
        fields=[("id", "String", False), (field, record, False)],
        label=(f'&format!("Create {noun} \\"{{}}\\"", self.id)', f'&format!("{de} \\"{{}}\\" anlegen", self.id)'),
        target="vec![self.id.clone()]",
        verb="create",
        entity=kind[len("create-") :],
        others=[(delete_number, delete)],
        uses=[f"{SNAPSHOT}::entities::{record}"],
        diff_head=f"one created {noun}. The id is free in every collection and the record breaks no rule.",
        diff_uses=[f"{ALGEBRA}::Entry", f"{RULES}::{fault}"],
        diff=f"""
pub fn diff(payload: &{name}, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
    if let Some(noun) = {CRATE}ramp_runs::{SCHEMA_PATH}::mutations::elements::taken(base, &payload.id) {{
        return MutationOutcome::refuse(OutcomeCode::DuplicateId, format!("{{noun}} \\"{{}}\\" already exists.", payload.id), [payload.id.clone()]);
    }}
    if let Some(fault) = {fault}({"base, " if fault in ("spot_fault", "detail_fault") else "base, &payload.id, "}&payload.{field}) {{
        return MutationOutcome::refuse(fault.code, fault.message, ["{field}", fault.field]);
    }}
    MutationOutcome::new(ModelDiff::{collection}(payload.id.clone(), Entry::Created(payload.{field}.clone())))
}}
""",
        inverse_head=f"the concrete `{pascal(delete)}` of the id it created, none when the create is refused.",
        inverse=f"""
    if crate::{SCHEMA_PATH}::mutations::{stem(kind)}::diff::diff(payload, base).diff().{collection}.is_none() {{
        return Vec::new();
    }}
    vec![Op::from({pascal(delete)} {{ id: payload.id.clone() }})]
""",
    )


def cascade_delete_leaf(kind, *, tag, noun, de, collection, head):
    name = pascal(kind)
    leaf(
        kind,
        tag=tag,
        head=head,
        fields=[("id", "String", False)],
        label=(f'&format!("Delete {noun} \\"{{}}\\"", self.id)', f'&format!("{de} \\"{{}}\\" löschen", self.id)'),
        target="vec![self.id.clone()]",
        verb="delete",
        entity=kind[len("delete-") :],
        cascade=True,
        diff_head=f"the {noun} leaves through the shared cascade.",
        diff=f"""
pub fn diff(payload: &{name}, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
    if !base.{collection}.contains_key(&payload.id) {{
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("{noun.capitalize()} \\"{{}}\\" does not exist.", payload.id), [payload.id.clone()]);
    }}
    {CASCADE}::outcome(base, std::slice::from_ref(&payload.id), "{noun.capitalize()}", Some(&payload.id))
}}
""",
        inverse_head="the concrete creates and setters of the shared cascade.",
        inverse=f"""
    {CASCADE}::inverse(base, std::slice::from_ref(&payload.id))
""",
    )


def set_leaf(kind, *, tag, noun, de, record, patch, collection, fields, check, head, uses):
    """A sparse setter of one record: `fields` are (name, type, assigned)."""
    name = pascal(kind)
    patch_fields = ", ".join(f"{f}: self.{f}.clone()" for f, _ in fields)
    from_fields = ", ".join(f"{f}: patch.{f}" for f, _ in fields)
    extra = f"""impl {name} {{
    /// 🩹 The sparse entity patch this payload names: every provided field, restated values included.
    pub fn patch(&self) -> {patch} {{
        {patch} {{ {patch_fields} }}
    }}

    /// 🧩 The payload that provides exactly the fields `patch` names.
    pub fn from_patch(id: String, patch: {patch}) -> Self {{
        Self {{ id, {from_fields} }}
    }}
}}

"""
    leaf(
        kind,
        tag=tag,
        head=head,
        fields=[("id", "String", False)] + [(f, f"Option<{t}>", True) for f, t in fields],
        label=(f'&format!("Change {noun} \\"{{}}\\"", self.id)', f'&format!("{de} \\"{{}}\\" ändern", self.id)'),
        target="vec![self.id.clone()]",
        verb="set",
        entity=kind[len("set-") :],
        extra=extra,
        uses=[f"{PATCHES}::{patch}", *uses],
        diff_head=f"a sparse {noun} patch of exactly the provided fields that differ; the resulting {noun} breaks no create rule.",
        diff_uses=[f"{ALGEBRA}::{{Entry, Patch}}", f"{RULES}::{check}"],
        diff=f"""
pub fn diff(payload: &{name}, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
    let Some(record) = base.{collection}.get(&payload.id) else {{
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("{noun.capitalize()} \\"{{}}\\" does not exist.", payload.id), [payload.id.clone()]);
    }};
    let change = payload.patch().minimal(record);
    if change.is_empty() {{
        return MutationOutcome::refuse(OutcomeCode::NoOp, format!("{noun.capitalize()} \\"{{}}\\" already has these values.", payload.id), [payload.id.clone()]);
    }}
    if let Some(fault) = {check}({"base, " if check in ("spot_fault", "detail_fault") else "base, &payload.id, "}&change.write(record)) {{
        return MutationOutcome::refuse(fault.code, fault.message, [fault.field]);
    }}
    MutationOutcome::new(ModelDiff::{collection}(payload.id.clone(), Entry::Patched(change)))
}}
""",
        inverse_head=f"an absolute `{name}` restoring the base value of exactly the fields the forward really changes.",
        inverse_uses=[f"{ALGEBRA}::Patch"],
        inverse=f"""
    if crate::{SCHEMA_PATH}::mutations::{stem(kind)}::diff::diff(payload, base).diff().{collection}.is_none() {{
        return Vec::new();
    }}
    let Some(record) = base.{collection}.get(&payload.id) else {{
        return Vec::new();
    }};
    vec![Op::from({name}::from_patch(payload.id.clone(), payload.patch().minimal(record).restoring(record)))]
""",
    )


ASSIGNED = f"{ALGEBRA}::Assigned"


def assigned(inner):
    return f"Assigned<Option<{inner}>>"


create_leaf("create-spot", tag=26002, noun="spot", de="Punktbemaßung", field="spot", record="Spot", collection="spots", fault="spot_fault", delete="delete-spot", delete_number=198, head="Places a spot elevation, coordinate or slope on a drawing.")
set_leaf("set-spot", tag=26003, noun="spot", de="Punktbemaßung", record="Spot", patch="SpotPatch", collection="spots", check="spot_fault", head="Sets exactly the provided fields of a spot; its host and kind never change; an assigned null element reads the storey again.", uses=[ASSIGNED, f"{VALUES}::{{Point2, SlopeFormat}}"], fields=[("position", "Point2"), ("element", assigned("String")), ("offset", "Point2"), ("slope_format", "SlopeFormat"), ("style", "String"), ("name", "String")])
cascade_delete_leaf("delete-spot", tag=26004, noun="spot", de="Punktbemaßung", collection="spots", head="Removes a spot.")
create_leaf("create-detail", tag=26005, noun="detail item", de="Detailelement", field="detail", record="DetailItem", collection="details", fault="detail_fault", delete="delete-detail", delete_number=201, head="Draws a detail line, region, insulation, break line, detail component or reference callout.")
set_leaf("set-detail", tag=26006, noun="detail item", de="Detailelement", record="DetailItem", patch="DetailItemPatch", collection="details", check="detail_fault", head="Sets the shape (replaced whole), line style (an assigned null uses the category style) and draw order of a detail item.", uses=[ASSIGNED, f"{VALUES}::DetailShape"], fields=[("shape", "DetailShape"), ("line_style", assigned("String")), ("order", "i32")])
cascade_delete_leaf("delete-detail", tag=26007, noun="detail item", de="Detailelement", collection="details", head="Removes a detail item.")

# endregion 🧱️ Record triples

# region 🧩️ Templates, filters and line styles

create_leaf("create-view-template", tag=26008, noun="view template", de="Ansichtsvorlage", field="view_template", record="ViewTemplate", collection="view_templates", fault="view_template_fault", delete="delete-view-template", head="Adds a view template with the settings it controls.")
set_leaf("set-view-template", tag=26009, noun="view template", de="Ansichtsvorlage", record="ViewTemplate", patch="ViewTemplatePatch", collection="view_templates", check="view_template_fault", head="Sets exactly the provided settings of a view template; an assigned null hands the setting back to the views.", uses=[ASSIGNED, f"{VALUES}::{{DetailLevel, Phase}}"], fields=[("name", "String"), ("scale", assigned("u32")), ("detail", assigned("DetailLevel")), ("phase", assigned("Phase")), ("top", assigned("f64")), ("cut_height", assigned("f64")), ("bottom", assigned("f64"))])
create_leaf("create-view-filter", tag=26011, noun="view filter", de="Ansichtsfilter", field="view_filter", record="ViewFilter", collection="view_filters", fault="view_filter_fault", delete="delete-view-filter", head="Adds a named selection of elements for graphic overrides.")
set_leaf("set-view-filter", tag=26012, noun="view filter", de="Ansichtsfilter", record="ViewFilter", patch="ViewFilterPatch", collection="view_filters", check="view_filter_fault", head="Sets the name, the element classes (replaced whole) and the rules (replaced whole) of a view filter.", uses=[f"{VALUES}::{{ElementClass, ScheduleFilter}}"], fields=[("name", "String"), ("categories", "Vec<ElementClass>"), ("rules", "Vec<ScheduleFilter>")])
create_leaf("create-line-style", tag=26019, noun="line style", de="Linienart", field="line_style", record="LineStyle", collection="line_styles", fault="line_style_fault", delete="delete-line-style", head="Adds a line style: pen, dash pattern and colour.")
set_leaf("set-line-style", tag=26020, noun="line style", de="Linienart", record="LineStyle", patch="LineStylePatch", collection="line_styles", check="line_style_fault", head="Sets exactly the provided fields of a line style; the dash pattern is replaced whole and an assigned null clears the colour.", uses=[ASSIGNED, f"{VALUES}::Rgb"], fields=[("name", "String"), ("weight", "u8"), ("pattern", "Vec<f64>"), ("colour", assigned("Rgb"))])


def owned_delete_leaf(kind, *, tag, noun, de, collection, record, field, create, head, others, diff_head, diff, diff_uses, inverse_head, inverse, inverse_uses=()):
    leaf(
        kind,
        tag=tag,
        head=head,
        fields=[("id", "String", False)],
        label=(f'&format!("Delete {noun} \\"{{}}\\"", self.id)', f'&format!("{de} \\"{{}}\\" löschen", self.id)'),
        target="vec![self.id.clone()]",
        verb="delete",
        entity=kind[len("delete-") :],
        others=[(None, create), *others],
        diff_head=diff_head,
        diff_uses=diff_uses,
        diff=diff,
        inverse_head=inverse_head,
        inverse=inverse,
        inverse_uses=inverse_uses,
    )


def missing(noun, collection):
    return f"""    if !base.{collection}.contains_key(&payload.id) {{
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("{noun} \\"{{}}\\" does not exist.", payload.id), [payload.id.clone()]);
    }}
"""


owned_delete_leaf(
    "delete-view-template",
    tag=26010,
    noun="view template",
    de="Ansichtsvorlage",
    collection="view_templates",
    record="ViewTemplate",
    field="view_template",
    create="create-view-template",
    head="Removes a view template with its override rows; the views that named it keep their own settings.",
    others=[(211, "set-template-category-override"), (212, "set-template-filter-override"), (28, "set-view")],
    diff_head="the template and its override rows leave and every view that named it drops the name.",
    diff_uses=[f"{ALGEBRA}::{{Assigned, Entry, KeyedDelta}}", f"{CRATE}tests_2::{SCHEMA_PATH}::diff::patches::documentation::ViewPatch"],
    diff=f"""
/// 🧾️ The most rows the inverse of one template delete restores.
pub const ROWS: usize = {DELETE_ROWS};

pub fn diff(payload: &DeleteViewTemplate, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
{missing("View template", "view_templates")}    let mut diff = ModelDiff::default();
    diff.view_templates = Some(KeyedDelta::one(payload.id.clone(), Entry::Deleted));
    let categories: std::collections::BTreeMap<_, _> = base.category_overrides.iter().filter(|(_, row)| row.owner == payload.id).map(|(key, _)| (key.clone(), Entry::Deleted)).collect();
    let filters: std::collections::BTreeMap<_, _> = base.filter_overrides.iter().filter(|(_, row)| row.owner == payload.id).map(|(key, _)| (key.clone(), Entry::Deleted)).collect();
    let views: std::collections::BTreeMap<_, _> = base.views.iter().filter(|(_, view)| view.template.as_ref() == Some(&payload.id)).map(|(id, _)| (id.clone(), Entry::Patched(ViewPatch {{ template: Some(Assigned::new(None)), ..Default::default() }}))).collect();
    let rows = 1 + categories.len() + filters.len() + views.len();
    if rows > ROWS {{
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("View template \\"{{}}\\" takes {{rows}} rows where one removal restores at most {{ROWS}}.", payload.id), [payload.id.clone()]);
    }}
    diff.category_overrides = (!categories.is_empty()).then(|| KeyedDelta(categories));
    diff.filter_overrides = (!filters.is_empty()).then(|| KeyedDelta(filters));
    diff.views = (!views.is_empty()).then(|| KeyedDelta(views));
    MutationOutcome::new(diff)
}}
""",
    inverse_head="rows are replayed in reverse, so the template is created first, then its override rows and the views that named it.",
    inverse_uses=[f"{ALGEBRA}::Assigned"],
    inverse=f"""
    let Some(record) = base.view_templates.get(&payload.id) else {{
        return Vec::new();
    }};
    if crate::{SCHEMA_PATH}::mutations::delete_view_template::diff::diff(payload, base).diff().view_templates.is_none() {{
        return Vec::new();
    }}
    let mut rows: Vec<Op> = base
        .views
        .iter()
        .filter(|(_, view)| view.template.as_ref() == Some(&payload.id))
        .map(|(id, _)| Op::from(SetView {{ template: Some(Assigned::new(Some(payload.id.clone()))), ..SetView::from_patch(id.clone(), Default::default()) }}))
        .collect();
    rows.extend(base.category_overrides.values().filter(|row| row.owner == payload.id).map(|row| Op::from(SetTemplateCategoryOverride::restoring_row(row))));
    rows.extend(base.filter_overrides.values().filter(|row| row.owner == payload.id).map(|row| Op::from(SetTemplateFilterOverride::restoring_row(row))));
    rows.push(Op::from(CreateViewTemplate {{ id: payload.id.clone(), view_template: record.clone() }}));
    rows
""",
)

owned_delete_leaf(
    "delete-view-filter",
    tag=26013,
    noun="view filter",
    de="Ansichtsfilter",
    collection="view_filters",
    record="ViewFilter",
    field="view_filter",
    create="create-view-filter",
    head="Removes a view filter with the override rows that use it.",
    others=[(210, "set-view-filter-override"), (212, "set-template-filter-override")],
    diff_head="the filter and its override rows leave.",
    diff_uses=[f"{ALGEBRA}::{{Entry, KeyedDelta}}"],
    diff=f"""
/// 🧾️ The most rows the inverse of one filter delete restores.
pub const ROWS: usize = {DELETE_ROWS};

pub fn diff(payload: &DeleteViewFilter, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
{missing("View filter", "view_filters")}    let filters: std::collections::BTreeMap<_, _> = base.filter_overrides.iter().filter(|(_, row)| row.filter == payload.id).map(|(key, _)| (key.clone(), Entry::Deleted)).collect();
    if 1 + filters.len() > ROWS {{
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("View filter \\"{{}}\\" takes too many override rows where one removal restores at most {{ROWS}}.", payload.id), [payload.id.clone()]);
    }}
    let mut diff = ModelDiff::default();
    diff.view_filters = Some(KeyedDelta::one(payload.id.clone(), Entry::Deleted));
    diff.filter_overrides = (!filters.is_empty()).then(|| KeyedDelta(filters));
    MutationOutcome::new(diff)
}}
""",
    inverse_head="rows are replayed in reverse, so the filter is created first, then its override rows.",
    inverse=f"""
    let Some(record) = base.view_filters.get(&payload.id) else {{
        return Vec::new();
    }};
    if crate::{SCHEMA_PATH}::mutations::delete_view_filter::diff::diff(payload, base).diff().view_filters.is_none() {{
        return Vec::new();
    }}
    let mut rows: Vec<Op> = base
        .filter_overrides
        .values()
        .filter(|row| row.filter == payload.id)
        .map(|row| if base.views.contains_key(&row.owner) {{ Op::from(SetViewFilterOverride::restoring_row(row)) }} else {{ Op::from(SetTemplateFilterOverride::restoring_row(row)) }})
        .collect();
    rows.push(Op::from(CreateViewFilter {{ id: payload.id.clone(), view_filter: record.clone() }}));
    rows
""",
)

owned_delete_leaf(
    "delete-line-style",
    tag=26021,
    noun="line style",
    de="Linienart",
    collection="line_styles",
    record="LineStyle",
    field="line_style",
    create="create-line-style",
    head="Removes a line style that no object style, override row or detail item names.",
    others=[],
    diff_head="one deleted line style, refused while a record still names it.",
    diff_uses=[f"{ALGEBRA}::Entry", f"{RULES}::line_style_user"],
    diff=f"""
pub fn diff(payload: &DeleteLineStyle, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
{missing("Line style", "line_styles")}    if let Some(user) = line_style_user(base, &payload.id) {{
        return MutationOutcome::refuse(OutcomeCode::TargetReferenced, format!("Line style \\"{{}}\\" is still used by {{user}}.", payload.id), [payload.id.clone()]);
    }}
    MutationOutcome::new(ModelDiff::line_styles(payload.id.clone(), Entry::Deleted))
}}
""",
    inverse_head="the concrete `CreateLineStyle` carrying the removed record.",
    inverse=f"""
    if crate::{SCHEMA_PATH}::mutations::delete_line_style::diff::diff(payload, base).diff().line_styles.is_none() {{
        return Vec::new();
    }}
    base.line_styles.get(&payload.id).map(|record| Op::from(CreateLineStyle {{ id: payload.id.clone(), line_style: record.clone() }})).into_iter().collect()
""",
)

# endregion 🧩️ Templates, filters and line styles

# region 🎨️ Override rows

GRAPHIC = [("hidden", "bool"), ("halftone", "bool"), ("line_weight", "u8"), ("line_style", "String"), ("colour", "Rgb"), ("pattern", "String")]


def override_leaf(kind, *, tag, record, patch, collection, fault, owner_field, owner_collection, owner_noun, second_field, second_type, ordered, verb_label):
    name = pascal(kind)
    fields = GRAPHIC + ([("order", "f64")] if ordered else [])
    second_value = f"payload.{second_field}" if second_type != "ViewCategory" else "payload.category"
    record_owner = "view" if record == "ElementOverride" else "owner"
    record_second = second_field
    key_second = "self.category" if second_type == "ViewCategory" else f"&self.{second_field}"
    patch_fields = ", ".join(f"{f}: self.{f}.clone()" for f, _ in fields)
    from_fields = ", ".join(f"{f}: patch.{f}" for f, _ in fields)
    row_fields = ", ".join(f"{f}: differs_assigned(&None, &row.graphic.{f})" for f, _ in GRAPHIC) + (", order: differs_assigned(&None, &row.order)" if ordered else "")
    copy = "" if second_type == "ViewCategory" else ".clone()"
    row_second = f"row.{record_second}" + copy
    second_arg = second_field
    extra = f"""impl {name} {{
    /// 🔑️ The key of the row this payload writes.
    pub fn key(&self) -> String {{
        {record}::key_of(&self.{owner_field}, {key_second})
    }}

    /// 🩹 The sparse row patch this payload names: every provided field, restated values included.
    pub fn patch(&self) -> {patch} {{
        {patch} {{ {patch_fields} }}
    }}

    /// 🧩 The payload that provides exactly the fields `patch` names.
    pub fn from_patch({owner_field}: String, {second_arg}: {second_type}, patch: {patch}) -> Self {{
        Self {{ {owner_field}, {second_arg}, {from_fields} }}
    }}

    /// ♻️ The payload that brings a removed row back: every field it states.
    pub fn restoring_row(row: &{record}) -> Self {{
        Self::from_patch(row.{record_owner}.clone(), {row_second}, {patch} {{ {row_fields} }})
    }}
}}

"""
    value_types = ["Rgb"] + (["ViewCategory"] if second_type == "ViewCategory" else [])
    owner_text = "self.template" if owner_field == "template" else "self.view"
    second_text = "self.category.name()" if second_type == "ViewCategory" else f"self.{second_field}"
    en_owner, de_owner = ("view template", "Ansichtsvorlage") if owner_field == "template" else ("view", "Ansicht")
    en_second, de_second = {"category": ("category", "Kategorie"), "filter": ("filter", "Filter"), "element": ("element", "Element")}[second_field]
    blank_owner = f"{record_owner}: payload.{owner_field}.clone()"
    blank_second = f"{record_second}: payload.{second_field}{copy}"
    blank = f"{record} {{ {blank_owner}, {blank_second}, graphic: Default::default(){', order: None' if ordered else ''} }}"
    leaf(
        kind,
        tag=tag,
        head=f"Assigns graphic fields{' and the order' if ordered else ''} of the {en_second} row of a {en_owner}, each on its own: absent is untouched, an assigned null clears. The first set field creates the row, clearing the last graphic field removes it.",
        fields=[(owner_field, "String", False), (second_field, second_type, False)] + [(f, f"Option<{assigned(t)}>", True) for f, t in fields],
        label=(f'&format!("{verb_label[0]} of {en_second} \\"{{}}\\" in {en_owner} \\"{{}}\\"", {second_text}, {owner_text})', f'&format!("{verb_label[1]} für {de_second} \\"{{}}\\" in {de_owner} \\"{{}}\\"", {second_text}, {owner_text})'),
        target="vec![self.key()]",
        verb="set",
        entity=kind[len("set-") :],
        extra=extra,
        uses=[ASSIGNED, f"{ALGEBRA}::differs_assigned", f"{PATCHES}::{patch}", f"{SNAPSHOT}::entities::{record}", f"{VALUES}::{{{', '.join(value_types)}}}" if len(value_types) > 1 else f"{VALUES}::{value_types[0]}"],
        diff_head="per field: a created row, a patch of the changed fields only, or the removal of a row left without a graphic field.",
        diff_uses=[f"{ALGEBRA}::{{Entry, Patch}}", f"{RULES}::{fault}", f"{SNAPSHOT}::entities::{record}"],
        diff=f"""
/// 🕳️ The row of this payload before it states anything.
pub fn blank(payload: &{name}) -> {record} {{
    {blank}
}}

pub fn diff(payload: &{name}, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
    let key = payload.key();
    if !base.{owner_collection}.contains_key(&payload.{owner_field}) {{
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("{owner_noun} \\"{{}}\\" does not exist.", payload.{owner_field}), ["{owner_field}"]);
    }}
    let row = base.{collection}.get(&key);
    let before = row.cloned().unwrap_or_else(|| blank(payload));
    let change = payload.patch().minimal(&before);
    let next = change.write(&before);
    if let Some(fault) = {fault}(base, &next) {{
        return MutationOutcome::refuse(fault.code, fault.message, [fault.field]);
    }}
    if change.is_empty() || (row.is_none() && next.graphic.is_empty()) {{
        return MutationOutcome::refuse(OutcomeCode::NoOp, format!("Override \\"{{key}}\\" already has these values."), [key]);
    }}
    let entry = match row {{
        None => Entry::Created(next),
        Some(_) if next.graphic.is_empty() => Entry::Deleted,
        Some(_) => Entry::Patched(change),
    }};
    MutationOutcome::new(ModelDiff::{collection}(key, entry))
}}
""",
        inverse_head="the same leaf with the former values of exactly the changed fields; a removed row gets every field it stated back.",
        inverse_uses=[f"{ALGEBRA}::Patch"],
        inverse=f"""
    if crate::{SCHEMA_PATH}::mutations::{stem(kind)}::diff::diff(payload, base).diff().{collection}.is_none() {{
        return Vec::new();
    }}
    let blank = crate::{SCHEMA_PATH}::mutations::{stem(kind)}::diff::blank(payload);
    let row = base.{collection}.get(&payload.key());
    let before = row.unwrap_or(&blank);
    let change = payload.patch().minimal(before);
    let restore = match row {{
        Some(row) if change.write(row).graphic.is_empty() => {name}::restoring_row(row),
        _ => {name}::from_patch(payload.{owner_field}.clone(), payload.{second_field}{copy}, change.restoring(before)),
    }};
    vec![Op::from(restore)]
""",
    )


override_leaf("set-element-override", tag=26014, record="ElementOverride", patch="ElementOverridePatch", collection="element_overrides", fault="element_override_fault", owner_field="view", owner_collection="views", owner_noun="View", second_field="element", second_type="String", ordered=False, verb_label=("Change graphics", "Darstellung ändern"))
override_leaf("set-view-category-override", tag=26015, record="CategoryOverride", patch="CategoryOverridePatch", collection="category_overrides", fault="category_override_fault", owner_field="view", owner_collection="views", owner_noun="View", second_field="category", second_type="ViewCategory", ordered=False, verb_label=("Change graphics", "Darstellung ändern"))
override_leaf("set-view-filter-override", tag=26016, record="FilterOverride", patch="FilterOverridePatch", collection="filter_overrides", fault="filter_override_fault", owner_field="view", owner_collection="views", owner_noun="View", second_field="filter", second_type="String", ordered=True, verb_label=("Change graphics", "Darstellung ändern"))
override_leaf("set-template-category-override", tag=26017, record="CategoryOverride", patch="CategoryOverridePatch", collection="category_overrides", fault="category_override_fault", owner_field="template", owner_collection="view_templates", owner_noun="View template", second_field="category", second_type="ViewCategory", ordered=False, verb_label=("Change graphics", "Darstellung ändern"))
override_leaf("set-template-filter-override", tag=26018, record="FilterOverride", patch="FilterOverridePatch", collection="filter_overrides", fault="filter_override_fault", owner_field="template", owner_collection="view_templates", owner_noun="View template", second_field="filter", second_type="String", ordered=True, verb_label=("Change graphics", "Darstellung ändern"))

# endregion 🎨️ Override rows

# region 🖋️ Object styles

leaf(
    "set-object-style",
    tag=26022,
    head="Sets the graphics of one view category; no style returns to the built-in default.",
    fields=[("category", "ViewCategory", False), ("style", "Option<ObjectStyle>", True)],
    label=('&format!("Change object style \\"{}\\"", self.category.name())', '&format!("Objektstil \\"{}\\" ändern", self.category.name())'),
    target="vec![self.category.name().to_string()]",
    verb="set",
    entity="object-style",
    uses=[f"{SNAPSHOT}::entities::ObjectStyle", f"{VALUES}::ViewCategory"],
    diff_head="a created, patched or removed object style keyed by the category name.",
    diff_uses=[f"{ALGEBRA}::{{differs, differs_assigned, Entry, Patch}}", f"{PATCHES}::ObjectStylePatch", f"{RULES}::object_style_fault"],
    diff="""
pub fn diff(payload: &SetObjectStyle, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    let key = payload.category.name().to_string();
    let entry = match (base.object_styles.get(&key), &payload.style) {
        (None, None) => None,
        (Some(_), None) => Some(Entry::Deleted),
        (row, Some(style)) => {
            if let Some(fault) = object_style_fault(base, &key, style) {
                return MutationOutcome::refuse(fault.code, fault.message, ["style", fault.field]);
            }
            match row {
                None => Some(Entry::Created(style.clone())),
                Some(row) => {
                    let change = ObjectStylePatch { projection_weight: differs(&row.projection_weight, &style.projection_weight), cut_weight: differs(&row.cut_weight, &style.cut_weight), line_style: differs_assigned(&row.line_style, &style.line_style), colour: differs_assigned(&row.colour, &style.colour) };
                    (!change.is_empty()).then(|| Entry::Patched(change))
                }
            }
        }
    };
    match entry {
        Some(entry) => MutationOutcome::new(ModelDiff::object_styles(key, entry)),
        None => MutationOutcome::refuse(OutcomeCode::NoOp, format!("Object style \\"{key}\\" already is this."), [key]),
    }
}
""",
    inverse_head="the former style of the category, none meaning the built-in default.",
    inverse="""
    if crate::standards::v1::subsets::any::schema::mutations::set_object_style::diff::diff(payload, base).diff().object_styles.is_none() {
        return Vec::new();
    }
    vec![Op::from(SetObjectStyle { category: payload.category, style: base.object_styles.get(payload.category.name()).cloned() })]
""",
)

# endregion 🖋️ Object styles

# region 📦️ Packages

SCHEMA_DIR = "../../../.."
LIBRARIES = {
    "diff": f"{SCHEMA_DIR}/🔺️diff",
    "snapshot": f"{SCHEMA_DIR}/📸️snapshot",
    "authored": f"{SCHEMA_DIR}/📏️authored",
    "schema": SCHEMA_DIR,
    "ramp-runs": f"{SCHEMA_DIR}/💡️inferences/🛝️ramp-runs",
    "drawing-rules": "../../../🧰️drawing-rules",
    "drawing-patches": f"{SCHEMA_DIR}/🔺️diff/🩹️patches/🖊️drawing",
    "tests-2": f"{SCHEMA_DIR}/📏️authored/🔗️references/🧪️tests/🔬️unit",
}
CRATES = {
    194: ["pin-elements", "unpin-elements"],
    196: ["create-spot"],
    197: ["set-spot"],
    198: ["delete-spot"],
    199: ["create-detail"],
    200: ["set-detail"],
    201: ["delete-detail"],
    202: ["create-view-template", "delete-view-template"],
    203: ["set-view-template"],
    205: ["create-view-filter", "delete-view-filter"],
    206: ["set-view-filter"],
    208: ["set-element-override"],
    209: ["set-view-category-override"],
    210: ["set-view-filter-override"],
    211: ["set-template-category-override"],
    212: ["set-template-filter-override"],
    213: ["create-line-style", "delete-line-style"],
    214: ["set-line-style"],
    216: ["set-object-style"],
}
HOST = {kind: number for number, kinds in CRATES.items() for kind in kinds}
EXISTING = {28: "set-view"}


def library_path(name):
    if name.startswith("mut-any-"):
        number = int(name.rsplit("-", 1)[1])
        kind = EXISTING.get(number) or CRATES[number][0]
        return f"../../../{DIRS[kind]}"
    return LIBRARIES[name]


def libraries(number):
    text = "".join(mutation_source(k, LEAVES[k]) + diff_source(k, LEAVES[k]) + inverse_source(k, LEAVES[k]) for k in CRATES[number])
    names = {m.replace("_", "-") for m in re.findall(CRATE + r"([a-z_]+?(?:_\d+)?)::", text)}
    return sorted(names)


TEMPLATE = (MUTATIONS / DIRS["set-component-override"] / "📦️packages/🦀️rust/Cargo.toml").read_text()


def manifest(number):
    names = libraries(number)
    lines = []
    for line in TEMPLATE.splitlines():
        if line.startswith("semio-s-artifact-bim-model-"):
            continue
        if line.startswith("name = "):
            line = f'name = "semio-s-artifact-bim-model-mut-any-{number}"'
        if line.startswith("testkit = "):
            head = line.split(', "semio-s-artifact-bim-model-')[0]
            line = head + "".join(f', "semio-s-artifact-bim-model-{n}/testkit"' for n in names) + "]"
        lines.append(line)
    split = lines.index("[features]")
    normal = [f'semio-s-artifact-bim-model-{n} = {{ path = "{library_path(n)}/📦️packages/🦀️rust" }}' for n in names]
    tested = [f'semio-s-artifact-bim-model-{n} = {{ path = "{library_path(n)}/📦️packages/🦀️rust", features = ["testkit"] }}' for n in names]
    head = lines[:split]
    while not head[-1]:
        head.pop()
    tail = lines[split:]
    while not tail[-1]:
        tail.pop()
    return "\n".join(head + normal + [""] + tail + tested) + "\n"


def library_source(number):
    kinds = CRATES[number]
    mounts = "".join(f'                        #[path = "{"../../🦀️.rs" if i == 0 else f"../../../{DIRS[k]}/🦀️.rs"}"]\n                        pub mod {stem(k)};\n' for i, k in enumerate(kinds))
    return f"""//! {emoji(kinds[0])} mut-any-{number} of `semio-s-artifact-bim-model` — a path-preserving carve of the artifact root mounts.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_schema as schema;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod standards {{
    #[path = "."]
    pub mod v1 {{
        #[path = "."]
        pub mod subsets {{
            #[path = "."]
            pub mod any {{
                #[path = "."]
                pub mod schema {{
                    #[path = "."]
                    pub mod mutations {{
{mounts}                    }}
                }}
            }}
        }}
    }}
}}
"""


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def main():
    assert sorted(HOST) == sorted(LEAVES) and len(LEAVES) == 23
    for kind, spec in LEAVES.items():
        folder = MUTATIONS / DIRS[kind]
        write(folder / "🔣️.json", descriptor(kind, spec))
        write(folder / "🦀️.rs", root_source(kind))
        write(folder / "🦠️mutation/🦀️.rs", mutation_source(kind, spec))
        write(folder / "🔺️diff/🦀️.rs", diff_source(kind, spec))
        write(folder / "↩️inverse/🦀️.rs", inverse_source(kind, spec))
    for number, kinds in CRATES.items():
        package = MUTATIONS / DIRS[kinds[0]] / "📦️packages/🦀️rust"
        write(package / "Cargo.toml", manifest(number))
        write(package / "🦀️.rs", library_source(number))
    print(len(LEAVES), "leaves,", len(CRATES), "crates")


if __name__ == "__main__":
    main()

# endregion 📦️ Packages
