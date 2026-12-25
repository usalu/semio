"""🧬️ Scaffolds the mutation crates mut-any-217..239 of schema-design-1223.md in ~/.frz/features1223. Run once: python3 -I schema-mutations-1223-b.py"""
import json
import pathlib
import re

PLUGIN = pathlib.Path.home() / ".frz/features1223/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model"
SUBSET = PLUGIN / "🏅️standards/🔖️1/🪆️subsets/✳️any"
SCHEMA = SUBSET / "🧬️schema"
MUTATIONS = SCHEMA / "🧬️mutations"
OWNER = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
TEMPLATE = (MUTATIONS / "🛼️delete-ramp/📦️packages/🦀️rust/Cargo.toml").read_text(encoding="utf-8")

ROOT = "standards::v1::subsets::any::schema"
SNAPSHOT = f"semio_s_artifact_bim_model_snapshot::{ROOT}::snapshot"
VALUES = f"semio_s_artifact_bim_model_schema::{ROOT}::snapshot::values"
DIFF = f"semio_s_artifact_bim_model_diff::{ROOT}::diff::ModelDiff"
CASCADE = f"semio_s_artifact_bim_model_diff::{ROOT}::mutations::cascade"
PIN = f"semio_s_artifact_bim_model_diff::{ROOT}::mutations::pin_guard"
ALGEBRA = f"semio_s_artifact_bim_model_authored::{ROOT}::diff::algebra"
ELEMENTS = f"semio_s_artifact_bim_model_ramp_runs::{ROOT}::mutations::elements"
DRAWING = f"semio_s_artifact_bim_model_drawing_rules::{ROOT}::mutations::drawing_rules"
SITE = f"semio_s_artifact_bim_model_site_rules::{ROOT}::mutations::site_rules"
DRAWING_PATCH = f"semio_s_artifact_bim_model_drawing_patches::{ROOT}::diff::patches::drawing"
SITE_PATCH = f"semio_s_artifact_bim_model_site_patches::{ROOT}::diff::patches::site"

FOLDERS = {p.name.split("️", 1)[1]: p.name for p in MUTATIONS.iterdir() if p.is_dir() and "️" in p.name}
NUMBERS = {}
for number, name in enumerate([
    "create-scope-box", "set-scope-box", "delete-scope-box", "create-revision-cloud", "set-revision-cloud", "delete-revision-cloud",
    "create-keynote", "set-keynote", "delete-keynote", "set-element-keynote", "create-foundation-type", "set-foundation-type",
    "delete-foundation-type", "create-foundation", "set-foundation", "delete-foundation", "create-terrain", "set-terrain",
    "delete-terrain", "edit-terrain-points", "create-building-pad", "set-building-pad", "delete-building-pad"], start=217):
    NUMBERS[name] = number
TAGS = {name: 26023 + index for index, name in enumerate(NUMBERS)}


def pascal(kind):
    return "".join(part.capitalize() for part in kind.split("-"))


def snake(kind):
    return kind.replace("-", "_")


def mutation(kind):
    return f"semio_s_artifact_bim_model_mut_any_{NUMBERS[kind]}::{ROOT}::mutations::{snake(kind)}::{pascal(kind)}"


def local(kind):
    return f"crate::{ROOT}::mutations::{snake(kind)}"


def package(crate):
    named = {
        "diff": "🔺️diff", "snapshot": "📸️snapshot", "authored": "📏️authored", "ramp-runs": "💡️inferences/🛝️ramp-runs",
        "drawing-patches": "🔺️diff/🩹️patches/🖊️drawing", "site-patches": "🔺️diff/🩹️patches/🏔️site",
        "storey-levels": None, "schema": "",
    }
    if crate == "schema":
        return "../../../../📦️packages/🦀️rust"
    if crate in ("drawing-rules", "site-rules"):
        return f"../../../🧰️{crate}/📦️packages/🦀️rust"
    if crate == "storey-levels":
        manifest = (MUTATIONS / FOLDERS["set-element-option"] / "📦️packages/🦀️rust/Cargo.toml").read_text(encoding="utf-8")
        return re.search(r'semio-s-artifact-bim-model-storey-levels = \{ path = "([^"]+)"', manifest).group(1)
    if crate.startswith("mut:"):
        return f"../../../{FOLDERS[crate[4:]]}/📦️packages/🦀️rust"
    return f"../../../../{named[crate]}/📦️packages/🦀️rust"


def crate_name(crate, numbers):
    if crate.startswith("mut:"):
        return f"semio-s-artifact-bim-model-mut-any-{numbers[crate[4:]]}"
    return f"semio-s-artifact-bim-model-{crate}"


def set_view_number():
    manifest = (MUTATIONS / FOLDERS["set-view"] / "📦️packages/🦀️rust/Cargo.toml").read_text(encoding="utf-8")
    return int(re.search(r'name = "semio-s-artifact-bim-model-mut-any-(\d+)"', manifest).group(1))


SET_VIEW = set_view_number()
ALL_NUMBERS = {**NUMBERS, "set-view": SET_VIEW}


def cargo(kind, deps):
    text = TEMPLATE.replace("semio-s-artifact-bim-model-mut-any-92", f"semio-s-artifact-bim-model-mut-any-{NUMBERS[kind]}")
    base = ["diff", "snapshot"]
    extra = [d for d in deps if d not in base]
    lines = "".join(f'{crate_name(d, ALL_NUMBERS)} = {{ path = "{package(d)}" }}\n' for d in sorted(extra, key=lambda d: crate_name(d, ALL_NUMBERS)))
    dev = "".join(f'{crate_name(d, ALL_NUMBERS)} = {{ path = "{package(d)}", features = ["testkit"] }}\n' for d in sorted(extra, key=lambda d: crate_name(d, ALL_NUMBERS)))
    head, tail = text.split("semio-s-artifact-stdio-contract", 1)
    text = head + lines + "semio-s-artifact-stdio-contract" + tail
    testkit = "".join(f', "{crate_name(d, ALL_NUMBERS)}/testkit"' for d in extra)
    text = text.replace('"semio-s-artifact-bim-model-diff/testkit"]', f'"semio-s-artifact-bim-model-diff/testkit"{testkit}]')
    return text.rstrip("\n") + "\n" + dev


def lib(kind, emoji):
    return f"""//! {emoji} mut-any-{NUMBERS[kind]} of `semio-s-artifact-bim-model` — a path-preserving carve of the artifact root mounts.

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
                        #[path = "../../🦀️.rs"]
                        pub mod {snake(kind)};
                    }}
                }}
            }}
        }}
    }}
}}
"""


def mount(kind, emoji):
    return f"""//! {emoji} `{kind}` mutation leaf: mounts the payload, its behavior facets and its tests under one module.

use {DIFF};
use {SNAPSHOT}::ModelSnapshot;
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


def descriptor(kind, emoji):
    body = {
        "schemaVersion": 1,
        "owner": f"{OWNER}/{FOLDERS[kind]}",
        "semanticKind": kind,
        "displayName": " ".join(part.capitalize() for part in kind.split("-")),
        "emoji": emoji,
        "aggregateVariant": pascal(kind),
        "payloadSchema": "🧬️schema/🔣️.json",
        "textOpcode": None,
        "binaryTag": TAGS[kind],
        "invertibility": "explicit-mutation",
        "diffParticipation": "detect",
        "outcomeClasses": ["applied", "no-op", "rejected"],
        "composition": "atomic",
        "requiredLanguageSurfaces": ["rust", "json-schema", "text", "binary"],
    }
    return json.dumps(body, indent=2, ensure_ascii=False) + "\n"


def payload(spec):
    kind, emoji = spec["kind"], spec["emoji"]
    name = pascal(kind)
    bounds = " + ".join([f"From<{name}>"] + spec["bounds"])
    fields = "".join(f"    {attr}\n    pub {field}: {ty},\n" if attr else f"    pub {field}: {ty},\n" for field, ty, attr in spec["fields"])
    methods = f"\nimpl {name} {{\n{spec['methods']}}}\n" if spec.get("methods") else ""
    uses = "".join(f"use {u};\n" for u in sorted([DIFF, f"{SNAPSHOT}::ModelSnapshot", "protocol::{MutationKind, SemanticDescriptor}"] + spec.get("uses", [])))
    verb, entity = kind.split("-", 1)
    en, de, arg = spec["label"]
    label = f'semio_ui_locale::LocalizedLabel::native(&format!("{en}", {arg}), &format!("{de}", {arg}))'
    return f"""//! {emoji} `{kind}` payload. {spec['doc']}

{uses}
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct {name} {{
{fields}}}
{methods}
impl<Op> MutationKind<ModelSnapshot, Op> for {name}
where
    Op: protocol::Mutation<ModelSnapshot, Diff = ModelDiff> + {bounds},
{{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor {{ verb: "{verb}", entity: "{entity}", kind: "{kind}", record: "{name}" }};

    fn label(&self) -> semio_ui_locale::LocalizedLabel {{
        {label}
    }}
    fn target(&self) -> Vec<String> {{
        vec![self.id.clone()]
    }}
}}

impl<Op> protocol::ColdMutationKind<ModelSnapshot, Op> for {name}
where
    Op: protocol::ColdMutation<ModelSnapshot, ReferenceDiff = ModelDiff> + {bounds},
{{
    fn diff(&self, base: &ModelSnapshot) -> protocol::MutationOutcome<ModelDiff> {{
        {local(kind)}::diff::diff(self, base)
    }}
    fn inverse(&self, base: &ModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{
        Ok({local(kind)}::inverse::inverse(self, base))
    }}
}}
"""


def module(doc, uses, body):
    lines = "".join(f"use {u};\n" for u in sorted(uses))
    return f"//! {doc}\n\n{lines}\n{body}"


def missing(noun, key="payload.id"):
    return f'MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("{noun} \\"{{}}\\" does not exist.", {key}), [{key}.clone()])'


SPECS = []


def add(**spec):
    SPECS.append(spec)


ID = ("id", "String", None)
OPTIONAL = '#[value(default, skip_serializing_if = "Option::is_none")]'
LIST = '#[value(default, skip_serializing_if = "Vec::is_empty")]'


def create(kind, emoji, collection, record, field, rule, rule_takes_id, doc, label, rules_crate, delete_kind, stored=None, extra_uses=()):
    name = pascal(kind)
    rules = DRAWING if rules_crate == "drawing-rules" else SITE
    args = "base, &payload.id, " if rule_takes_id else "base, "
    value = stored or f"payload.{field}.clone()"
    bind = f"    let {field} = {value};\n" if stored else ""
    subject = f"&{field}" if stored else f"&payload.{field}"
    created = field if stored else f"payload.{field}.clone()"
    diff = module(f"🔺️ Diff constructor for `{name}`: one created entry. The id is free in every collection and the record keeps the rules of `{rule}`.",
                  [f"{local(kind)}::{name}", f"{ALGEBRA}::Entry", DIFF, f"{SNAPSHOT}::ModelSnapshot", f"{ELEMENTS}::taken", f"{rules}::{rule}", "protocol::{MutationOutcome, OutcomeCode}", *extra_uses],
                  f"""pub fn diff(payload: &{name}, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
    if let Some(noun) = taken(base, &payload.id) {{
        return MutationOutcome::refuse(OutcomeCode::DuplicateId, format!("{{noun}} \\"{{}}\\" already exists.", payload.id), [payload.id.clone()]);
    }}
{bind}    if let Some(fault) = {rule}({args}{subject}) {{
        return MutationOutcome::refuse(fault.code, fault.message, ["{field}".to_string(), fault.field.to_string()]);
    }}
    MutationOutcome::new(ModelDiff::{collection}(payload.id.clone(), Entry::Created({created})))
}}
""")
    delete = f"{mutation(delete_kind)}"
    inverse = module(f"↩️ Inverse of `{name}`: the concrete `{pascal(delete_kind)}` of the created id.",
                     [f"{local(kind)}::{name}", delete, f"{SNAPSHOT}::ModelSnapshot"],
                     f"""pub fn inverse<Op>(payload: &{name}, _base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<{pascal(delete_kind)}>,
{{
    vec![Op::from({pascal(delete_kind)} {{ id: payload.id.clone() }})]
}}
""")
    add(kind=kind, emoji=emoji, doc=doc, fields=[ID, (field, record, None)], label=label, bounds=[f"From<{delete}>"], uses=[f"{SNAPSHOT}::entities::{record}"],
        diff=diff, inverse=inverse, deps=["authored", "ramp-runs", rules_crate, f"mut:{delete_kind}", *( ["schema"] if any(VALUES in u for u in extra_uses) else [])])


def setter(kind, emoji, collection, noun, patch, patch_path, fields, doc, label, rules_crate, rule, rule_takes_id, value_types=(), pinned=False, normalise=None, extra_diff="", extra_uses=()):
    name = pascal(kind)
    assigned = [f for f, t in fields if t.startswith("Assigned<")]
    declared = [ID] + [(f, f"Option<{t}>", OPTIONAL) for f, t in fields]
    taking = ", ".join(f"{f}: self.{f}.clone()" for f, _ in fields)
    giving = ", ".join(f"{f}: patch.{f}" for f, _ in fields)
    methods = f"""    /// 🩹 The sparse entity patch this payload names: every provided field, restated values included.
    pub fn patch(&self) -> {patch} {{
        {patch} {{ {taking} }}
    }}

    /// 🧩 The payload that provides exactly the fields `patch` names.
    pub fn from_patch(id: String, patch: {patch}) -> Self {{
        Self {{ id, {giving} }}
    }}
"""
    uses = [f"{patch_path}::{patch}"]
    if assigned:
        uses.append(f"{ALGEBRA}::Assigned")
    if value_types:
        uses.append(f"{VALUES}::{{{', '.join(value_types)}}}" if len(value_types) > 1 else f"{VALUES}::{value_types[0]}")
    rules = DRAWING if rules_crate == "drawing-rules" else SITE
    args = "base, &payload.id, " if rule_takes_id else "base, "
    provided = f"payload.patch()"
    if normalise:
        provided = "provided"
    ok = f'MutationOutcome::new(ModelDiff::{collection}(payload.id.clone(), Entry::Patched(change)))'
    if pinned:
        ok = f'guarded(base, ModelDiff::{collection}(payload.id.clone(), Entry::Patched(change)), MutationOutcome::new)'
    diff_uses = [f"{local(kind)}::{name}", f"{ALGEBRA}::{{Entry, Patch}}", DIFF, f"{SNAPSHOT}::ModelSnapshot", f"{rules}::{rule}", "protocol::{MutationOutcome, OutcomeCode}", *extra_uses]
    if pinned:
        diff_uses.append(f"{PIN}::guarded")
    diff = module(f"🔺️ Diff constructor for `{name}`: a sparse patch of exactly the provided fields that differ. The record that results keeps the rules of `{rule}`; providing only equal values, or no field, is a no-op.",
                  diff_uses,
                  f"""pub fn diff(payload: &{name}, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
    let Some(record) = base.{collection}.get(&payload.id) else {{
        return {missing(noun)};
    }};
{normalise or ''}    let change = {provided}.minimal(record);
    if change.is_empty() {{
        return MutationOutcome::refuse(OutcomeCode::NoOp, format!("{noun} \\"{{}}\\" already has these values.", payload.id), [payload.id.clone()]);
    }}
    if let Some(fault) = {rule}({args}&change.write(record)) {{
        return MutationOutcome::refuse(fault.code, fault.message, [fault.field.to_string()]);
    }}
{extra_diff}    {ok}
}}
""")
    inverse = module(f"↩️ Inverse of `{name}`: an absolute `{name}` restoring the base value of exactly the fields the forward really changes, none when the record is absent or nothing changes.",
                     [f"{local(kind)}::{name}", f"{ALGEBRA}::Patch", f"{SNAPSHOT}::ModelSnapshot"],
                     f"""pub fn inverse<Op>(payload: &{name}, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<{name}>,
{{
    let Some(record) = base.{collection}.get(&payload.id) else {{
        return Vec::new();
    }};
    let restore = payload.patch().minimal(record).restoring(record);
    if restore.is_empty() {{
        return Vec::new();
    }}
    vec![Op::from({name}::from_patch(payload.id.clone(), restore))]
}}
""")
    add(kind=kind, emoji=emoji, doc=doc, fields=declared, methods=methods, label=label, bounds=[], uses=uses, diff=diff, inverse=inverse,
        deps=["authored", rules_crate, rules_crate.replace("rules", "patches"), *(["schema"] if value_types else [])])


def cascading(kind, emoji, collection, noun, doc, label):
    name = pascal(kind)
    diff = module(f"🔺️ Diff constructor for `{name}`: the record leaves in one sparse diff together with everything the shared cascade takes with it; a pinned record refuses.",
                  [f"{local(kind)}::{name}", DIFF, f"{SNAPSHOT}::ModelSnapshot", f"{CASCADE}::outcome", "protocol::{MutationOutcome, OutcomeCode}"],
                  f"""pub fn diff(payload: &{name}, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {{
    if !base.{collection}.contains_key(&payload.id) {{
        return {missing(noun)};
    }}
    outcome(base, std::slice::from_ref(&payload.id), "{noun}", Some(&payload.id))
}}
""")
    inverse = module(f"↩️ Inverse of `{name}`: the concrete creates and setters of every removed record, in the order the shared cascade states them.",
                     [f"{local(kind)}::{name}", f"{SNAPSHOT}::ModelSnapshot", f"{CASCADE}::{{inverse as restoring, RemovalInverse}}"],
                     f"""pub fn inverse<Op: RemovalInverse>(payload: &{name}, base: &ModelSnapshot) -> Vec<Op> {{
    if !base.{collection}.contains_key(&payload.id) {{
        return Vec::new();
    }}
    restoring(base, std::slice::from_ref(&payload.id))
}}
""")
    add(kind=kind, emoji=emoji, doc=doc, fields=[ID], label=label, bounds=[f"{CASCADE}::RemovalInverse"], uses=[], diff=diff, inverse=inverse, deps=[])


def quoted(en, de):
    return (en + ' \\"{}\\"', de[0] + ' \\"{}\\" ' + de[1], "self.id")


create("create-scope-box", "📦️", "scope_boxes", "ScopeBox", "scope_box", "scope_box_fault", True,
       "Brings a named box of a building that views can take their crop from.",
       ('Create scope box \\"{}\\"', 'Bereichsrahmen \\"{}\\" anlegen', "self.scope_box.name"), "drawing-rules", "delete-scope-box")

setter("set-scope-box", "🗳️", "scope_boxes", "Scope box", "ScopeBoxPatch", DRAWING_PATCH,
       [("building", "String"), ("name", "String"), ("origin", "Point2"), ("rotation", "f64"), ("width", "f64"), ("depth", "f64"), ("bottom", "f64"), ("top", "f64")],
       "Sets exactly the provided fields of a scope box; every view that names it follows by inference.",
       quoted("Change scope box", ("Bereichsrahmen", "ändern")), "drawing-rules", "scope_box_fault", True, value_types=("Point2",), pinned=True,
       extra_diff="""    if let Some(view) = change.building.as_ref().and_then(|building| base.views.iter().find(|(_, view)| view.scope_box.as_deref() == Some(payload.id.as_str()) && view.building != *building)) {
        return MutationOutcome::refuse(OutcomeCode::TargetReferenced, format!("Scope box \\"{}\\" is still used by view \\"{}\\".", payload.id, view.0), [payload.id.clone()]);
    }
""")

name = "DeleteScopeBox"
add(kind="delete-scope-box", emoji="🧰️", doc="Removes a scope box and clears it from the views that name it.", fields=[ID],
    label=quoted("Delete scope box", ("Bereichsrahmen", "löschen")),
    bounds=[f"From<{mutation('create-scope-box').replace(mutation('create-scope-box'), f'semio_s_artifact_bim_model_mut_any_{SET_VIEW}::{ROOT}::mutations::set_view::SetView')}>", f"{CASCADE}::RemovalInverse"],
    uses=[],
    diff=module("🔺️ Diff constructor for `DeleteScopeBox`: the box leaves and every view that names it drops the reference; a pinned box refuses.",
                [f"{local('delete-scope-box')}::DeleteScopeBox", f"{ALGEBRA}::{{Assigned, Entry, KeyedDelta}}", DIFF, f"{SNAPSHOT}::ModelSnapshot", f"{PIN}::guarded",
                 f"semio_s_artifact_bim_model_tests_2::{ROOT}::diff::patches::documentation::ViewPatch", "protocol::{MutationOutcome, OutcomeCode}"],
                """/// 🧾️ The most inverse rows the deletion of a scope box yields: the declared bound of its payload schema.
pub const INVERSE_ROWS: usize = 4096;

/// 👓️ The ids of the views that take their crop from the scope box `id`, in id order.
pub fn users(base: &ModelSnapshot, id: &str) -> Vec<String> {
    base.views.iter().filter(|(_, view)| view.scope_box.as_deref() == Some(id)).map(|(view, _)| view.clone()).collect()
}

pub fn diff(payload: &DeleteScopeBox, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if !base.scope_boxes.contains_key(&payload.id) {
        return """ + missing("Scope box") + """;
    }
    let users = users(base, &payload.id);
    if users.len() >= INVERSE_ROWS {
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("Scope box \\"{}\\" is used by more views than one removal restores.", payload.id), [payload.id.clone()]);
    }
    let mut removal = ModelDiff::scope_boxes(payload.id.clone(), Entry::Deleted);
    if !users.is_empty() {
        removal.views = Some(KeyedDelta(users.into_iter().map(|view| (view, Entry::Patched(ViewPatch { scope_box: Some(Assigned::new(None)), ..Default::default() }))).collect()));
    }
    guarded(base, removal, MutationOutcome::new)
}
"""),
    inverse=module("↩️ Inverse of `DeleteScopeBox`: one `SetView` per view that named the box and the create of the box last, so the store, which replays the vector reversed, recreates the box first.",
                   [f"{local('delete-scope-box')}::DeleteScopeBox", f"{local('delete-scope-box')}::diff::{{users, INVERSE_ROWS}}", f"{ALGEBRA}::Assigned", f"{SNAPSHOT}::ModelSnapshot",
                    f"{CASCADE}::{{Removal, RemovalInverse}}", f"semio_s_artifact_bim_model_tests_2::{ROOT}::diff::patches::documentation::ViewPatch",
                    f"semio_s_artifact_bim_model_mut_any_{SET_VIEW}::{ROOT}::mutations::set_view::SetView"],
                   """pub fn inverse<Op>(payload: &DeleteScopeBox, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<SetView> + RemovalInverse,
{
    let users = users(base, &payload.id);
    if !base.scope_boxes.contains_key(&payload.id) || base.pins.contains_key(&payload.id) || users.len() >= INVERSE_ROWS {
        return Vec::new();
    }
    let restore = ViewPatch { scope_box: Some(Assigned::new(Some(payload.id.clone()))), ..Default::default() };
    let mut rows: Vec<Op> = users.into_iter().map(|view| Op::from(SetView::from_patch(view, restore.clone()))).collect();
    rows.extend(Removal { scope_boxes: [payload.id.clone()].into(), ..Default::default() }.inverse::<Op>(base));
    rows
}
"""),
    deps=["authored", "tests-2", "mut:set-view"])

create("create-revision-cloud", "☁️", "revision_clouds", "RevisionCloud", "revision_cloud", "cloud_fault", False,
       "Draws a revision cloud on a view or a sheet for one sheet revision.",
       ('Create revision cloud \\"{}\\"', 'Revisionswolke \\"{}\\" anlegen', "self.id"), "drawing-rules", "delete-revision-cloud")

setter("set-revision-cloud", "🌩️", "revision_clouds", "Revision cloud", "RevisionCloudPatch", DRAWING_PATCH,
       [("on", "CloudHost"), ("revision", "String"), ("boundary", "Vec<Point2>"), ("arc", "f64"), ("name", "String")],
       "Sets exactly the provided fields of a revision cloud; its outline is replaced whole.",
       quoted("Change revision cloud", ("Revisionswolke", "ändern")), "drawing-rules", "cloud_fault", False, value_types=("CloudHost", "Point2"))

cascading("delete-revision-cloud", "🌤️", "revision_clouds", "Revision cloud", "Removes a revision cloud.", quoted("Delete revision cloud", ("Revisionswolke", "löschen")))

create("create-keynote", "🔑️", "keynotes", "Keynote", "keynote", "keynote_fault", True,
       "Brings a new keynote, alone or below a parent keynote.",
       ('Create keynote \\"{}\\"', 'Schlüsselnotiz \\"{}\\" anlegen', "self.keynote.code"), "drawing-rules", "delete-keynote")

setter("set-keynote", "🗝️", "keynotes", "Keynote", "KeynotePatch", DRAWING_PATCH,
       [("code", "String"), ("text", "String"), ("parent", "Assigned<Option<String>>")],
       "Sets exactly the provided fields of a keynote; an assigned null parent makes it a root keynote.",
       quoted("Change keynote", ("Schlüsselnotiz", "ändern")), "drawing-rules", "keynote_fault", True)

name = "DeleteKeynote"
add(kind="delete-keynote", emoji="⛔️", doc="Removes a keynote without children together with the assignments that name it.", fields=[ID],
    label=quoted("Delete keynote", ("Schlüsselnotiz", "löschen")),
    bounds=[f"From<{mutation('set-element-keynote')}>", f"{CASCADE}::RemovalInverse"], uses=[],
    diff=module("🔺️ Diff constructor for `DeleteKeynote`: the keynote and every assignment naming it leave; refused while another keynote is below it.",
                [f"{local('delete-keynote')}::DeleteKeynote", f"{ALGEBRA}::{{Entry, KeyedDelta}}", DIFF, f"{SNAPSHOT}::ModelSnapshot", f"{DRAWING}::has_child_keynotes", "protocol::{MutationOutcome, OutcomeCode}"],
                """/// 🧾️ The most inverse rows the deletion of a keynote yields: the declared bound of its payload schema.
pub const INVERSE_ROWS: usize = 4096;

/// 🏷️ The ids of the records the keynote `id` is assigned to, in id order.
pub fn holders(base: &ModelSnapshot, id: &str) -> Vec<String> {
    base.keynote_assignments.iter().filter(|(_, row)| row.target == id).map(|(holder, _)| holder.clone()).collect()
}

pub fn diff(payload: &DeleteKeynote, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if !base.keynotes.contains_key(&payload.id) {
        return """ + missing("Keynote") + """;
    }
    if has_child_keynotes(base, &payload.id) {
        return MutationOutcome::refuse(OutcomeCode::TargetReferenced, format!("Keynote \\"{}\\" still has keynotes below it.", payload.id), [payload.id.clone()]);
    }
    let holders = holders(base, &payload.id);
    if holders.len() >= INVERSE_ROWS {
        return MutationOutcome::refuse(OutcomeCode::InverseRefused, format!("Keynote \\"{}\\" is assigned more often than one removal restores.", payload.id), [payload.id.clone()]);
    }
    let mut removal = ModelDiff::keynotes(payload.id.clone(), Entry::Deleted);
    if !holders.is_empty() {
        removal.keynote_assignments = Some(KeyedDelta(holders.into_iter().map(|holder| (holder, Entry::Deleted)).collect()));
    }
    MutationOutcome::new(removal)
}
"""),
    inverse=module("↩️ Inverse of `DeleteKeynote`: one assignment per former holder and the create of the keynote last, so the store, which replays the vector reversed, recreates the keynote first.",
                   [f"{local('delete-keynote')}::DeleteKeynote", f"{local('delete-keynote')}::diff::{{holders, INVERSE_ROWS}}", f"{SNAPSHOT}::ModelSnapshot", f"{CASCADE}::RemovalInverse",
                    f"{DRAWING}::has_child_keynotes", mutation("set-element-keynote")],
                   """pub fn inverse<Op>(payload: &DeleteKeynote, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<SetElementKeynote> + RemovalInverse,
{
    let holders = holders(base, &payload.id);
    if !base.keynotes.contains_key(&payload.id) || has_child_keynotes(base, &payload.id) || holders.len() >= INVERSE_ROWS {
        return Vec::new();
    }
    let mut rows: Vec<Op> = holders.into_iter().map(|id| Op::from(SetElementKeynote { id, keynote: Some(payload.id.clone()) })).collect();
    rows.extend(Op::library_inverse(base, &payload.id));
    rows
}
"""),
    deps=["authored", "drawing-rules", "mut:set-element-keynote"])

name = "SetElementKeynote"
add(kind="set-element-keynote", emoji="🏷️", doc="Assigns a keynote to an element, a type or a material; null takes the assignment away.",
    fields=[ID, ("keynote", "Option<String>", None)], label=quoted("Set keynote of", ("Schlüsselnotiz von", "setzen")), bounds=[], uses=[],
    diff=module("🔺️ Diff constructor for `SetElementKeynote`: the assignment of one holder is created, patched or deleted.",
                [f"{local('set-element-keynote')}::SetElementKeynote", f"{ALGEBRA}::Entry", DIFF, f"{SNAPSHOT}::{{ElementMembership, ModelSnapshot}}", f"{ELEMENTS}::holds_data",
                 f"semio_s_artifact_bim_model_storey_levels::{ROOT}::diff::patches::hand_written::ElementMembershipPatch", "protocol::{MutationOutcome, OutcomeCode}"],
                """pub fn diff(payload: &SetElementKeynote, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if !(holds_data(base, &payload.id) || base.materials.contains_key(&payload.id)) {
        return """ + missing("Element, type or material") + """;
    }
    if let Some(keynote) = payload.keynote.as_ref().filter(|keynote| !base.keynotes.contains_key(*keynote)) {
        return """ + missing("Keynote", "keynote") + """;
    }
    let former = base.keynote_assignments.get(&payload.id);
    if former.map(|row| &row.target) == payload.keynote.as_ref() {
        return MutationOutcome::refuse(OutcomeCode::NoOp, format!("\\"{}\\" already has this keynote.", payload.id), [payload.id.clone()]);
    }
    let entry = match (&payload.keynote, former) {
        (None, _) => Entry::Deleted,
        (Some(target), None) => Entry::Created(ElementMembership { target: target.clone() }),
        (Some(target), Some(_)) => Entry::Patched(ElementMembershipPatch { target: Some(target.clone()) }),
    };
    MutationOutcome::new(ModelDiff::keynote_assignments(payload.id.clone(), entry))
}
"""),
    inverse=module("↩️ Inverse of `SetElementKeynote`: the same holder with its former keynote.",
                   [f"{local('set-element-keynote')}::SetElementKeynote", f"{SNAPSHOT}::ModelSnapshot"],
                   """pub fn inverse<Op>(payload: &SetElementKeynote, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<SetElementKeynote>,
{
    let former = base.keynote_assignments.get(&payload.id).map(|row| row.target.clone());
    if former == payload.keynote {
        return Vec::new();
    }
    vec![Op::from(SetElementKeynote { id: payload.id.clone(), keynote: former })]
}
"""),
    deps=["authored", "ramp-runs", "storey-levels"])

create("create-foundation-type", "🧱️", "foundation_types", "FoundationType", "foundation_type", "foundation_type_fault", False,
       "Brings a new footing section into the library.",
       ('Create foundation type \\"{}\\"', 'Fundamenttyp \\"{}\\" anlegen', "self.foundation_type.name"), "site-rules", "delete-foundation-type")

setter("set-foundation-type", "⚒️", "foundation_types", "Foundation type", "FoundationTypePatch", SITE_PATCH,
       [("name", "String"), ("width", "f64"), ("depth", "f64"), ("length", "f64"), ("material", "String")],
       "Sets exactly the provided fields of a foundation type; every foundation of the type follows by inference.",
       quoted("Change foundation type", ("Fundamenttyp", "ändern")), "site-rules", "foundation_type_fault", False)

add(kind="delete-foundation-type", emoji="🪨️", doc="Removes a foundation type no foundation uses, with its properties, classifications and keynote.", fields=[ID],
    label=quoted("Delete foundation type", ("Fundamenttyp", "löschen")), bounds=[f"{CASCADE}::RemovalInverse"], uses=[],
    diff=module("🔺️ Diff constructor for `DeleteFoundationType`: the type leaves with the data keyed by it; refused while a foundation uses it.",
                [f"{local('delete-foundation-type')}::DeleteFoundationType", f"{ALGEBRA}::{{Entry, KeyedDelta}}", DIFF, f"{SNAPSHOT}::ModelSnapshot", f"{CASCADE}::data_diff",
                 f"{SITE}::foundation_type_used", "protocol::{MutationOutcome, OutcomeCode}"],
                """pub fn diff(payload: &DeleteFoundationType, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if !base.foundation_types.contains_key(&payload.id) {
        return """ + missing("Foundation type") + """;
    }
    if foundation_type_used(base, &payload.id) {
        return MutationOutcome::refuse(OutcomeCode::TargetReferenced, format!("Foundation type \\"{}\\" is still used by foundations.", payload.id), [payload.id.clone()]);
    }
    let mut removal = data_diff(base, &payload.id);
    removal.foundation_types = Some(KeyedDelta::one(payload.id.clone(), Entry::Deleted));
    MutationOutcome::new(removal)
}
"""),
    inverse=module("↩️ Inverse of `DeleteFoundationType`: the data of the type and its create last, so the store, which replays the vector reversed, recreates the type first.",
                   [f"{local('delete-foundation-type')}::DeleteFoundationType", f"{SNAPSHOT}::ModelSnapshot", f"{CASCADE}::{{data_rows, RemovalInverse}}", f"{SITE}::foundation_type_used"],
                   """pub fn inverse<Op: RemovalInverse>(payload: &DeleteFoundationType, base: &ModelSnapshot) -> Vec<Op> {
    if !base.foundation_types.contains_key(&payload.id) || foundation_type_used(base, &payload.id) {
        return Vec::new();
    }
    let mut rows = data_rows::<Op>(base, &payload.id);
    rows.extend(Op::library_inverse(base, &payload.id));
    rows
}
"""),
    deps=["authored", "site-rules"])

create("create-foundation", "⚓️", "foundations", "Foundation", "foundation", "foundation_fault", False,
       "Places a strip under a wall or line or a pad under a point or column.",
       ('Create foundation \\"{}\\"', 'Fundament \\"{}\\" anlegen', "self.id"), "site-rules", "delete-foundation")

setter("set-foundation", "🔩️", "foundations", "Foundation", "FoundationPatch", SITE_PATCH,
       [("storey", "String"), ("foundation_type", "String"), ("support", "FoundationSupport"), ("top_offset", "f64"), ("phase", "Phase"), ("name", "String")],
       "Sets exactly the provided fields of a foundation; a pinned foundation keeps its place.",
       quoted("Change foundation", ("Fundament", "ändern")), "site-rules", "foundation_fault", False, value_types=("FoundationSupport", "Phase"), pinned=True)

cascading("delete-foundation", "🪓️", "foundations", "Foundation", "Removes a foundation with the data keyed by it.", quoted("Delete foundation", ("Fundament", "löschen")))

create("create-terrain", "⛰️", "terrains", "Terrain", "terrain", "terrain_fault", False,
       "Brings the surveyed ground of a site; its points are stored in plan order.",
       ('Create terrain \\"{}\\"', 'Gelände \\"{}\\" anlegen', "self.terrain.name"), "site-rules", "delete-terrain",
       stored="Terrain { points: canonical_points(&payload.terrain.points), ..payload.terrain.clone() }", extra_uses=[f"{SITE}::canonical_points", f"{SNAPSHOT}::entities::Terrain"])

setter("set-terrain", "🏔️", "terrains", "Terrain", "TerrainPatch", SITE_PATCH,
       [("site", "String"), ("name", "String"), ("points", "Vec<Point3>"), ("boundary", "Vec<Point2>"), ("material", "String"), ("contour_interval", "f64")],
       "Sets exactly the provided fields of a terrain; a re-imported survey replaces the points whole.",
       quoted("Change terrain", ("Gelände", "ändern")), "site-rules", "terrain_fault", False, value_types=("Point2", "Point3"), pinned=True,
       normalise="""    let mut provided = payload.patch();
    provided.points = provided.points.map(|points| canonical_points(&points));
""", extra_uses=[f"{SITE}::canonical_points"])

cascading("delete-terrain", "🌋️", "terrains", "Terrain", "Removes a terrain with its building pads and the spots that read it.", quoted("Delete terrain", ("Gelände", "löschen")))

add(kind="edit-terrain-points", emoji="📍️", doc="Upserts and removes single survey points, keyed by their plan position, so that edits of different points both survive.",
    fields=[ID, ("upsert", "Vec<Point3>", LIST), ("remove", "Vec<Point2>", LIST)], label=quoted("Edit points of terrain", ("Punkte des Geländes", "bearbeiten")),
    bounds=[], uses=[f"{VALUES}::{{Point2, Point3}}"],
    diff=module("🔺️ Diff constructor for `EditTerrainPoints`: the point list after the removals and upserts, in plan order; a position named twice is refused.",
                [f"{local('edit-terrain-points')}::EditTerrainPoints", f"{ALGEBRA}::Entry", DIFF, f"{SNAPSHOT}::entities::Terrain", f"{SNAPSHOT}::ModelSnapshot",
                 f"{SITE_PATCH}::TerrainPatch", f"{SITE}::{{canonical_points, plan_key, terrain_fault}}", "std::collections::{BTreeMap, BTreeSet}", "protocol::{MutationOutcome, OutcomeCode}"],
                """pub fn diff(payload: &EditTerrainPoints, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    let Some(terrain) = base.terrains.get(&payload.id) else {
        return """ + missing("Terrain") + """;
    };
    let removed: BTreeSet<(u64, u64)> = payload.remove.iter().map(|point| plan_key(point.x, point.y)).collect();
    let mut upserts: BTreeMap<(u64, u64), f64> = BTreeMap::new();
    if !payload.upsert.iter().all(|point| !removed.contains(&plan_key(point.x, point.y)) && upserts.insert(plan_key(point.x, point.y), point.z).is_none()) {
        return MutationOutcome::refuse(OutcomeCode::Invariant, "One plan position is upserted once and not removed by the same edit.", ["upsert".to_string()]);
    }
    let mut points = terrain.points.clone();
    points.retain(|point| !removed.contains(&plan_key(point.x, point.y)));
    for point in &mut points {
        if let Some(z) = upserts.remove(&plan_key(point.x, point.y)) {
            point.z = z;
        }
    }
    points.extend(payload.upsert.iter().filter(|point| upserts.contains_key(&plan_key(point.x, point.y))).cloned());
    let points = canonical_points(&points);
    if points == terrain.points {
        return MutationOutcome::refuse(OutcomeCode::NoOp, format!("Terrain \\"{}\\" already has these points.", payload.id), [payload.id.clone()]);
    }
    let next = Terrain { points: points.clone(), ..terrain.clone() };
    if let Some(fault) = terrain_fault(base, &next) {
        return MutationOutcome::refuse(fault.code, fault.message, [fault.field.to_string()]);
    }
    MutationOutcome::new(ModelDiff::terrains(payload.id.clone(), Entry::Patched(TerrainPatch { points: Some(points), ..Default::default() })))
}
"""),
    inverse=module("↩️ Inverse of `EditTerrainPoints`: upsert the former points of the touched positions and remove the positions the forward adds.",
                   [f"{local('edit-terrain-points')}::EditTerrainPoints", f"{SNAPSHOT}::ModelSnapshot", f"{VALUES}::Point2", f"{SITE}::plan_key", "std::collections::{BTreeMap, BTreeSet}"],
                   """pub fn inverse<Op>(payload: &EditTerrainPoints, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<EditTerrainPoints>,
{
    let Some(terrain) = base.terrains.get(&payload.id) else {
        return Vec::new();
    };
    let former: BTreeMap<(u64, u64), f64> = terrain.points.iter().map(|point| (plan_key(point.x, point.y), point.z)).collect();
    let removed: BTreeSet<(u64, u64)> = payload.remove.iter().map(|point| plan_key(point.x, point.y)).collect();
    let changed: BTreeSet<(u64, u64)> = payload.upsert.iter().filter(|point| former.get(&plan_key(point.x, point.y)).is_some_and(|z| *z != point.z)).map(|point| plan_key(point.x, point.y)).collect();
    let upsert: Vec<_> = terrain.points.iter().filter(|point| removed.contains(&plan_key(point.x, point.y)) || changed.contains(&plan_key(point.x, point.y))).cloned().collect();
    let remove: Vec<Point2> = payload.upsert.iter().filter(|point| !former.contains_key(&plan_key(point.x, point.y))).map(|point| Point2 { x: point.x, y: point.y }).collect();
    if upsert.is_empty() && remove.is_empty() {
        return Vec::new();
    }
    vec![Op::from(EditTerrainPoints { id: payload.id.clone(), upsert, remove })]
}
"""),
    deps=["authored", "schema", "site-rules", "site-patches"])

create("create-building-pad", "🟫️", "building_pads", "BuildingPad", "building_pad", "building_pad_fault", False,
       "Places a level pad cut into or filled onto a terrain.",
       ('Create building pad \\"{}\\"', 'Baugrundfläche \\"{}\\" anlegen', "self.building_pad.name"), "site-rules", "delete-building-pad")

setter("set-building-pad", "🛠️", "building_pads", "Building pad", "BuildingPadPatch", SITE_PATCH,
       [("terrain", "String"), ("name", "String"), ("boundary", "Vec<Vertex>"), ("elevation", "f64"), ("thickness", "f64"), ("batter", "f64"), ("material", "String")],
       "Sets exactly the provided fields of a building pad; its outline is replaced whole and a pinned pad keeps it.",
       quoted("Change building pad", ("Baugrundfläche", "ändern")), "site-rules", "building_pad_fault", False, value_types=("Vertex",), pinned=True)

cascading("delete-building-pad", "🚜️", "building_pads", "Building pad", "Removes a building pad with the spots that read it.", quoted("Delete building pad", ("Baugrundfläche", "löschen")))


def main():
    assert [spec["kind"] for spec in SPECS] == list(NUMBERS), [spec["kind"] for spec in SPECS]
    ALL_NUMBERS["tests-2"] = 0
    for spec in SPECS:
        kind, emoji = spec["kind"], spec["emoji"]
        folder = MUTATIONS / FOLDERS[kind]
        assert FOLDERS[kind].startswith(emoji), (kind, emoji, FOLDERS[kind])
        deps = ["diff", "snapshot", *spec["deps"]]
        files = {
            "🔣️.json": descriptor(kind, emoji),
            "🦀️.rs": mount(kind, emoji),
            "🦠️mutation/🦀️.rs": payload(spec),
            "🔺️diff/🦀️.rs": spec["diff"],
            "↩️inverse/🦀️.rs": spec["inverse"],
            "📦️packages/🦀️rust/🦀️.rs": lib(kind, emoji),
            "📦️packages/🦀️rust/Cargo.toml": cargo(kind, deps),
        }
        for relative, text in files.items():
            target = folder / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
    print("written", len(SPECS))


def package_of_tests_2():
    manifest = (MUTATIONS / FOLDERS["set-view"] / "🦠️mutation/🦀️.rs").read_text(encoding="utf-8")
    assert "semio_s_artifact_bim_model_tests_2" in manifest
    split = (MUTATIONS / FOLDERS["split-wall"] / "📦️packages/🦀️rust/Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'semio-s-artifact-bim-model-tests-2 = \{ path = "([^"]+)"', split).group(1)


_package = package


def package(crate):
    return package_of_tests_2() if crate == "tests-2" else _package(crate)


if __name__ == "__main__":
    main()
