#!/usr/bin/env python3
"""🧺️ Prepared edits of the list operations (`🚚️large-edits.md`, schema batch 0): eight new mutation leaves appended to
`DrawingMutation`, their fixtures and laws, and the commands that act on many layers. `check` verifies every anchor and writes
nothing, `apply` writes all files or nothing, a second `apply` changes nothing. No existing leaf or event changes.

Runs after the shared-rows copies (`apply.py`, `apply-one-copy.py`, `apply-depth.py`, `apply-index.py`, `apply-shared.py`) and
before schema batch 1; `apply` refuses without `locate_layers`.

Run: python3 -I -B apply-list-operations.py check|apply [after-step-c]. The set `after-step-c` edits what step C creates; it
is skipped with a message while those files are not there, so this batch may land before or after step C."""
import json, os, re, sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
D = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
S = D + "/🏅️standards/🔖️1/🪆️subsets"
A = S + "/✳️any"
E = A + "/✏️editor"
C = E + "/🎮️commands"
M = A + "/🧬️schema/🧬️mutations"
DIFF = A + "/🧬️schema/🔺️diff"
TEXT = A + "/🚪️io/📝️text/🧬️mutations"
HOST = D + "/🔨️modules/🏠️host/🧰️owned"
INDEX = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🖍️draw.json"
TOOL = D + "/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🛠️canvas-tool/🦀️.rs"
ID = "semio_framework_value::paged::PagedUtf8<{usize::MAX}>"
IDS = f"semio_framework_value_persistent::list::PagedList<{ID}, {{usize::MAX}}>"
FILL = "semio_s_artifact_draw_drawing_model::FillStyle"
STROKE = "semio_s_artifact_draw_drawing_model::StrokeStyle"
LISTS = "semio_s_artifact_draw_drawing_mutations::drawing_list_operations"

files, changed, missing, placed, skipped = {}, set(), [], [], []


def read(path):
    """The text of a tree file with its own line ends, or `None`."""
    if path not in files:
        try:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                files[path] = handle.read()
        except FileNotFoundError:
            return None
    return files[path]


def edit(path, old, new, count=1):
    """Replaces `old` with `new`, keeping the file's line ends."""
    source = read(path)
    if source is None:
        return missing.append(f"{path}: the file is missing")
    if "\r\n" in source:
        old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
    if new in source:
        return placed.append(path)
    if source.count(old) != count:
        return missing.append(f"{path}: {source.count(old)} matches, expected {count}, of {old[:100]!r}")
    files[path] = source.replace(old, new)
    changed.add(path)


def create(path, content):
    if len(path) >= 256:
        missing.append(f"{path}: path of {len(path)} characters")
    source = read(path)
    if source == content:
        return placed.append(path)
    if source is not None:
        return missing.append(f"{path}: exists with other content")
    files[path] = content
    changed.add(path)


def dumped(value):
    return json.dumps(value, ensure_ascii=False, indent=2) + "\n"


def document(path):
    """A tree JSON file that round-trips through `dumped`, so that rewriting it changes only what is added."""
    source = read(path).replace("\r\n", "\n")
    value = json.loads(source)
    if dumped(value) != source:
        missing.append(f"{path}: not in the two space layout this script writes")
    return value


def rewrite(path, value):
    source = read(path)
    text = dumped(value).replace("\n", "\r\n") if "\r\n" in source else dumped(value)
    if text == source:
        return placed.append(path)
    files[path] = text
    changed.add(path)


def labels(en, de):
    return {"en": en, "de": de}


# region 🪪️Leaves

#: kind, variant, subset, neighbour (for its emoji), verb, record, label en, label de
LEAVES = [
    ("delete-layers", "DeleteLayers", "🧱️structure", "delete-layer", "delete", "DeletedLayers", "Delete layers", "Ebenen löschen"),
    ("create-layers", "CreateLayers", "🧱️structure", "create-layer", "create", "CreatedLayers", "Create layers", "Ebenen anlegen"),
    ("set-layers-opacity", "SetLayersOpacity", "🎨️style", "set-layer-opacity", "set", "SetLayersOpacity", "Set layer opacities", "Ebenendeckkraft festlegen"),
    ("replace-layers-fill", "ReplaceLayersFill", "🎨️style", "replace-layer-fill", "replace", "ReplacedLayersFill", "Replace fills", "Füllungen ersetzen"),
    ("replace-layers-stroke", "ReplaceLayersStroke", "🎨️style", "replace-layer-stroke", "replace", "ReplacedLayersStroke", "Replace strokes", "Konturen ersetzen"),
    ("set-layers-visible", "SetLayersVisible", "🏷️metadata", "set-layer-visible", "set", "SetLayersVisible", "Show or hide layers", "Ebenen ein- oder ausblenden"),
    ("set-layers-locked", "SetLayersLocked", "🏷️metadata", "set-layer-locked", "set", "SetLayersLocked", "Lock or unlock layers", "Ebenen sperren oder entsperren"),
    ("set-layers-blend-mode", "SetLayersBlendMode", "🎨️style", "set-layer-blend-mode", "set", "SetLayersBlendMode", "Set blend modes", "Füllmethoden festlegen"),
]
VARIANTS = [leaf[1] for leaf in LEAVES]
CREATING = ("CreateLayer", "CreateLayers")


def pattern(names):
    return "|".join(f"DrawingMutation::{name}(_)" for name in names)


def uncreating():
    """Every event that creates no layer, as the tree names them after this batch, for the arms of this batch."""
    return pattern([name for name in enum_variants(read(f"{M}/🦀️.rs")) if name not in CREATING])
#: The fields a paint list may name, in the order the digest numbers them
PAINT_FIELDS = {"replace-layers-fill": ["enabled", "rgb"], "replace-layers-stroke": ["enabled", "rgb", "width", "cap", "join", "dash", "miterLimit", "dashOffset", "align", "startArrow", "endArrow"]}

#: The one value of a patching leaf: field, wire name, Rust type, field attributes, how the layer holds it, its patch, TypeScript type
VALUES = {
    "set-layers-opacity": ("opacity", "opacity", "f64", "", "layer_base(layer).opacity", "opacity: Some(payload.opacity)", "number"),
    "set-layers-visible": ("visible", "visible", "bool", "", "layer_base(layer).visible", "visible: Some(payload.visible)", "boolean"),
    "set-layers-locked": ("locked", "locked", "bool", "", "layer_base(layer).locked", "locked: Some(payload.locked)", "boolean"),
    "set-layers-blend-mode": ("blend_mode", "blendMode", ID, "", "layer_base(layer).blend_mode", "blend_mode: Some(payload.blend_mode.to_string_owner())", "string"),
    "replace-layers-fill": ("fill", "fill", f"Option<{FILL}>", "    #[dsl(statements, block)]\n", "layer_base(layer).attributes.fill", "fill: Some(DrawingFillPatch { value: payload.fill.clone() })", "FillStyle"),
    "replace-layers-stroke": ("stroke", "stroke", f"Option<{STROKE}>", "    #[dsl(block)]\n", "layer_base(layer).attributes.stroke", "stroke: Some(DrawingStrokePatch { value: payload.stroke.clone() })", "StrokeStyle"),
}


def directory(subset, kind, neighbour):
    """The leaf directory name: the emoji of the single layer leaf in front of the new kind."""
    for name in os.listdir(os.path.join(ROOT, S, subset, "🧬️schema/🧬️mutations")):
        if name.endswith(neighbour) and not name[: -len(neighbour)].isascii():
            return name[: -len(neighbour)] + kind
    missing.append(f"{subset}: no directory of {neighbour}")
    return kind


DIRS = {kind: directory(subset, kind, neighbour) for kind, _, subset, neighbour, *_ in LEAVES}


def leaf_path(kind):
    subset = next(leaf[2] for leaf in LEAVES if leaf[0] == kind)
    return f"{S}/{subset}/🧬️schema/🧬️mutations/{DIRS[kind]}"


def camel(variant):
    return variant[0].lower() + variant[1:]


def snake(kind):
    return kind.replace("-", "_")


DERIVES = "#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, {leaf}semio_framework_value::CanonicalJsonTree,semio_framework_value::NativeReceive)]\n#[canonical_json(owner=semio_framework_pack_json)]\n"
SERDE = '#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]\n#[value(rename_all = "camelCase")]\n#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]\n'
SKIP = '    #[value(skip_serializing_if = "Option::is_none")]\n    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]\n'

LABELS = {
    "delete-layers": ('let (en, de) = drawing_label_layers(self.targets.len());', 'format!("Delete {en}")', 'format!("{de} löschen")'),
    "create-layers": ('let (en, de) = drawing_label_layers(self.layers.len());', 'format!("Create {en}")', 'format!("{de} anlegen")'),
    "set-layers-opacity": ('let ((en, de), (value_en, value_de)) = (drawing_label_layers(self.targets.len()), drawing_label_number(self.opacity));', 'format!("Set opacity of {en} to {value_en}")', 'format!("Deckkraft von {de} auf {value_de} setzen")'),
    "replace-layers-fill": ('let (en, de) = drawing_label_layers(self.targets.len());', 'format!("Replace fill of {en}")', 'format!("Füllung von {de} ersetzen")'),
    "replace-layers-stroke": ('let (en, de) = drawing_label_layers(self.targets.len());', 'format!("Replace stroke of {en}")', 'format!("Kontur von {de} ersetzen")'),
    "set-layers-visible": ('let (en, de) = drawing_label_layers(self.targets.len());', 'if self.visible { format!("Show {en}") } else { format!("Hide {en}") }', 'if self.visible { format!("{de} einblenden") } else { format!("{de} ausblenden") }'),
    "set-layers-locked": ('let (en, de) = drawing_label_layers(self.targets.len());', 'if self.locked { format!("Lock {en}") } else { format!("Unlock {en}") }', 'if self.locked { format!("{de} sperren") } else { format!("{de} entsperren") }'),
    "set-layers-blend-mode": ('let (en, de) = drawing_label_layers(self.targets.len());', 'format!("Set blend mode of {en} to {}", self.blend_mode)', 'format!("Füllmethode von {de} auf {} setzen", self.blend_mode)'),
}
SENTENCES = {
    "delete-layers": "removes every listed layer with its subtree",
    "create-layers": "adds layers, each at its own parent and position, as if one after the other",
    "set-layers-opacity": "gives every listed layer one opacity",
    "replace-layers-fill": "gives every listed layer one fill or none, or only the named fields of it, keeping the rest of its own",
    "replace-layers-stroke": "gives every listed layer one stroke or none, or only the named fields of it, keeping the rest of its own",
    "set-layers-visible": "shows or hides every listed layer",
    "set-layers-locked": "locks or unlocks every listed layer",
    "set-layers-blend-mode": "gives every listed layer one blend mode",
}


def mutation_rs(kind, variant, neighbour, verb, record):
    emoji = DIRS[kind][: -len(kind)]
    name = snake(kind)
    other = {"delete-layers": "CreateLayers", "create-layers": "DeleteLayers"}.get(kind, variant)
    bound = f"crate::{snake('create-layers' if other == 'CreateLayers' else 'delete-layers')}::mutation::{other}" if other != variant else variant
    prelude, english, german = LABELS[kind]
    imported = "{drawing_label_layers, drawing_label_number}" if "drawing_label_number" in prelude else "drawing_label_layers"
    extra = ""
    if kind == "create-layers":
        fields = "    pub layers: semio_framework_value_persistent::list::PagedList<DrawingCreatedLayer, {usize::MAX}>,\n"
        parameters, names = "layers: semio_framework_value_persistent::list::PagedList<DrawingCreatedLayer, {usize::MAX}>", "layers"
        target = "self.layers.iter().map(|row| semio_s_artifact_draw_drawing_model::layer_id(&row.layer).to_string_owner()).collect()"
        extra = (f"/// ➕️ One layer of a `create-layers` list: the group it goes into, its position there and the layer. The root when `parent_id`\n/// is absent, the end when `index` is.\n"
                 + DERIVES.replace("{leaf}", "") + SERDE + '#[dsl(keyword = "created-layer")]\npub struct DrawingCreatedLayer {\n'
                 + SKIP + f"    pub parent_id: Option<{ID}>,\n" + SKIP
                 + "    pub index: Option<usize>,\n    #[dsl(statements)]\n    pub layer: Box<semio_s_artifact_draw_drawing_model::DrawingLayerNode>,\n}\n\n")
    else:
        fields = f"    pub targets: {IDS},\n"
        parameters, names = f"targets: {IDS}", "targets"
        target = "self.targets.iter().map(|target| target.to_string_owner()).collect()"
        if kind in VALUES:
            field, _, rust, attributes, *_ = VALUES[kind]
            if rust.startswith("Option<"):
                fields += SKIP + attributes
            fields += f"    pub {field}: {rust},\n"
            parameters += f", {field}: {rust}"
            names += f", {field}"
        if kind in PAINT_FIELDS:
            fields += f"    pub fields: {IDS},\n"
            parameters += f", fields: {IDS}"
            names += ", fields"
    return (f"//! {emoji} Drawing mutation — `{variant}`: {SENTENCES[kind]}. What the drawing no longer holds is skipped, at every\n//! participant alike.\n"
            f"use semio_s_artifact_draw_drawing_model::{imported};\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\n\n"
            f"//#region 🔖️Mutation\n{extra}/// {emoji} `{kind}` payload.\n" + DERIVES.replace("{leaf}", "dsl::MutationLeaf, ")
            + "#[mutation_leaf(contract = ::protocol)]\n" + SERDE + f'#[dsl(keyword = "{kind}")]\npub struct {variant} {{\n{fields}}}\n\n'
            f"/// 🏗️ Builder — wraps the payload in its dispatch variant.\npub fn {name}<Op: From<{variant}>>({parameters}) -> Op {{\n    Op::from({variant} {{ {names} }})\n}}\n\n"
            f"impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for {variant} where Op: protocol::Mutation<DrawingSnapshot, Diff = semio_s_artifact_draw_drawing_diff::DrawingDiff> + From<{bound}> {{\n"
            f'    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {{ verb: "{verb}", entity: "layers", kind: "{kind}", record: "{record}" }};\n\n'
            f"    fn label(&self) -> semio_ui_locale::LocalizedLabel {{\n        {prelude}\n        semio_ui_locale::LocalizedLabel::native(&{english}, &{german})\n    }}\n"
            f"    fn target(&self) -> Vec<String> {{\n        {target}\n    }}\n}}\n\n"
            f"impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for {variant} where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff = semio_s_artifact_draw_drawing_diff::DrawingDiff> + From<{bound}> {{\n"
            "    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<semio_s_artifact_draw_drawing_diff::DrawingDiff> {\n        super::diff::diff(self, base)\n    }\n"
            "    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {\n        super::inverse::inverse(self, base)\n    }\n}\n//#endregion 🔖️Mutation\n")


INVARIANTS = {
    "set-layers-opacity": ("!payload.opacity.is_finite()", "an opacity must be finite"),
    "set-layers-blend-mode": ("!semio_s_artifact_draw_drawing_model::DRAWING_BLEND_MODES.iter().any(|mode| payload.blend_mode.eq_str(mode))", "unsupported blend mode"),
}


def diff_rs(kind, variant):
    head = f"//! 🔺️ Sparse diff builder for `{variant}` — one walk of the base places every listed layer.\n"
    open_ = f"pub fn diff(payload: &super::mutation::{variant}, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {{\n"
    if kind == "create-layers":
        return (head + "use semio_s_artifact_draw_drawing_diff::{diff_insert_layers, drawing_list_outcome, DrawingDiff};\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\n\n//#region 🔖️Diff\n" + open_
                + "    let rows: Vec<_> = payload.layers.iter().map(|row| (row.parent_id.as_ref(), row.index, row.layer.as_ref())).collect();\n"
                + '    if rows.is_empty() {\n        return protocol::MutationOutcome::fatal("mutation.invariant", "a list operation needs at least one layer", Vec::<String>::new());\n    }\n'
                + "    let (diff, accepted) = diff_insert_layers(base, &rows);\n    drawing_list_outcome(diff, rows.len(), accepted.len())\n}\n//#endregion 🔖️Diff\n")
    named = "payload.targets.iter().map(|id| id.to_string_owner()).collect::<Vec<_>>()"
    check = ""
    if kind in INVARIANTS:
        condition, reason = INVARIANTS[kind]
        check = f'    if {condition} {{\n        return protocol::MutationOutcome::fatal("mutation.invariant", "{reason}", {named});\n    }}\n'
    check += (f"    let targets: Vec<_> = payload.targets.iter().collect();\n    if let Err(reason) = drawing_layer_list_invariant(&targets) {{\n"
              f'        return protocol::MutationOutcome::fatal("mutation.invariant", reason, {named});\n    }}\n')
    if kind == "delete-layers":
        return (head + "use semio_s_artifact_draw_drawing_diff::{diff_remove_layers, drawing_layer_list_invariant, drawing_list_outcome, DrawingDiff};\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\n\n//#region 🔖️Diff\n"
                + open_ + check + "    let (diff, present) = diff_remove_layers(base, &targets);\n    drawing_list_outcome(diff, targets.len(), present)\n}\n//#endregion 🔖️Diff\n")
    field, _, rust, _, held, patch, _ = VALUES[kind]
    if kind in PAINT_FIELDS:
        paint = field
        check += (f'    if let Err(reason) = drawing_{paint}_fields_invariant(payload.{paint}.as_ref(), &payload.fields) {{\n'
                  f'        return protocol::MutationOutcome::fatal("mutation.invariant", reason, {named});\n    }}\n')
        type_name = {"fill": "DrawingFillPatch", "stroke": "DrawingStrokePatch"}[paint]
        return (head + f"use semio_s_artifact_draw_drawing_diff::{{diff_patch_layers, drawing_{paint}_change, drawing_{paint}_fields_invariant, drawing_layer_list_invariant, drawing_list_outcome, DrawingDiff, {type_name}, DrawingLayerPatch}};\n"
                "use semio_s_artifact_draw_drawing_model::layer_base;\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\n\n//#region 🔖️Diff\n" + open_ + check
                + f"    let (diff, present) = diff_patch_layers(base, &targets, |layer| {{\n        let next = drawing_{paint}_change({held}.as_ref(), payload.{paint}.as_ref(), &payload.fields);\n"
                + f"        ({held} != next).then(|| DrawingLayerPatch {{ {paint}: Some({type_name} {{ value: next }}), ..Default::default() }})\n    }});\n"
                + "    drawing_list_outcome(diff, targets.len(), present)\n}\n//#endregion 🔖️Diff\n")
    extra = {"replace-layers-fill": ", DrawingFillPatch", "replace-layers-stroke": ", DrawingStrokePatch"}.get(kind, "")
    return (head + f"use semio_s_artifact_draw_drawing_diff::{{diff_patch_layers, drawing_layer_list_invariant, drawing_list_outcome, DrawingDiff{extra}, DrawingLayerPatch}};\n"
            "use semio_s_artifact_draw_drawing_model::layer_base;\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\n\n//#region 🔖️Diff\n" + open_ + check
            + f"    let (diff, present) = diff_patch_layers(base, &targets, |layer| ({held} != payload.{field}).then(|| DrawingLayerPatch {{ {patch}, ..Default::default() }}));\n"
            "    drawing_list_outcome(diff, targets.len(), present)\n}\n//#endregion 🔖️Diff\n")


def inverse_rs(kind, variant):
    head = lambda text: f"//! ↩️ Inverse for `{variant}` — {text}\n"
    if kind == "create-layers":
        return (head("a `delete-layers` of exactly the roots this list adds to BASE.") + "use semio_s_artifact_draw_drawing_diff::{diff_insert_layers, drawing_subtree_ids};\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\n\n//#region 🔖️Inverse\n"
                + "pub fn inverse<Op: From<crate::delete_layers::mutation::DeleteLayers>>(payload: &super::mutation::CreateLayers, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {\n"
                + "    let rows: Vec<_> = payload.layers.iter().map(|row| (row.parent_id.as_ref(), row.index, row.layer.as_ref())).collect();\n    let (_, accepted) = diff_insert_layers(base, &rows);\n"
                + "    let mut born = std::collections::BTreeSet::new();\n    for &at in &accepted {\n        drawing_subtree_ids(rows[at].2, &mut born);\n    }\n"
                + "    let roots: Vec<_> = accepted.iter().filter(|&&at| !rows[at].0.is_some_and(|parent| born.contains(parent))).map(|&at| semio_s_artifact_draw_drawing_model::layer_id(rows[at].2).clone()).collect();\n"
                + "    Ok(if roots.is_empty() { Vec::new() } else { vec![crate::delete_layers::mutation::delete_layers(roots.into())] })\n}\n//#endregion 🔖️Inverse\n")
    if kind == "delete-layers":
        return (head("a `create-layers` that puts every removed root back under its former parent at its former index.") + "use semio_s_artifact_draw_drawing_diff::{drawing_layer_list_invariant, drawing_listed_layers, drawing_outermost_layers};\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\nuse crate::create_layers::mutation::DrawingCreatedLayer;\n\n//#region 🔖️Inverse\n"
                + "pub fn inverse<Op: From<crate::create_layers::mutation::CreateLayers>>(payload: &super::mutation::DeleteLayers, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {\n"
                + "    let targets: Vec<_> = payload.targets.iter().collect();\n    if drawing_layer_list_invariant(&targets).is_err() {\n        return Ok(Vec::new());\n    }\n"
                + "    let mut removed = drawing_outermost_layers(drawing_listed_layers(base, &targets));\n    removed.sort_by_key(|(_, place)| place.index);\n"
                + "    let rows: Vec<_> = removed.into_iter().map(|(_, place)| DrawingCreatedLayer { parent_id: place.ancestors.last().map(|parent| (*parent).clone()), index: Some(place.index), layer: Box::new(place.node.clone()) }).collect();\n"
                + "    Ok(if rows.is_empty() { Vec::new() } else { vec![crate::create_layers::mutation::create_layers(rows.into())] })\n}\n//#endregion 🔖️Inverse\n")
    field, _, rust, _, held, _, _ = VALUES[kind]
    value = held if rust in ("f64", "bool") else held + ".clone()"
    paint = kind in PAINT_FIELDS
    changes = f"drawing_{field}_change(held.as_ref(), payload.{field}.as_ref(), &payload.fields) != *held" if paint else f"*held != payload.{field}"
    change_use = f"drawing_{field}_change, " if paint else ""
    rest = ", Default::default()" if paint else ""
    guard = ""
    if kind in INVARIANTS:
        guard = f"{INVARIANTS[kind][0]} || "
    return (head(f"one `{kind}` for every value BASE held, over exactly the layers the list changes.") + f"use semio_s_artifact_draw_drawing_diff::{{{change_use}drawing_layer_list_invariant, drawing_layers_by_previous}};\n" + "use semio_s_artifact_draw_drawing_model::layer_base;\nuse semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;\n\n//#region 🔖️Inverse\n"
            + f"pub fn inverse<Op: From<super::mutation::{variant}>>(payload: &super::mutation::{variant}, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{\n"
            + f"    let targets: Vec<_> = payload.targets.iter().collect();\n    if {guard}drawing_layer_list_invariant(&targets).is_err() {{\n        return Ok(Vec::new());\n    }}\n"
            + f"    Ok(drawing_layers_by_previous(base, &targets, |layer| {value}, |held| {changes}).into_iter().map(|(ids, previous)| super::mutation::{snake(kind)}(ids.into(), previous{rest})).collect())\n}}\n//#endregion 🔖️Inverse\n")


def neighbour_schema(subset, neighbour):
    name = next(n for n in os.listdir(os.path.join(ROOT, S, subset, "🧬️schema/🧬️mutations")) if n.endswith(neighbour) and not n[: -len(neighbour)].isascii())
    return json.loads(read(f"{S}/{subset}/🧬️schema/🧬️mutations/{name}/🧬️schema/🔣️.json"))


def schema_id(subset, kind):
    return f"https://json.schemas.assets.semio-tech.com/s/draw/drawing/1/{subset.split('️')[-1]}/mutation/{kind}/schema.json"


def payload_schema(kind, variant, subset, neighbour, en, de):
    single = neighbour_schema(subset, neighbour)
    schema = {"$schema": "http://json-schema.org/draft-07/schema#", "$id": schema_id(subset, kind), "title": variant, "x-semio-ui": {"label": labels(en, de)}}
    if kind in VALUES:
        schema["x-semio-inverse-rows"] = {"perTarget": {"targets": 1}}
    schema["type"] = "object"
    schema["additionalProperties"] = False
    if "$defs" in single:
        schema["$defs"] = single["$defs"]
    targets = {"type": "array", "items": {"type": "string"}, "minItems": 1, "uniqueItems": True, "x-semio-ui": {
        "widget": "reference", "role": "target", "label": labels("Layers", "Ebenen"),
        "description": labels("The addressed layers; those the drawing no longer holds are skipped.", "Die adressierten Ebenen; in der Zeichnung nicht mehr vorhandene werden übersprungen."),
        "ref": {"kind": "layer", "domain": "strokes", "granularity": "stroke"}, "group": "target", "order": 10}}
    properties = {"mutation": {"const": camel(variant)}}
    if kind == "create-layers":
        schema["required"] = ["mutation", "layers"]
        row = {"type": "object", "additionalProperties": False, "required": ["layer"], "properties": {name: single["properties"][name] for name in ("parentId", "index", "layer")}}
        properties["layers"] = {"type": "array", "items": row, "minItems": 1, "x-semio-ui": {"role": "value", "label": labels("Layers", "Ebenen"), "description": labels("The complete layers to add, each with its place.", "Die vollständigen hinzuzufügenden Ebenen, jede mit ihrem Platz."), "group": "record", "order": 10}}
    else:
        properties["targets"] = targets
        schema["required"] = ["mutation", "targets"]
        if kind in VALUES:
            wire = VALUES[kind][1]
            properties[wire] = single["properties"][wire]
            if wire in single["required"]:
                schema["required"].append(wire)
        if kind in PAINT_FIELDS:
            schema["required"].append("fields")
            properties["fields"] = {"type": "array", "items": {"enum": PAINT_FIELDS[kind]}, "uniqueItems": True, "x-semio-ui": {"role": "value", "label": labels("Fields", "Felder"),
                                    "description": labels("The fields taken from the paint; empty replaces the whole paint.", "Die aus dem Anstrich übernommenen Felder; leer ersetzt den ganzen Anstrich."), "group": "record", "order": 30}}
    schema["properties"] = properties
    return schema


def type_script(kind, variant):
    emoji = DIRS[kind][: -len(kind)]
    shared = "../../../../../✳️any/🧬️schema/🧬️mutations/🧺️list-operations/🟦️.ts"
    head = f"/** {emoji} Drawing mutation — `{variant}` payload mirror: {SENTENCES[kind]}. */\n"
    if kind == "create-layers":
        mutation = head + f'import type {{ CreatedLayer }} from "{shared}";\n\nexport interface {variant} {{\n  layers: CreatedLayer[];\n}}\n'
        diff = f'import {{ insertLayers, type LayerRow }} from "{shared}";\nimport type {{ {variant} }} from "../🦠️mutation/🟦️.ts";\n\n/** 🔺️ One insertion at its after address for every row the list adds to `layers`. */\nexport function diff(payload: {variant}, layers: readonly LayerRow[]) {{\n  return {{ layers: {{ inserted: insertLayers(layers, payload.layers).inserted }} }};\n}}\n'
        inverse = f'import {{ insertLayers, type LayerRow }} from "{shared}";\nimport type {{ {variant} }} from "../🦠️mutation/🟦️.ts";\n\n/** ↩️ Deletes exactly the roots the list adds. */\nexport function inverse(payload: {variant}, layers: readonly LayerRow[]): Array<{{ mutation: "deleteLayers"; targets: string[] }}> {{\n  const {{ roots }} = insertLayers(layers, payload.layers);\n  return roots.length === 0 ? [] : [{{ mutation: "deleteLayers", targets: roots }}];\n}}\n'
    elif kind == "delete-layers":
        mutation = head + f"export interface {variant} {{\n  targets: string[];\n}}\n"
        diff = f'import {{ removedLayers, type LayerRow }} from "{shared}";\nimport type {{ {variant} }} from "../🦠️mutation/🟦️.ts";\n\n/** 🔺️ One removal at its base address for every listed layer no listed group already takes. */\nexport function diff(payload: {variant}, layers: readonly LayerRow[]) {{\n  return {{ layers: {{ removed: removedLayers(layers, payload.targets).map(({{ node, index, parents }}) => ({{ id: node.id, ...(parents.length > 0 ? {{ parentId: parents[parents.length - 1] }} : {{}}), index }})) }} }};\n}}\n'
        inverse = f'import {{ removedLayers, type CreatedLayer, type LayerRow }} from "{shared}";\nimport type {{ {variant} }} from "../🦠️mutation/🟦️.ts";\n\n/** ↩️ Puts every removed root back under its former parent at its former index. */\nexport function inverse(payload: {variant}, layers: readonly LayerRow[]): Array<{{ mutation: "createLayers"; layers: CreatedLayer[] }}> {{\n  const rows = removedLayers(layers, payload.targets)\n    .sort((left, right) => left.index - right.index)\n    .map(({{ node, index, parents }}) => ({{ ...(parents.length > 0 ? {{ parentId: parents[parents.length - 1] }} : {{}}), index, layer: node }}));\n  return rows.length === 0 ? [] : [{{ mutation: "createLayers", layers: rows }}];\n}}\n'
    else:
        _, wire, _, _, _, _, ts = VALUES[kind]
        nested = kind in ("replace-layers-fill", "replace-layers-stroke")
        imported = f'import type {{ {ts} }} from "../../../../../✳️any/🧬️schema/🧬️mutations/🟦️.ts";\n' if nested else ""
        optional = "?" if nested else ""
        held = f"(node) => (node.attributes as Record<string, unknown> | undefined)?.{wire}" if nested else f"(node) => node.{wire}"
        following = f"(held) => paintChange(\"{wire}\", held, payload.{wire}, payload.fields)" if nested else f"() => payload.{wire}"
        patch = f"{{ {wire}: {{ value: paintChange(\"{wire}\", (node.attributes as Record<string, unknown> | undefined)?.{wire}, payload.{wire}, payload.fields) ?? null }} }}" if nested else f"{{ {wire}: payload.{wire} }}"
        named = "  fields: string[];\n" if nested else ""
        used = "paintChange, " if nested else ""
        mutation = head + imported + ("\n" if imported else "") + f"export interface {variant} {{\n  targets: string[];\n  {wire}{optional}: {ts};\n{named}}}\n"
        diff = f'import {{ changedLayers, {used}type LayerRow }} from "{shared}";\nimport type {{ {variant} }} from "../🦠️mutation/🟦️.ts";\n\n/** 🔺️ One `{wire}` patch for every listed layer that holds another value. */\nexport function diff(payload: {variant}, layers: readonly LayerRow[]) {{\n  return {{ layers: {{ modified: changedLayers(layers, payload.targets, {held}, {following}).map((node) => ({{ id: node.id, patch: {patch} }})) }} }};\n}}\n'
        kept = f"({{ mutation: \"{camel(variant)}\" as const, targets, fields: [], ...(value === undefined ? {{}} : {{ {wire}: value }}) }})" if nested else f"({{ mutation: \"{camel(variant)}\" as const, targets, {wire}: value }})"
        inverse = f'import {{ layersByPrevious, {used}type LayerRow }} from "{shared}";\nimport type {{ {variant} }} from "../🦠️mutation/🟦️.ts";\n\n/** ↩️ One list per value the changed layers held before. */\nexport function inverse(payload: {variant}, layers: readonly LayerRow[]) {{\n  return layersByPrevious(layers, payload.targets, {held}, {following}).map(([targets, value]) => {kept});\n}}\n'
    return mutation, diff, inverse


def leaves(tags):
    for kind, variant, subset, neighbour, verb, record, en, de in LEAVES:
        base = leaf_path(kind)
        owner = base
        create(f"{base}/🔣️.json", dumped({"schemaVersion": 1, "owner": owner, "semanticKind": kind, "displayName": " ".join(part.title() for part in kind.split("-")),
                                          "emoji": DIRS[kind][: -len(kind)], "aggregateVariant": variant, "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": kind,
                                          "binaryTag": tags[variant], "invertibility": "explicit-mutation", "diffParticipation": "apply-only",
                                          "outcomeClasses": ["applied", "no-op", "rejected"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "text", "binary", "json-schema"]}))
        create(f"{base}/🧬️schema/🔣️.json", dumped(payload_schema(kind, variant, subset, neighbour, en, de)))
        create(f"{base}/🦠️mutation/🦀️.rs", mutation_rs(kind, variant, neighbour, verb, record))
        create(f"{base}/🔺️diff/🦀️.rs", diff_rs(kind, variant))
        create(f"{base}/↩️inverse/🦀️.rs", inverse_rs(kind, variant))
        mutation, diff, inverse = type_script(kind, variant)
        create(f"{base}/🦠️mutation/🟦️.ts", mutation)
        create(f"{base}/🔺️diff/🟦️.ts", diff)
        create(f"{base}/↩️inverse/🟦️.ts", inverse)


# endregion 🪪️Leaves

# region 🧫️Fixtures


def shape(identity, name, x):
    return {"kind": "shape", "id": identity, "name": name, "visible": True, "locked": False, "opacity": 1.0, "blendMode": "normal",
            "transform": {"x": x, "y": 0.0, "scaleX": 1.0, "scaleY": 1.0, "rotation": 0.0, "shear": 0.0}, "attributes": {"fillRule": "evenodd"},
            "shapeKind": "rect", "rect": {"x": 0.0, "y": 0.0, "width": 120.0, "height": 60.0}}


def before():
    group = {"kind": "group", "id": "group-a", "name": "Caption Group", "visible": True, "locked": False, "opacity": 1.0, "blendMode": "normal",
             "transform": {"x": 0.0, "y": 0.0, "scaleX": 1.0, "scaleY": 1.0, "rotation": 0.0, "shear": 0.0}, "attributes": {"fillRule": "evenodd"},
             "children": [shape("shape-c", "Gamma", 8.0)]}
    return {"schema": "drawing.document", "id": "drawing-fixture", "title": "Fixture Base", "layers": [shape("shape-a", "Alpha", 0.0), shape("shape-b", "Beta", 140.0), group],
            "artboard": {"width": 640.0, "height": 480.0}}


PATCH = ["visible", "locked", "name", "opacity", "blendMode", "booleanOperation", "pathSegments", "textContent", "textSize", "fillRule", "transform", "fill", "stroke", "traceParams", "layer", "fontFamily", "imageKey", "imageWidth", "imageHeight"]
RED = {"kind": "solid", "color": [0.8, 0.1, 0.1, 1.0]}
PEN = {"color": [0.0, 0.0, 0.0, 1.0], "width": 2.0, "cap": "round", "join": "bevel", "dash": [4.0, 2.0]}

#: kind: (scenario directory suffix, scenario id, payload, message code of the outcome)
SCENARIOS = {
    "delete-layers": ("removes", "removes-two-roots-and-skips-a-gone-one", {"targets": ["shape-b", "gone", "shape-c", "shape-a"]}),
    "create-layers": ("inserts", "inserts-into-the-root-and-a-group", {"layers": [{"index": 1, "layer": shape("shape-d", "Delta", 20.0)}, {"parentId": "group-a", "layer": shape("shape-e", "Epsilon", 40.0)}, {"layer": shape("shape-a", "Taken", 60.0)}]}),
    "set-layers-opacity": ("dims", "dims-a-root-and-a-child", {"targets": ["shape-a", "shape-c", "gone"], "opacity": 0.5}),
    "replace-layers-fill": ("recolors", "recolors-two-shapes", {"targets": ["shape-a", "shape-c"], "fill": RED, "fields": []}),
    "replace-layers-stroke": ("adds", "adds-a-dashed-stroke-to-two-shapes", {"targets": ["shape-a", "shape-b"], "stroke": PEN, "fields": []}),
    "set-layers-visible": ("hides", "hides-two-layers", {"targets": ["shape-b", "group-a"], "visible": False}),
    "set-layers-locked": ("locks", "locks-two-layers", {"targets": ["shape-a", "group-a"], "locked": True}),
    "set-layers-blend-mode": ("multiplies", "multiplies-two-layers", {"targets": ["shape-a", "shape-b"], "blendMode": "multiply"}),
}


def expected(kind, payload):
    """The after document and the diff, computed here independently of both implementations."""
    after, delta = before(), {"removed": [], "inserted": [], "moved": [], "modified": []}
    layers = after["layers"]
    child = layers[2]["children"]
    find = {node["id"]: node for node in layers + child}
    if kind == "delete-layers":
        delta["removed"] = [{"id": "shape-b", "index": 1}, {"id": "shape-c", "parentId": "group-a", "index": 0}, {"id": "shape-a", "index": 0}]
        child.clear()
        del layers[:2]
    elif kind == "create-layers":
        first, second = payload["layers"][0]["layer"], payload["layers"][1]["layer"]
        delta["inserted"] = [{"index": 1, "layer": first}, {"parentId": "group-a", "index": 1, "layer": second}]
        layers.insert(1, first)
        child.append(second)
    else:
        wire = VALUES[kind][1]
        for identity in payload["targets"]:
            node = find.get(identity)
            if node is None:
                continue
            patch = {name: None for name in PATCH}
            if wire in ("fill", "stroke"):
                node["attributes"][wire] = payload[wire]
                patch[wire] = {"value": payload[wire]}
            else:
                node[wire] = payload[wire]
                patch[wire] = payload[wire]
            delta["modified"].append({"id": identity, "patch": patch})
    return after, {"schema": None, "id": None, "title": None, "layers": delta, "assets": None, "artboard": None}


def fixture(kind, subset):
    return f"{S}/{subset}/🧪️tests/🧫️fixtures/🧬️mutations/{DIRS[kind]}/{scenario(kind)}"


def scenario(kind):
    return DIRS[kind][: -len(kind)] + SCENARIOS[kind][0]


def fixtures():
    for kind, variant, subset, *_ in LEAVES:
        payload = SCENARIOS[kind][2]
        base = fixture(kind, subset)
        after, diff = expected(kind, payload)
        create(f"{base}/📸️snapshot/⬅️before/🔣️.json", dumped(before()))
        create(f"{base}/📸️snapshot/➡️after/🔣️.json", dumped(after))
        create(f"{base}/🦠️mutation/🔣️.json", dumped({"mutation": camel(variant), **payload}))
        create(f"{base}/🔺️diff/🔣️.json", dumped(diff))
        create(f"{base}/🎯️outcome/🔣️.json", dumped({"status": "applied"}))


def laws():
    rows = []
    for kind, _, subset, *_ in LEAVES:
        base = f"../../../../../{subset}/🧪️tests/🧫️fixtures/🧬️mutations/{DIRS[kind]}/{scenario(kind)}"
        parts = [f'fixture_text!("{base}/{name}/🔣️.json")' for name in ("📸️snapshot/⬅️before", "📸️snapshot/➡️after", "🦠️mutation", "🔺️diff")]
        rows.append(f'        ("{kind}", [{", ".join(parts)}]),\n')
    create(f"{M}/🧪️tests/🧺️list-operations/🦀️.rs", RUST_LAWS.replace("@@CASES@@", "".join(rows)))
    create(f"{M}/🧪️tests/🧺️list-operations/🟦️.ts", type_script_laws())


RUST_LAWS = '''//! 🧺️ Laws of the list leaves over their committed fixtures, the conflict rule and the form commands emit.
use super::*;
use protocol::{ColdMutation, OpBinary, SemanticMutation};
use semio_framework_test_fixtures::fixture_text;

fn cases() -> [(&'static str, [&'static str; 4]); 8] {
    [
@@CASES@@    ]
}

fn read<T: serde::de::DeserializeOwned>(text: &str) -> T {
    serde_json::from_str(text).expect("committed fixture decodes")
}

fn applied(base: &DrawingSnapshot, mutations: &[DrawingMutation]) -> DrawingSnapshot {
    let mut snapshot = base.clone();
    for mutation in mutations {
        crate::text::apply_drawing_mutation(&mut snapshot, mutation).expect("mutation applies");
    }
    snapshot
}

fn codes(mutation: &DrawingMutation, base: &DrawingSnapshot) -> Vec<String> {
    mutation.diff(base).messages().iter().map(|message| message.code.0.to_string()).collect()
}

/// ▶️ Every list leaf carries its committed before to the committed after, with the committed diff.
#[test]
fn committed_vectors_hold() {
    for (kind, [before, after, mutation, diff]) in cases() {
        let (base, mutation): (DrawingSnapshot, DrawingMutation) = (read(before), read(mutation));
        assert_eq!(mutation.semantics().kind, kind);
        assert_eq!(serde_json::to_value(mutation.diff(&base).diff()).unwrap(), read::<serde_json::Value>(diff), "{kind}");
        assert_eq!(applied(&base, std::slice::from_ref(&mutation)), read::<DrawingSnapshot>(after), "{kind}");
        semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
    }
}

/// ↩️ The inverse puts back exactly what changed, former parents and positions included.
#[test]
fn inverses_restore_before() {
    for (kind, [before, _, mutation, _]) in cases() {
        let (base, mutation): (DrawingSnapshot, DrawingMutation) = (read(before), read(mutation));
        let inverse = inverse_drawing_mutation(&base, &mutation).expect("inverse");
        assert_eq!(applied(&applied(&base, std::slice::from_ref(&mutation)), &inverse), base, "{kind}");
    }
}

#[semio_framework_async_macros::async_test]
async fn inverses_sum_to_the_negative_diff() {
    for (_, [before, _, mutation, _]) in cases() {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&read::<DrawingMutation>(mutation), &read::<DrawingSnapshot>(before)).await;
    }
}

/// 🤝️ What is gone is skipped: a list whose layers are all gone changes nothing and is still admitted.
#[test]
fn a_list_whose_layers_are_gone_is_admitted_and_changes_nothing() {
    for (kind, [_, after, mutation, _]) in cases() {
        let mutation: DrawingMutation = read(mutation);
        let mut gone: DrawingSnapshot = read(after);
        if kind != "create-layers" {
            gone.layers = Default::default();
        }
        assert_eq!(codes(&mutation, &gone), ["mutation.no-op"], "{kind}");
        assert!(!drawing_mutation_is_refused(&gone, &mutation), "{kind}");
        assert_eq!(applied(&gone, std::slice::from_ref(&mutation)), gone, "{kind}");
    }
}

/// 🧺️ Single leaves of many layers become one list per value, with the same effect.
#[test]
fn many_layers_are_emitted_as_lists() {
    let base: DrawingSnapshot = read(cases()[0].1[0]);
    let singles: Vec<DrawingMutation> = ["shape-a", "shape-b"].into_iter().flat_map(|id| [
        semio_s_artifact_draw_drawing_style::set_layer_opacity::mutation::set_layer_opacity(id.into(), 0.5),
        semio_s_artifact_draw_drawing_metadata::set_layer_locked::mutation::set_layer_locked(id.into(), true),
    ]).collect();
    let lists = drawing_list_operations(singles.clone());
    assert_eq!(lists.iter().map(|mutation| mutation.semantics().kind).collect::<Vec<_>>(), ["set-layers-opacity", "set-layers-locked"]);
    assert_eq!(applied(&base, &lists), applied(&base, &singles));
    let one = vec![semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer("shape-a".into())];
    assert_eq!(drawing_list_operations(one.clone()), one);
}

/// 🖊️ One stroke field written on layers of different widths is one operation, and every layer keeps its own width.
#[test]
fn a_paint_field_keeps_what_each_layer_holds() {
    use semio_s_artifact_draw_drawing_model::{stroke::{StrokeCap, StrokeJoin}, StrokeStyle};
    let base: DrawingSnapshot = read(cases()[0].1[0]);
    let stroke = |color: [f64; 4], width: f64| Some(StrokeStyle::solid(color, width, StrokeCap::Butt, StrokeJoin::Miter));
    let replace = semio_s_artifact_draw_drawing_style::replace_layer_stroke::mutation::replace_layer_stroke;
    let widths = vec![replace("shape-a".into(), stroke([0.0, 0.0, 0.0, 1.0], 2.0)), replace("shape-b".into(), stroke([0.0, 0.0, 0.0, 0.5], 5.0))];
    let base = applied(&base, &widths);
    let red = vec![replace("shape-a".into(), stroke([1.0, 0.0, 0.0, 1.0], 2.0)), replace("shape-b".into(), stroke([1.0, 0.0, 0.0, 0.5], 5.0))];
    let lists = drawing_paint_lists("strokeColor", &red).expect("one list");
    assert_eq!(lists.len(), 1);
    assert_eq!(applied(&base, &lists), applied(&base, &red));
    let inverse = inverse_drawing_mutation(&base, &lists[0]).expect("inverse");
    assert_eq!(applied(&applied(&base, &lists), &inverse), base);
}

/// ✂️ A long list is cut into operations below the limit that keep every target in order.
#[test]
fn a_long_list_is_cut_by_encoded_bytes() {
    let ids: Vec<String> = (0..8_000).map(|at| format!("layer-{at:032}")).collect();
    let singles: Vec<DrawingMutation> = ids.iter().map(|id| semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(id.as_str().into())).collect();
    let lists = drawing_list_operations(singles);
    assert!(lists.len() > 1);
    assert!(lists.iter().all(|mutation| mutation.encode_op().expect("encodes").len() <= DRAWING_OPERATION_CUT_BYTES));
    let targets: Vec<String> = lists.iter().flat_map(|mutation| drawing_mutation_list_targets(mutation).expect("a list").iter().map(|id| id.to_string_owner())).collect();
    assert_eq!(targets, ids);
}
'''


def type_script_laws():
    lines = ['/** 🧪️ Ajv and Immer (third-party oracles) agree with the committed list vectors and the TypeScript twins. */',
             'import { expect, test } from "bun:test";', 'import { produce } from "immer";', 'import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";',
             'import documentSchema from "../../../🔣️.json";']
    rows = []
    for at, (kind, _, subset, *_) in enumerate(LEAVES):
        leaf = f"../../../../../{subset}/🧬️schema/🧬️mutations/{DIRS[kind]}"
        data = f"../../../../../{subset}/🧪️tests/🧫️fixtures/🧬️mutations/{DIRS[kind]}/{scenario(kind)}"
        lines += [f'import schema{at} from "{leaf}/🧬️schema/🔣️.json";', f'import {{ diff as diff{at} }} from "{leaf}/🔺️diff/🟦️.ts";', f'import {{ inverse as inverse{at} }} from "{leaf}/↩️inverse/🟦️.ts";']
        for name, place in (("before", "📸️snapshot/⬅️before"), ("after", "📸️snapshot/➡️after"), ("mutation", "🦠️mutation"), ("delta", "🔺️diff")):
            lines.append(f'import {name}{at} from "{data}/{place}/🔣️.json";')
        rows.append(f'  {{ kind: "{kind}", schema: schema{at}, diff: diff{at}, inverse: inverse{at}, before: before{at}, after: after{at}, mutation: mutation{at}, delta: delta{at} }},')
    return "\n".join(lines) + "\n\nconst cases = [\n" + "\n".join(rows) + "\n];\n" + TS_LAWS


TS_LAWS = '''
/** 🧹️ A committed diff without the empty lists and unset patch fields the sparse twins never write. */
const sparse = (value: unknown): unknown =>
  Array.isArray(value)
    ? value.map(sparse)
    : typeof value === "object" && value !== null
      ? Object.fromEntries(Object.entries(value).filter(([, entry]) => entry !== null && !(Array.isArray(entry) && entry.length === 0)).map(([key, entry]) => [key, sparse(entry)]))
      : value;

/** 🔮️ The same change written as an Immer recipe over the authored document. */
const oracle = (document: any, mutation: any): any =>
  produce(document, (draft: any) => {
    const group = draft.layers[2];
    const rows = () => [...draft.layers, ...(group?.children ?? [])];
    if (mutation.mutation === "deleteLayers") {
      if (group) group.children = group.children.filter((node: any) => !mutation.targets.includes(node.id));
      draft.layers = draft.layers.filter((node: any) => !mutation.targets.includes(node.id));
    } else if (mutation.mutation === "createLayers") {
      const taken = new Set(rows().map((node: any) => node.id));
      for (const row of mutation.layers.filter((row: any) => !taken.has(row.layer.id))) {
        const list = row.parentId ? rows().find((node: any) => node.id === row.parentId).children : draft.layers;
        list.splice(row.index ?? list.length, 0, row.layer);
      }
    } else {
      const { mutation: _, targets, ...value } = mutation;
      const paint = mutation.mutation === "replaceLayersFill" ? "fill" : mutation.mutation === "replaceLayersStroke" ? "stroke" : undefined;
      for (const node of rows().filter((node: any) => targets.includes(node.id))) {
        if (paint === undefined) Object.assign(node, value);
        else if (value[paint] === undefined) delete node.attributes[paint];
        else node.attributes[paint] = value[paint];
      }
    }
  });

for (const entry of cases) {
  test(`${entry.kind}: schema, diff and Immer agree with the committed vector`, () => {
    const validate = semioSchemaAjvV1({ allErrors: true }).addSchema(documentSchema).compile(entry.schema);
    expect(validate(entry.mutation)).toBe(true);
    expect(validate({ ...entry.mutation, extra: true })).toBe(false);
    expect(oracle(entry.before, entry.mutation)).toEqual(entry.after);
    expect(sparse((entry.diff as any)(entry.mutation, entry.before.layers))).toEqual(sparse({ layers: (entry.delta as any).layers }));
  });
  test(`${entry.kind}: the inverse restores the authored document`, () => {
    let document: any = entry.after;
    for (const step of (entry.inverse as any)(entry.mutation, entry.before.layers)) document = oracle(document, step);
    expect(document).toEqual(entry.before);
  });
}
'''

# endregion 🧫️Fixtures

# region 🔺️Diff

DIFF_RS = '''//! 🧺️ Diff builders of the list leaves: one walk of the base ([`locate_layers`]) places every addressed layer, so a list costs
//! the document once and not once per id. What the base does not hold is skipped, at every participant alike.

use super::*;

/// 🪪️ One layer id.
pub type DrawingLayerId = PagedUtf8<{usize::MAX}>;

/// 🛂️ A target list names at least one layer and none twice.
pub fn drawing_layer_list_invariant(targets: &[&DrawingLayerId]) -> Result<(), &'static str> {
    if targets.is_empty() {
        return Err("a list operation needs at least one target");
    }
    if targets.iter().collect::<BTreeSet<_>>().len() != targets.len() {
        return Err("a target is listed twice");
    }
    Ok(())
}

/// 🎯️ The places of those `targets` that `base` holds, in the order of the list.
pub fn drawing_listed_layers<'a>(base: &'a DrawingSnapshot, targets: &[&DrawingLayerId]) -> Vec<(&'a DrawingLayerId, LayerPlace<'a>)> {
    let wanted: BTreeSet<DrawingLayerId> = targets.iter().map(|id| (*id).clone()).collect();
    let mut places = locate_layers(&base.layers, &wanted);
    targets.iter().filter_map(|id| places.remove_entry(*id)).collect()
}

/// 🌳️ The listed layers no other listed group already takes with it.
pub fn drawing_outermost_layers<'a>(listed: Vec<(&'a DrawingLayerId, LayerPlace<'a>)>) -> Vec<(&'a DrawingLayerId, LayerPlace<'a>)> {
    let chosen: BTreeSet<&DrawingLayerId> = listed.iter().map(|(id, _)| *id).collect();
    listed.into_iter().filter(|(_, place)| !place.ancestors.iter().any(|above| chosen.contains(*above))).collect()
}

/// 🧬️ The ids of `layer` and of everything inside it.
pub fn drawing_subtree_ids<'a>(layer: &'a DrawingLayerNode, ids: &mut BTreeSet<&'a DrawingLayerId>) {
    ids.insert(layer_id(layer));
    if let DrawingLayerNode::Group(group) = layer {
        for child in group.children.iter() {
            drawing_subtree_ids(child, ids);
        }
    }
}

fn group_rows<'a>(layer: &'a DrawingLayerNode, rows: &mut BTreeMap<&'a DrawingLayerId, usize>) {
    if let DrawingLayerNode::Group(group) = layer {
        rows.insert(layer_id(layer), group.children.len());
        for child in group.children.iter() {
            group_rows(child, rows);
        }
    }
}

/// ➖️ One removal per listed layer the base holds; returns how many of the listed layers it holds.
pub fn diff_remove_layers(base: &DrawingSnapshot, targets: &[&DrawingLayerId]) -> (DrawingDiff, usize) {
    let listed = drawing_listed_layers(base, targets);
    let present = listed.len();
    let removed: Vec<DrawingLayerRemoval> = drawing_outermost_layers(listed).into_iter().map(|(id, place)| DrawingLayerRemoval { id: id.to_string_owner(), parent_id: place.ancestors.last().map(|parent| parent.to_string_owner()), index: place.index }).collect();
    let layers = (!removed.is_empty()).then(|| DrawingLayersDelta { removed, ..Default::default() });
    (DrawingDiff { layers, ..Default::default() }, present)
}

/// 🩹️ One patch per listed layer for which `patch` has one; returns how many of the listed layers the base holds.
pub fn diff_patch_layers(base: &DrawingSnapshot, targets: &[&DrawingLayerId], patch: impl Fn(&DrawingLayerNode) -> Option<DrawingLayerPatch>) -> (DrawingDiff, usize) {
    let listed = drawing_listed_layers(base, targets);
    let present = listed.len();
    let modified: Vec<DrawingLayerModification> = listed.into_iter().filter_map(|(id, place)| patch(place.node).map(|patch| DrawingLayerModification { id: id.to_string_owner(), patch })).collect();
    let layers = (!modified.is_empty()).then(|| DrawingLayersDelta { modified, ..Default::default() });
    (DrawingDiff { layers, ..Default::default() }, present)
}

/// ↩️ The layers a list patch changes, grouped by the value each held, in the order the values first appear.
pub fn drawing_layers_by_previous<V: PartialEq + std::fmt::Debug>(base: &DrawingSnapshot, targets: &[&DrawingLayerId], value: impl Fn(&DrawingLayerNode) -> V, changes: impl Fn(&V) -> bool) -> Vec<(Vec<DrawingLayerId>, V)> {
    let mut groups: Vec<(Vec<DrawingLayerId>, V)> = Vec::new();
    let mut printed: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (id, place) in drawing_listed_layers(base, targets) {
        let held = value(place.node);
        if !changes(&held) {
            continue;
        }
        let same = printed.entry(format!("{held:?}")).or_default();
        match same.iter().find(|&&at| groups[at].1 == held) {
            Some(&at) => groups[at].0.push(id.clone()),
            None => {
                same.push(groups.len());
                groups.push((vec![id.clone()], held));
            }
        }
    }
    groups
}

/// 🖌️ The fields a fill list may name.
pub const DRAWING_FILL_FIELDS: [&str; 2] = ["enabled", "rgb"];
/// 🖊️ The fields a stroke list may name.
pub const DRAWING_STROKE_FIELDS: [&str; 11] = ["enabled", "rgb", "width", "cap", "join", "dash", "miterLimit", "dashOffset", "align", "startArrow", "endArrow"];

/// 🔢️ One bit per named field, in the order of `known`.
pub fn drawing_paint_field_mask(known: &[&str], fields: &PagedList<PagedUtf8<{usize::MAX}>, {usize::MAX}>) -> u16 {
    known.iter().enumerate().fold(0, |mask, (at, name)| if fields.iter().any(|field| field.eq_str(name)) { mask | 1 << at } else { mask })
}

fn paint_fields_invariant(known: &[&str], template: bool, fields: &PagedList<PagedUtf8<{usize::MAX}>, {usize::MAX}>) -> Result<(), &'static str> {
    if fields.iter().any(|field| !known.iter().any(|name| field.eq_str(name))) {
        return Err("unknown paint field");
    }
    if !fields.is_empty() && !template {
        return Err("named paint fields need a paint");
    }
    Ok(())
}

/// 🛂️ A fill list names known fields and carries the paint they come from.
pub fn drawing_fill_fields_invariant(template: Option<&semio_s_artifact_draw_drawing_model::FillStyle>, fields: &PagedList<PagedUtf8<{usize::MAX}>, {usize::MAX}>) -> Result<(), &'static str> {
    paint_fields_invariant(&DRAWING_FILL_FIELDS, template.is_some(), fields)
}

/// 🛂️ A stroke list names known fields and carries the paint they come from.
pub fn drawing_stroke_fields_invariant(template: Option<&semio_s_artifact_draw_drawing_model::StrokeStyle>, fields: &PagedList<PagedUtf8<{usize::MAX}>, {usize::MAX}>) -> Result<(), &'static str> {
    paint_fields_invariant(&DRAWING_STROKE_FIELDS, template.is_some(), fields)
}

/// 🖌️ The fill a layer holding `held` gets: `template` as a whole when no field is named, else its own fill (a black one where
/// it has none). `rgb` makes it the template's colour with the alpha of its own solid fill.
pub fn drawing_fill_change(held: Option<&semio_s_artifact_draw_drawing_model::FillStyle>, template: Option<&semio_s_artifact_draw_drawing_model::FillStyle>, fields: &PagedList<PagedUtf8<{usize::MAX}>, {usize::MAX}>) -> Option<semio_s_artifact_draw_drawing_model::FillStyle> {
    use semio_s_artifact_draw_drawing_model::FillStyle;
    if fields.is_empty() {
        return template.cloned();
    }
    if let (true, Some(FillStyle::Solid { color })) = (fields.iter().any(|field| field.eq_str("rgb")), template) {
        let alpha = match held {
            Some(FillStyle::Solid { color }) => color[3],
            _ => 1.0,
        };
        return Some(FillStyle::Solid { color: [color[0], color[1], color[2], alpha] });
    }
    Some(held.cloned().unwrap_or(FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] }))
}

/// 🖊️ The stroke a layer holding `held` gets: `template` as a whole when no field is named, else its own stroke (the default
/// one where it has none) with the named fields taken from `template`. `rgb` keeps the layer's alpha and drops its paint.
pub fn drawing_stroke_change(held: Option<&semio_s_artifact_draw_drawing_model::StrokeStyle>, template: Option<&semio_s_artifact_draw_drawing_model::StrokeStyle>, fields: &PagedList<PagedUtf8<{usize::MAX}>, {usize::MAX}>) -> Option<semio_s_artifact_draw_drawing_model::StrokeStyle> {
    use semio_s_artifact_draw_drawing_model::stroke::{StrokeCap, StrokeJoin};
    if fields.is_empty() {
        return template.cloned();
    }
    let template = template?;
    let mut next = held.cloned().unwrap_or_else(|| semio_s_artifact_draw_drawing_model::StrokeStyle::solid([0.0, 0.0, 0.0, 1.0], 1.0, StrokeCap::Butt, StrokeJoin::Miter));
    for field in fields.iter() {
        match field.to_string_owner().as_str() {
            "rgb" => {
                next.color = [template.color[0], template.color[1], template.color[2], next.color[3]];
                next.paint = None;
            }
            "width" => next.width = template.width,
            "cap" => next.cap = template.cap.clone(),
            "join" => next.join = template.join.clone(),
            "dash" => next.dash = template.dash.clone(),
            "miterLimit" => next.miter_limit = template.miter_limit,
            "dashOffset" => next.dash_offset = template.dash_offset,
            "align" => next.align = template.align.clone(),
            "startArrow" => next.start_arrow = template.start_arrow.clone(),
            "endArrow" => next.end_arrow = template.end_arrow.clone(),
            _ => {}
        }
    }
    Some(next)
}

/// 📥️ One creation of a list: the group it goes into (the root when absent), its position there (the end when absent) and the layer.
pub type DrawingCreation<'a> = (Option<&'a DrawingLayerId>, Option<usize>, &'a DrawingLayerNode);

/// ➕️ The insertions of a list, as if its rows were created one after the other; returns the rows that are accepted. A row whose
/// group is gone or is no group, or whose layer brings an id the drawing holds, is skipped.
pub fn diff_insert_layers(base: &DrawingSnapshot, rows: &[DrawingCreation<'_>]) -> (DrawingDiff, Vec<usize>) {
    let mut wanted = BTreeSet::new();
    for (parent, _, layer) in rows {
        drawing_subtree_ids(layer, &mut wanted);
        wanted.extend(parent.iter().copied());
    }
    let wanted: BTreeSet<DrawingLayerId> = wanted.into_iter().cloned().collect();
    let places = locate_layers(&base.layers, &wanted);
    let mut taken: BTreeSet<&DrawingLayerId> = places.keys().copied().collect();
    let (mut born, mut held) = (BTreeMap::new(), BTreeMap::new());
    let mut highest = BTreeMap::new();
    let (mut inserted, mut accepted): (Vec<DrawingLayerInsertion>, Vec<usize>) = (Vec::new(), Vec::new());
    for (at, (parent, index, layer)) in rows.iter().enumerate() {
        let mut own = BTreeSet::new();
        drawing_subtree_ids(layer, &mut own);
        if own.iter().any(|id| taken.contains(*id)) {
            continue;
        }
        let count = held.get(parent).copied().or_else(|| match parent {
            None => Some(base.layers.len()),
            Some(parent) => born.get(*parent).copied().or_else(|| match places.get(*parent).map(|place| place.node) {
                Some(DrawingLayerNode::Group(group)) => Some(group.children.len()),
                _ => None,
            }),
        });
        let Some(count) = count else { continue };
        let position = index.map_or(count, |index| index.min(count));
        let parent_id = parent.map(|parent| parent.to_string_owner());
        let top = highest.get(parent).copied();
        if top.is_some_and(|top| position <= top) {
            for row in inserted.iter_mut().filter(|row| row.parent_id == parent_id && row.index >= position) {
                row.index += 1;
            }
        }
        highest.insert(*parent, top.map_or(position, |top| if position <= top { top + 1 } else { position }));
        inserted.push(DrawingLayerInsertion { parent_id, index: position, layer: (*layer).clone() });
        held.insert(*parent, count + 1);
        taken.extend(own);
        group_rows(layer, &mut born);
        accepted.push(at);
    }
    let layers = (!inserted.is_empty()).then(|| DrawingLayersDelta { inserted, ..Default::default() });
    (DrawingDiff { layers, ..Default::default() }, accepted)
}

/// 🚦️ The outcome of a list leaf: what is gone is skipped and reported, the list is never refused for it.
pub fn drawing_list_outcome(diff: DrawingDiff, listed: usize, present: usize) -> protocol::MutationOutcome<DrawingDiff> {
    if present == 0 {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("none of the {listed} listed layer(s) can be changed"));
    }
    if diff == DrawingDiff::default() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "no listed layer changes".to_string());
    }
    let outcome = protocol::MutationOutcome::new(diff);
    if present < listed {
        return outcome.warning("mutation.partial", format!("{} of {listed} listed layer(s) are skipped", listed - present));
    }
    outcome
}
'''

# endregion 🔺️Diff

# region 🧺️Lists

LIST_RS = '''//! 🧺️ The list form of what a command emits: single layer leaves of many layers become one list leaf per value, and no list is
//! longer than one operation may be. All of them stay in the one edit of the gesture.

use super::*;
use protocol::OpBinary as _;
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_draw_drawing_metadata::set_layers_locked::mutation::set_layers_locked;
use semio_s_artifact_draw_drawing_metadata::set_layers_visible::mutation::set_layers_visible;
use semio_s_artifact_draw_drawing_structure::create_layers::mutation::{create_layers, DrawingCreatedLayer};
use semio_s_artifact_draw_drawing_structure::delete_layers::mutation::delete_layers;
use semio_s_artifact_draw_drawing_style::replace_layers_fill::mutation::replace_layers_fill;
use semio_s_artifact_draw_drawing_style::replace_layers_stroke::mutation::replace_layers_stroke;
use semio_s_artifact_draw_drawing_style::set_layers_blend_mode::mutation::set_layers_blend_mode;
use semio_s_artifact_draw_drawing_style::set_layers_opacity::mutation::set_layers_opacity;
use std::collections::BTreeSet;

/// 📏️ Most encoded bytes a list is cut at.
pub const DRAWING_OPERATION_CUT_BYTES: usize = 250 * 1024;
const FRAME_BYTES: usize = 1024;
const ROW_BYTES: usize = 8;

type Id = PagedUtf8<{usize::MAX}>;

/// 🎯️ The targets of a list leaf that patches or deletes.
pub fn drawing_mutation_list_targets(mutation: &DrawingMutation) -> Option<&PagedList<Id, {usize::MAX}>> {
    match mutation {
        DrawingMutation::DeleteLayers(list) => Some(&list.targets),
        DrawingMutation::SetLayersOpacity(list) => Some(&list.targets),
        DrawingMutation::ReplaceLayersFill(list) => Some(&list.targets),
        DrawingMutation::ReplaceLayersStroke(list) => Some(&list.targets),
        DrawingMutation::SetLayersVisible(list) => Some(&list.targets),
        DrawingMutation::SetLayersLocked(list) => Some(&list.targets),
        DrawingMutation::SetLayersBlendMode(list) => Some(&list.targets),
        @@others:DeleteLayers,SetLayersOpacity,ReplaceLayersFill,ReplaceLayersStroke,SetLayersVisible,SetLayersLocked,SetLayersBlendMode@@ => None,
    }
}

/// 🩹️ Applies a list leaf in place, with the semantics of its diff.
pub fn drawing_apply_layer_list(snapshot: &mut DrawingSnapshot, mutation: &DrawingMutation) -> Result<(), &'static str> {
    let outcome = <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, snapshot);
    if !outcome.is_applicable(protocol::MergePolicy::default()) {
        return Err("drawing-store.layer-list-refused");
    }
    match outcome.diff().layers.as_ref() {
        Some(delta) => semio_s_artifact_draw_drawing_diff::apply_layers_delta(&mut snapshot.layers, delta).map_err(|_| "drawing-store.layer-list-rejected"),
        None => Ok(()),
    }
}

/// 🏷️ What one single layer patch writes.
#[derive(Debug, PartialEq)]
enum Value {
    Opacity(f64),
    Visible(bool),
    Locked(bool),
    BlendMode(Id),
    Fill(Option<semio_s_artifact_draw_drawing_model::FillStyle>),
    Stroke(Option<semio_s_artifact_draw_drawing_model::StrokeStyle>),
}

/// 🔢️ Which field a value writes: two values of one field on one layer keep their order.
fn field_of(value: &Value) -> u8 {
    match value {
        Value::Opacity(_) => 0,
        Value::Visible(_) => 1,
        Value::Locked(_) => 2,
        Value::BlendMode(_) => 3,
        Value::Fill(_) => 4,
        Value::Stroke(_) => 5,
    }
}

struct Patch {
    value: Value,
    ids: Vec<Id>,
    single: DrawingMutation,
}

/// 🚂️ The run of leaves of one sort that is being collected. Patches of different layers or fields commute, so a run of them is
/// regrouped by value; deletions and creations keep their order.
#[derive(Default)]
struct Run {
    patches: Vec<Patch>,
    values: std::collections::BTreeMap<String, Vec<usize>>,
    patched: BTreeSet<(u8, Id)>,
    deleted: Vec<(Id, DrawingMutation)>,
    created: Vec<DrawingMutation>,
}

fn patch_of(mutation: &DrawingMutation) -> Option<(Value, &Id)> {
    Some(match mutation {
        DrawingMutation::SetLayerOpacity(leaf) => (Value::Opacity(leaf.opacity), &leaf.layer_id),
        DrawingMutation::SetLayerVisible(leaf) => (Value::Visible(leaf.visible), &leaf.layer_id),
        DrawingMutation::SetLayerLocked(leaf) => (Value::Locked(leaf.locked), &leaf.layer_id),
        DrawingMutation::SetLayerBlendMode(leaf) => (Value::BlendMode(leaf.blend_mode.clone()), &leaf.layer_id),
        DrawingMutation::ReplaceLayerFill(leaf) => (Value::Fill(leaf.fill.clone()), &leaf.layer_id),
        DrawingMutation::ReplaceLayerStroke(leaf) => (Value::Stroke(leaf.stroke.clone()), &leaf.layer_id),
        @@others:SetLayerOpacity,SetLayerVisible,SetLayerLocked,SetLayerBlendMode,ReplaceLayerFill,ReplaceLayerStroke@@ => return None,
    })
}

fn encoded(mutation: &DrawingMutation) -> usize {
    mutation.encode_op().map_or(DRAWING_OPERATION_CUT_BYTES, |bytes| bytes.len())
}

/// ✂️ Consecutive parts of `rows` that each stay below the cut; a row too large on its own is a part of its own.
fn cuts<T>(rows: Vec<T>, frame: usize, cost: impl Fn(&T) -> usize) -> Vec<Vec<T>> {
    let (mut parts, mut part, mut bytes) = (Vec::new(), Vec::new(), frame);
    for row in rows {
        let size = cost(&row);
        if !part.is_empty() && bytes + size > DRAWING_OPERATION_CUT_BYTES {
            parts.push(std::mem::take(&mut part));
            bytes = frame;
        }
        bytes += size;
        part.push(row);
    }
    if !part.is_empty() {
        parts.push(part);
    }
    parts
}

fn id_cost(id: &Id) -> usize {
    id.len() + ROW_BYTES
}

impl Run {
    fn flush(&mut self, out: &mut Vec<DrawingMutation>) {
        self.patched.clear();
        self.values.clear();
        for Patch { value, ids, single } in self.patches.drain(..) {
            if ids.len() == 1 {
                out.push(single);
                continue;
            }
            let frame = FRAME_BYTES + encoded(&single);
            for part in cuts(ids, frame, id_cost) {
                out.push(match &value {
                    Value::Opacity(opacity) => set_layers_opacity(part.into(), *opacity),
                    Value::Visible(visible) => set_layers_visible(part.into(), *visible),
                    Value::Locked(locked) => set_layers_locked(part.into(), *locked),
                    Value::BlendMode(mode) => set_layers_blend_mode(part.into(), mode.clone()),
                    Value::Fill(fill) => replace_layers_fill(part.into(), fill.clone(), Default::default()),
                    Value::Stroke(stroke) => replace_layers_stroke(part.into(), stroke.clone(), Default::default()),
                });
            }
        }
        if self.deleted.len() == 1 {
            out.extend(self.deleted.drain(..).map(|(_, single)| single));
        } else {
            let mut seen = BTreeSet::new();
            let ids: Vec<Id> = self.deleted.drain(..).map(|(id, _)| id).filter(|id| seen.insert(id.clone())).collect();
            out.extend(cuts(ids, FRAME_BYTES, id_cost).into_iter().map(|part| delete_layers(part.into())));
        }
        if self.created.len() == 1 {
            out.append(&mut self.created);
        } else {
            let rows: Vec<(usize, DrawingCreatedLayer)> = self.created.drain(..).filter_map(|single| {
                let size = encoded(&single);
                match single {
                    DrawingMutation::CreateLayer(leaf) => Some((size, DrawingCreatedLayer { parent_id: leaf.parent_id, index: leaf.index, layer: leaf.layer })),
                    @@others:CreateLayer@@ => None,
                }
            }).collect();
            out.extend(cuts(rows, FRAME_BYTES, |(size, _)| *size).into_iter().map(|part| create_layers(part.into_iter().map(|(_, row)| row).collect::<Vec<_>>().into())));
        }
    }

    fn take(&mut self, mutation: DrawingMutation, out: &mut Vec<DrawingMutation>) {
        if let Some((value, id)) = patch_of(&mutation) {
            let id = id.clone();
            let key = (field_of(&value), id.clone());
            if !self.deleted.is_empty() || !self.created.is_empty() || self.patched.contains(&key) {
                self.flush(out);
            }
            self.patched.insert(key);
            let same = self.values.entry(format!("{value:?}")).or_default();
            match same.iter().find(|&&at| self.patches[at].value == value) {
                Some(&at) => self.patches[at].ids.push(id),
                None => {
                    same.push(self.patches.len());
                    self.patches.push(Patch { value, ids: vec![id], single: mutation });
                }
            }
            return;
        }
        match &mutation {
            DrawingMutation::DeleteLayer(leaf) => {
                if !self.patches.is_empty() || !self.created.is_empty() {
                    self.flush(out);
                }
                let id = leaf.layer_id.clone();
                self.deleted.push((id, mutation));
            }
            DrawingMutation::CreateLayer(_) => {
                if !self.patches.is_empty() || !self.deleted.is_empty() {
                    self.flush(out);
                }
                self.created.push(mutation);
            }
            @@others:DeleteLayer,CreateLayer@@ => {
                self.flush(out);
                cut_transform(mutation, out);
            }
        }
    }
}

/// ✂️ The transform lists are cut like the others; their format is unchanged. Commands list no layer together with a group that
/// holds it, so no layer moves twice across a cut.
fn cut_transform(mutation: DrawingMutation, out: &mut Vec<DrawingMutation>) {
    let targets = match &mutation {
        DrawingMutation::DragLayers(leaf) => &leaf.targets,
        DrawingMutation::RotateLayers(leaf) => &leaf.targets,
        DrawingMutation::ScaleLayers(leaf) => &leaf.targets,
        @@others:DragLayers,RotateLayers,ScaleLayers@@ => return out.push(mutation),
    };
    if FRAME_BYTES + targets.iter().map(id_cost).sum::<usize>() <= DRAWING_OPERATION_CUT_BYTES {
        return out.push(mutation);
    }
    for part in cuts(targets.iter().cloned().collect(), FRAME_BYTES, id_cost) {
        out.push(match &mutation {
            DrawingMutation::DragLayers(leaf) => drag_layers(part.into(), leaf.dx, leaf.dy),
            DrawingMutation::RotateLayers(leaf) => rotate_layers(part.into(), leaf.pivot_x, leaf.pivot_y, leaf.angle),
            DrawingMutation::ScaleLayers(leaf) => scale_layers(part.into(), leaf.pivot_x, leaf.pivot_y, leaf.scale_x, leaf.scale_y),
            @@others:DragLayers,RotateLayers,ScaleLayers@@ => return,
        });
    }
}

/// 🖌️ The one list a paint field written on many layers is published as: each layer keeps what the field does not name, so
/// layers of different widths, dashes or alphas need one operation. `singles` are the single leaves of the layers that change.
/// `None` for another field, a single layer or a removed paint; [`drawing_list_operations`] serves those.
pub fn drawing_paint_lists(field: &str, singles: &[DrawingMutation]) -> Option<Vec<DrawingMutation>> {
    let name = match field {
        "fillColor" | "strokeColor" => "rgb",
        "fillEnabled" | "strokeEnabled" => "enabled",
        "strokeWidth" => "width",
        "strokeCap" => "cap",
        "strokeJoin" => "join",
        "strokeDash" => "dash",
        "strokeMiterLimit" => "miterLimit",
        "strokeDashOffset" => "dashOffset",
        "strokeAlign" => "align",
        "strokeStartArrow" => "startArrow",
        "strokeEndArrow" => "endArrow",
        _ => return None,
    };
    if singles.len() < 2 {
        return None;
    }
    let ids = singles.iter().map(|single| match single {
        DrawingMutation::ReplaceLayerFill(leaf) => Some(leaf.layer_id.clone()),
        DrawingMutation::ReplaceLayerStroke(leaf) => Some(leaf.layer_id.clone()),
        @@others:ReplaceLayerFill,ReplaceLayerStroke@@ => None,
    }).collect::<Option<Vec<Id>>>()?;
    let frame = FRAME_BYTES + encoded(&singles[0]);
    let named = || PagedList::from(vec![Id::from(name)]);
    match &singles[0] {
        DrawingMutation::ReplaceLayerFill(first) => {
            let paint = first.fill.clone()?;
            Some(cuts(ids, frame, id_cost).into_iter().map(|part| replace_layers_fill(part.into(), Some(paint.clone()), named())).collect())
        }
        DrawingMutation::ReplaceLayerStroke(first) => {
            let paint = first.stroke.clone()?;
            Some(cuts(ids, frame, id_cost).into_iter().map(|part| replace_layers_stroke(part.into(), Some(paint.clone()), named())).collect())
        }
        @@others:ReplaceLayerFill,ReplaceLayerStroke@@ => None,
    }
}

/// 🧺️ What a command publishes for `mutations`: one layer keeps its single leaf, several of one sort become lists, and no list
/// exceeds one operation.
pub fn drawing_list_operations(mutations: Vec<DrawingMutation>) -> Vec<DrawingMutation> {
    let mut out = Vec::with_capacity(mutations.len());
    let mut run = Run::default();
    for mutation in mutations {
        run.take(mutation, &mut out);
    }
    run.flush(&mut out);
    out
}
'''

LIST_TS = '''/** 🧺️ The shared tree operations of the list mutations: what a list addresses is found in one walk, what is gone is skipped. */

export interface LayerRow {
  id: string;
  children?: LayerRow[];
  [field: string]: unknown;
}

export interface CreatedLayer {
  parentId?: string;
  index?: number;
  layer: LayerRow;
}

export interface LayerPlace {
  node: LayerRow;
  index: number;
  parents: string[];
}

/** 🗺️ The place of every layer of the tree by id. */
export function locateLayers(layers: readonly LayerRow[], parents: string[] = [], places = new Map<string, LayerPlace>()): Map<string, LayerPlace> {
  layers.forEach((node, index) => {
    places.set(node.id, { node, index, parents });
    if (node.children) locateLayers(node.children, [...parents, node.id], places);
  });
  return places;
}

/** 🎯️ The places of the listed layers the tree holds, in list order. */
export function listedLayers(layers: readonly LayerRow[], targets: readonly string[]): LayerPlace[] {
  const places = locateLayers(layers);
  return targets.flatMap((id) => places.get(id) ?? []);
}

/** ➖️ The listed layers no other listed group already takes with it. */
export function removedLayers(layers: readonly LayerRow[], targets: readonly string[]): LayerPlace[] {
  const listed = listedLayers(layers, targets);
  const chosen = new Set(listed.map((place) => place.node.id));
  return listed.filter((place) => !place.parents.some((parent) => chosen.has(parent)));
}

const canonical = (value: unknown): string =>
  JSON.stringify(value ?? null, (_, entry) => (entry !== null && typeof entry === "object" && !Array.isArray(entry) ? Object.fromEntries(Object.entries(entry).sort(([left], [right]) => (left < right ? -1 : 1))) : entry));
const same = (left: unknown, right: unknown): boolean => canonical(left) === canonical(right);

const STROKE_DEFAULT = { color: [0, 0, 0, 1], width: 1, cap: "butt", join: "miter" };
const FILL_DEFAULT = { kind: "solid", color: [0, 0, 0, 1] };

/** 🖊️ The paint a layer holding `held` gets: `template` as a whole when no field is named, else its own paint (the default one
 * where it has none) with the named fields taken from `template`. `rgb` keeps the layer's alpha. */
export function paintChange(kind: "fill" | "stroke", held: unknown, template: unknown, fields: readonly string[]): unknown {
  if (fields.length === 0) return template;
  const source = template as Record<string, any>;
  const own = held as Record<string, any> | undefined;
  const next: Record<string, any> = { ...(own ?? (kind === "fill" ? FILL_DEFAULT : STROKE_DEFAULT)) };
  for (const field of fields) {
    if (field === "enabled") continue;
    if (field === "rgb") {
      const alpha = kind === "stroke" ? next.color[3] : own?.kind === "solid" ? own.color[3] : 1;
      const color = [...source.color.slice(0, 3), alpha];
      if (kind === "fill") return { kind: "solid", color };
      next.color = color;
      delete next.paint;
    } else if (source[field] === undefined) delete next[field];
    else next[field] = source[field];
  }
  return next;
}

/** 🩹️ The listed layers whose value differs from `next`. */
export function changedLayers(layers: readonly LayerRow[], targets: readonly string[], value: (node: LayerRow) => unknown, next: (held: unknown) => unknown): LayerRow[] {
  return listedLayers(layers, targets).map((place) => place.node).filter((node) => !same(value(node), next(value(node))));
}

/** ↩️ The changed layers grouped by the value each held, in the order the values first appear. */
export function layersByPrevious<V>(layers: readonly LayerRow[], targets: readonly string[], value: (node: LayerRow) => V, next: (held: unknown) => unknown): Array<[string[], V]> {
  const groups = new Map<string, [string[], V]>();
  for (const node of changedLayers(layers, targets, value, next)) {
    const held = value(node);
    const key = canonical(held);
    const group = groups.get(key);
    if (group) group[0].push(node.id);
    else groups.set(key, [[node.id], held]);
  }
  return [...groups.values()];
}

const subtree = (node: LayerRow): LayerRow[] => [node, ...(node.children ?? []).flatMap(subtree)];

/** ➕️ The insertions at their after addresses, as if the rows were created one after the other, and the roots they add. */
export function insertLayers(layers: readonly LayerRow[], rows: readonly CreatedLayer[]) {
  const taken = new Set<string>();
  const held = new Map<string | undefined, number>([[undefined, layers.length]]);
  for (const node of layers.flatMap(subtree)) {
    taken.add(node.id);
    if (node.children) held.set(node.id, node.children.length);
  }
  const inserted: Array<{ parentId?: string; index: number; layer: LayerRow }> = [];
  const born = new Set<string>();
  const roots: string[] = [];
  for (const row of rows) {
    const own = subtree(row.layer);
    const count = held.get(row.parentId);
    if (count === undefined || own.some((node) => taken.has(node.id))) continue;
    const index = Math.min(row.index ?? count, count);
    for (const earlier of inserted) if (earlier.parentId === row.parentId && earlier.index >= index) earlier.index += 1;
    inserted.push({ ...(row.parentId === undefined ? {} : { parentId: row.parentId }), index, layer: row.layer });
    held.set(row.parentId, count + 1);
    if (row.parentId === undefined || !born.has(row.parentId)) roots.push(row.layer.id);
    for (const node of own) {
      taken.add(node.id);
      born.add(node.id);
      if (node.children) held.set(node.id, node.children.length);
    }
  }
  return { inserted, roots };
}
'''

# endregion 🧺️Lists

# region 🔗️Registration


def enum_variants(source):
    body = source[source.index("pub enum DrawingMutation {"):]
    return re.findall(r"^\s+(\w+)\(\1\),", body[: body.index("\n}")], re.M)


def mounts():
    split = {"replace-layers-fill": "🖌️paint", "replace-layers-stroke": "🖌️paint", "set-layers-opacity": "✨️compositing", "set-layers-blend-mode": "✨️compositing"}
    for subset, crate in (("🧱️structure", ""), ("🎨️style", "🖌️paint"), ("🎨️style", "✨️compositing"), ("🏷️metadata", "")):
        blocks, names = "", []
        for kind, _, owner, *_ in LEAVES:
            if owner != subset or split.get(kind, "") != crate:
                continue
            path = f"{'../' if crate else ''}🧬️schema/🧬️mutations/{DIRS[kind]}"
            names.append(snake(kind))
            blocks += (f'#[path = "."]\npub mod {snake(kind)} {{\n    #[path = "{path}/🔺️diff/🦀️.rs"]\n    pub mod diff;\n    #[path = "{path}/↩️inverse/🦀️.rs"]\n    pub mod inverse;\n'
                       f'    #[path = "{path}/🦠️mutation/🦀️.rs"]\n    pub mod mutation;\n}}\n')
        root = f"{S}/{subset}{'/' + crate if crate else ''}/🦀️.rs"
        edit(root, "//#endregion 🪢️TaxonomyMounts", blocks + "//#endregion 🪢️TaxonomyMounts")
        if crate:
            library = "semio_s_artifact_draw_drawing_style_" + crate.split("️")[-1]
            edit(f"{S}/{subset}/🦀️.rs", f"pub use {library}::{{", f"pub use {library}::{{{', '.join(names)}, ")
    for subset in ("🎨️style", "🏷️metadata"):
        cargo = f"{S}/{subset}/📦️packages/🦀️rust/Cargo.toml"
        if "semio-framework-value-persistent" not in (read(cargo) or ""):
            edit(cargo, "semio-framework-value = { workspace = true }\n", "semio-framework-value = { workspace = true }\nsemio-framework-value-persistent = { workspace = true }\n")
    edit(f"{DIFF}/🦀️.rs", "/// ✏️ Replaces only the path geometry facet.\n", '#[path = "🧺️layer-lists/🦀️.rs"]\nmod layer_lists;\npub use layer_lists::*;\n\n/// ✏️ Replaces only the path geometry facet.\n')
    create(f"{DIFF}/🧺️layer-lists/🦀️.rs", DIFF_RS)
    create(f"{M}/🧺️list-operations/🦀️.rs", spelled(LIST_RS))
    create(f"{M}/🧺️list-operations/🟦️.ts", LIST_TS)


def aggregate():
    path = f"{M}/🦀️.rs"
    present = enum_variants(read(path))
    others = [name for name in present if name not in VARIANTS]
    tags = {name: present.index(name) if name in present else len(others) + at for at, name in enumerate(VARIANTS)}
    edit(path, "}\n//#endregion 🔖️Mutations", "".join(f"    {name}({name}),\n" for name in VARIANTS) + "}\n//#endregion 🔖️Mutations")
    edit(path, "];\n//#endregion 🔖️Kinds", "".join(f'    "{leaf[0]}",\n' for leaf in LEAVES) + "];\n//#endregion 🔖️Kinds")
    uses = ""
    for kind, variant, subset, *_ in LEAVES:
        uses += f"use semio_s_artifact_draw_drawing_{subset.split('️')[-1]}::{snake(kind)}::mutation::{variant};\n"
    edit(path, "//#region 🔖️Apply\n", uses + '#[path = "🧺️list-operations/🦀️.rs"]\nmod list_operations;\npub use list_operations::*;\n#[cfg(test)]\n#[path = "🧪️tests/🧺️list-operations/🦀️.rs"]\nmod list_operation_laws;\n\n//#region 🔖️Apply\n')
    listed = " | ".join(f'"{leaf[0]}"' for leaf in LEAVES)
    edit(f"{M}/🧪️tests/🔬️unit/🦀️.rs", '"drag-layers" | "rotate-layers" | "scale-layers" => "layers",', f'"drag-layers" | "rotate-layers" | "scale-layers" | {listed} => "layers",')
    return tags


def surfaces():
    ts = f"{M}/🟦️.ts"
    imports = "".join(f'import type {{ {variant} }} from "../../../{subset}/🧬️schema/🧬️mutations/{DIRS[kind]}/🦠️mutation/🟦️.ts";\n' for kind, variant, subset, *_ in LEAVES)
    edit(ts, 'import type { DrawingLayerNode } from "../🟦️.ts";\n', 'import type { DrawingLayerNode } from "../🟦️.ts";\n' + imports)
    union = "".join(f'\n  | ({{ mutation: "{camel(name)}" }} & {name})' for name in VARIANTS)
    edit(ts, "&RemoveImageAsset);", "&RemoveImageAsset)" + union + ";")

    graphql = f"{M}/🔗️.graphql"
    edit(graphql, "  | DragPathPoints\n", "  | DragPathPoints\n" + "".join(f"  | {name}\n" for name in VARIANTS))
    types = "\n# 🧺️ Mirror the list leaves of the `structure`, `style` and `metadata` subsets; what the drawing no longer holds is skipped.\n"
    types += "type DrawingCreatedLayer { parentId: String index: Int layer: DrawingLayerNode! }\n"
    fields = {"delete-layers": "targets: [String!]!", "create-layers": "layers: [DrawingCreatedLayer!]!", "set-layers-opacity": "targets: [String!]! opacity: Float!",
              "replace-layers-fill": "targets: [String!]! fill: FillStyle fields: [String!]!", "replace-layers-stroke": "targets: [String!]! stroke: StrokeStyle fields: [String!]!", "set-layers-visible": "targets: [String!]! visible: Boolean!",
              "set-layers-locked": "targets: [String!]! locked: Boolean!", "set-layers-blend-mode": "targets: [String!]! blendMode: String!"}
    types += "".join(f"type {variant} {{ {fields[kind]} }}\n" for kind, variant, *_ in LEAVES)
    source = read(graphql)
    if "type DrawingCreatedLayer" not in source:
        files[graphql] = source + (types.replace("\n", "\r\n") if "\r\n" in source else types)
        changed.add(graphql)

    path = f"{M}/🔣️.json"
    value = document(path)
    for kind, _, subset, *_ in LEAVES:
        entry = {"$ref": schema_id(subset, kind)}
        if entry not in value["oneOf"]:
            value["oneOf"].append(entry)
    rewrite(path, value)

    value = document(INDEX)
    ordered = list(value["documents"]) == sorted(value["documents"])
    for kind, _, subset, *_ in LEAVES:
        value["documents"][schema_id(subset, kind)] = f"{leaf_path(kind)}/🧬️schema/🔣️.json"
    if ordered:
        value["documents"] = dict(sorted(value["documents"].items()))
    rewrite(INDEX, value)

    value = document(f"{S}/🔣️.json")
    for subset in ("structure", "style", "metadata"):
        note = value["subsets"][subset]["note"]
        added = ", ".join(kind for kind, _, owner, *_ in LEAVES if owner.endswith(subset))
        if added not in note:
            value["subsets"][subset]["note"] = f"{note} Lists: {added}."
    rewrite(f"{S}/🔣️.json", value)


def catalogs():
    for subset in ("🧱️structure", "🎨️style", "🏷️metadata"):
        path = f"{S}/{subset}/🔮️oracles/🔣️.json"
        value = document(path)
        short = subset.split("️")[-1]
        catalog, manifest = value["mutationCatalogs"][0], value["mutationManifests"][0]
        if subset == "🧱️structure" and not any(oracle["id"] == "immer-drawing-layer-lists" for oracle in value["oracles"]):
            twin = next(oracle for oracle in document(f"{S}/🎨️style/🔮️oracles/🔣️.json")["oracles"] if oracle["id"] == "immer-drawing-group-isolation-edit")
            note = "An independent Immer recipe performs each list change on the authored document and its inverse back."
            value["oracles"].append({**twin, "id": "immer-drawing-layer-lists", "capabilities": ["drawing-layer-lists"], "notes": note, "rationale": note})
        for kind, variant, owner, *_ in LEAVES:
            if owner != subset or kind in catalog["kinds"]:
                continue
            catalog["kinds"].append(kind)
            catalog["vectors"].append({"mutationId": kind, "sourceMutationDirectoryName": DIRS[kind], "mutationDirectoryName": DIRS[kind], "scenarios": [{"id": SCENARIOS[kind][1], "directoryName": scenario(kind)}]})
            manifest["mutations"].append({"id": kind, "capability": f"drawing-1-{short}-mutate", "payloadSchema": "🧬️schema/🔣️.json", "outcomes": ["applied", "no-op", "rejected"],
                                          "productionDispatch": {"operation": kind, "bridgeVersion": 1, "variant": variant},
                                          "oracleRequirements": [{"capability": "drawing-layer-lists", "qualifyingKind": "third-party-library", "oracle": "immer-drawing-layer-lists"}],
                                          "carriers": ["svg"], "invariants": {"local": ["listed-layers-only"], "enclosing": ["unrelated-layer-fields-preserved"]},
                                          "notes": "Layers the drawing no longer holds are skipped; the Immer twin checks the complete document and the inverse."})
        rewrite(path, value)


GRAMMAR = [
    ("delete-layers", ["string-list"]), ("create-layers", ["created-layers"]), ("set-layers-opacity", ["string-list", "number"]), ("replace-layers-fill", ["string-list", "fill-block?", "string-list"]),
    ("replace-layers-stroke", ["string-list", "stroke-block?", "string-list"]), ("set-layers-visible", ["string-list", "bool"]), ("set-layers-locked", ["string-list", "bool"]), ("set-layers-blend-mode", ["string-list", "text"]),
]


def lower_camel(name):
    head, *rest = name.split("-")
    return head + "".join(part.title() for part in rest)


def grammars():
    spaced = lambda name: name.replace("-", " ")

    def semio(term):
        return term

    def g4(term):
        return lower_camel(term.rstrip("?")) + ("?" if term.endswith("?") else "")

    def ebnf(term):
        return f"[ {spaced(term[:-1])} ]" if term.endswith("?") else spaced(term)

    path = f"{TEXT}/📖️.grammar.semio"
    edit(path, "/ set-layer-fill-rule\n", "/ set-layer-fill-rule\n     / " + " / ".join(kind for kind, _ in GRAMMAR) + "\n")
    edit(path, 'set-layer-visible = "set-layer-visible" SP id SP bool\n', 'set-layer-visible = "set-layer-visible" SP id SP bool\n'
         + "".join(f'{kind} = "{kind}" SP ' + " SP ".join(semio(term) for term in terms) + "\n" for kind, terms in GRAMMAR)
         + 'created-layers = "[" created-layer* "]"\ncreated-layer = opt-id SP opt-number SP layer\n')
    path = f"{TEXT}/🅰️.g4"
    edit(path, "| setLayerFillRule ;\n", "| setLayerFillRule | " + " | ".join(lower_camel(kind) for kind, _ in GRAMMAR) + " ;\n")
    edit(path, "setLayerVisible: 'set-layer-visible' SP id SP bool ;\n", "setLayerVisible: 'set-layer-visible' SP id SP bool ;\n"
         + "".join(f"{lower_camel(kind)}: '{kind}' SP " + " SP ".join(g4(term) for term in terms) + " ;\n" for kind, terms in GRAMMAR)
         + "createdLayers: '[' createdLayer* ']' ;\ncreatedLayer: optId SP optNumber SP layer ;\n")
    path = f"{TEXT}/🔤️.ebnf"
    source = read(path)
    if "delete layers" not in source:
        end = "\r\n" if "\r\n" in source else "\n"
        start = source.find(end + "mutation = ")
        stop = source.find(";" + end, start)
        if start < 0 or stop < 0:
            missing.append(f"{path}: the mutation rule is not found")
        else:
            rules = "".join(f"     | {spaced(kind)}{end}" for kind, _ in GRAMMAR)
            body = "".join(f"{spaced(kind)} = '{kind}', space, " + ", space, ".join(ebnf(term) for term in terms) + f" ;{end}" for kind, terms in GRAMMAR)
            body += f"created layers = '[', {{ created layer }}, ']' ;{end}created layer = opt id, space, opt number, space, layer ;{end}"
            files[path] = source[:stop].rstrip() + end + rules + "     ;" + end + body + source[stop + 1 + len(end):]
            changed.add(path)
    else:
        placed.append(path)


def host():
    digest = f"{HOST}/🔏️digest/🧾️mutation-digest/🦀️.rs"
    source = read(digest)
    numbers = dict(re.findall(r"DrawingMutation::(\w+)\(_\) => (\d+),", source))
    highest = max(int(number) for name, number in numbers.items() if name not in VARIANTS)
    patterns = " | ".join(f"DrawingMutation::{name}(_)" for name in VARIANTS if name != "CreateLayers")
    edit(digest, "    pub fn variant(mutation: &DrawingMutation) -> u8 {\n        match mutation {\n", "    pub fn variant(mutation: &DrawingMutation) -> u8 {\n        match mutation {\n"
         + "".join(f"            DrawingMutation::{name}(_) => {numbers.get(name, highest + 1 + at)},\n" for at, name in enumerate(VARIANTS)))
    edit(digest, "                DrawingMutation::DragPathPoints(value) => {\n                    self.credit.source_vec(&value.targets)?;\n",
         "                DrawingMutation::CreateLayers(value) => {\n                    self.credit.source_vec(&value.layers)?;\n                    self.credit.scalar_usize(digest, 2, value.layers.len(), cx)?;\n                    self.phase = 2;\n                }\n"
         "                " + patterns + " => {\n                    let targets = semio_s_artifact_draw_drawing_mutations::drawing_mutation_list_targets(mutation).ok_or(\"drawing-store.mutation-target-owner\")?;\n"
         "                    self.credit.source_vec(targets)?;\n                    self.credit.scalar_usize(digest, 2, targets.len(), cx)?;\n                    self.phase = 2;\n                }\n"
         "                DrawingMutation::DragPathPoints(value) => {\n                    self.credit.source_vec(&value.targets)?;\n")
    edit(digest, "            DrawingMutation::DragPathPoints(value) => {\n                if let Some(target) = value.targets.get(self.segment_index) {\n",
         f"            {patterns} => {{\n"
         "                let targets = semio_s_artifact_draw_drawing_mutations::drawing_mutation_list_targets(mutation).ok_or(\"drawing-store.mutation-target-owner\")?;\n"
         "                if let Some(target) = targets.get(self.segment_index) {\n                    if !self.credit.observe_owned_string(digest, 3, target, false, cx)? { return Ok(false); }\n                    self.segment_index += 1;\n                    return Ok(false);\n                }\n"
         "                if self.phase != 2 { return self.finish(digest, cx); }\n                match mutation {\n"
         "                    DrawingMutation::SetLayersOpacity(value) => self.credit.scalar_f64(digest, 4, value.opacity, cx)?,\n"
         "                    DrawingMutation::SetLayersVisible(value) => self.credit.observe(digest, 4, &[u8::from(value.visible)], cx)?,\n"
         "                    DrawingMutation::SetLayersLocked(value) => self.credit.observe(digest, 4, &[u8::from(value.locked)], cx)?,\n"
         "                    DrawingMutation::SetLayersBlendMode(value) => { if !self.credit.observe_owned_string(digest, 4, &value.blend_mode, true, cx)? { return Ok(false); } }\n"
         "                    DrawingMutation::ReplaceLayersFill(value) => {\n                        if !self.fill.get_or_insert_with(DrawingFillDigestAuthority::new).step(value.fill.as_ref(), digest, &mut self.credit, cx)? { return Ok(false); }\n                        self.credit.observe(digest, 5, &semio_s_artifact_draw_drawing_diff::drawing_paint_field_mask(&semio_s_artifact_draw_drawing_diff::DRAWING_FILL_FIELDS, &value.fields).to_le_bytes(), cx)?;\n                        self.fill = None;\n                    }\n"
         "                    DrawingMutation::ReplaceLayersStroke(value) => {\n                        if !self.stroke.get_or_insert_with(DrawingStrokeDigestAuthority::new).step(value.stroke.as_ref(), digest, &mut self.credit, cx)? { return Ok(false); }\n                        self.credit.observe(digest, 5, &semio_s_artifact_draw_drawing_diff::drawing_paint_field_mask(&semio_s_artifact_draw_drawing_diff::DRAWING_STROKE_FIELDS, &value.fields).to_le_bytes(), cx)?;\n                        self.stroke = None;\n                    }\n"
         "                    DrawingMutation::DeleteLayers(_) => {}\n                    " + others("DeleteLayers", "SetLayersOpacity", "ReplaceLayersFill", "ReplaceLayersStroke", "SetLayersVisible", "SetLayersLocked", "SetLayersBlendMode") + " => unreachable!(\"only list mutations are digested here\"),\n                }\n                self.phase = 3;\n                Ok(false)\n            }\n"
         "            DrawingMutation::CreateLayers(value) => {\n                let Some(row) = value.layers.get(self.segment_index) else { return self.finish(digest, cx) };\n                match self.phase {\n"
         "                    2 => {\n                        self.credit.observe(digest, 3, &[u8::from(row.parent_id.is_some())], cx)?;\n                        self.phase = if row.parent_id.is_some() { 3 } else { 4 };\n                    }\n"
         "                    3 => { if self.credit.observe_owned_string(digest, 4, row.parent_id.as_ref().ok_or(\"drawing-store.digest-parent-missing\")?, false, cx)? { self.phase = 4; } }\n"
         "                    4 => {\n                        self.credit.observe(digest, 5, &[u8::from(row.index.is_some())], cx)?;\n                        if let Some(index) = row.index { self.credit.scalar_usize(digest, 6, index, cx)?; }\n                        self.phase = 5;\n                    }\n"
         "                    _ => {\n                        if self.layer.get_or_insert_with(DrawingLayerDigestAuthority::new).step(&row.layer, digest, &mut self.credit, cx)? {\n                            self.layer = None;\n                            self.segment_index += 1;\n                            self.phase = 2;\n                        }\n                    }\n"
         "                }\n                Ok(false)\n            }\n"
         "            DrawingMutation::DragPathPoints(value) => {\n                if let Some(target) = value.targets.get(self.segment_index) {\n")
    edit(digest, "        DrawingMutation::SetArtboard(_) => None,\n",
         "        DrawingMutation::SetArtboard(_) => None,\n        DrawingMutation::CreateLayers(value) => value.layers.first().map(|row| semio_s_artifact_draw_drawing_model::layer_id(&row.layer)),\n"
         f"        {patterns} => semio_s_artifact_draw_drawing_mutations::drawing_mutation_list_targets(mutation).and_then(|targets| targets.first()),\n")

    step = f"{HOST}/🪜️candidate-step/🦀️.rs"
    every = " | ".join(f"DrawingMutation::{name}(_)" for name in VARIANTS)
    edit(step, "                self.apply_selection_transform(source, mutation)?;\n                self.overlay.as_mut().ok_or(\"drawing-store.mutation-overlay-missing\")?.commit(source)?;\n                self.phase = DrawingMutationCandidatePhase::Complete;\n                cx.consume_fuel(1);\n                return Ok(false);\n            }\n",
         "                self.apply_selection_transform(source, mutation)?;\n                self.overlay.as_mut().ok_or(\"drawing-store.mutation-overlay-missing\")?.commit(source)?;\n                self.phase = DrawingMutationCandidatePhase::Complete;\n                cx.consume_fuel(1);\n                return Ok(false);\n            }\n"
         f"            {every} => {{\n                semio_s_artifact_draw_drawing_mutations::drawing_apply_layer_list(source, mutation)?;\n                self.overlay.as_mut().ok_or(\"drawing-store.mutation-overlay-missing\")?.commit(source)?;\n                self.phase = DrawingMutationCandidatePhase::Complete;\n                cx.consume_fuel(1);\n                return Ok(false);\n            }}\n")
    edit(step, "            DrawingMutation::ImportImageAsset(_) | DrawingMutation::RemoveImageAsset(_) => {\n                unreachable!(",
         f"            {every} => {{\n                unreachable!(\"list mutations apply their diff before scalar mutation\")\n            }}\n            DrawingMutation::ImportImageAsset(_) | DrawingMutation::RemoveImageAsset(_) => {{\n                unreachable!(")


# endregion 🔗️Registration

# region 🎮️Commands

CUT_DRAG_LAW = '''
/// ✋️ Alt copies every layer of a drag that left as several operations, and moves no original.
#[test]
fn an_alt_drag_cut_into_several_operations_copies_every_layer() {
    use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
    let original = document();
    let ids: Vec<String> = original.layers.iter().map(|layer| semio_s_artifact_draw_drawing_model::layer_id(layer).to_string_owner()).collect();
    assert!(ids.len() >= 2);
    let mut session = semio_s_artifact_draw_drawing_editor_tool::DrawingSession::new("selectDirect", "cut-drag");
    session.identity_cancel = Some(semio_framework_job::CancelToken::root_now());
    let admission = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "cut-drag".into(), operation_id: 1, generation: 1, canonical_base_revision: [1; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation, authoring_seed: "cut-drag".into() };
    let part = |id: &String| semio_s_artifact_draw_drawing_transform::drag_layers::mutation::drag_layers(vec![id.as_str().into()].into(), 5.0, 0.0);
    let mut emit = semio_plugin::Emit::mutations(ids.iter().map(part).collect());
    dragged(&original, &mut session, &admission, true, &mut emit).expect("copies");
    let mut after = original.clone();
    for mutation in &emit.artifact_mutations {
        semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after, mutation).expect("applies");
    }
    assert_eq!(after.layers.len(), original.layers.len() + ids.len());
    for id in &ids {
        assert_eq!(find_drawing_layer(&after, id), find_drawing_layer(&original, id), "the original stays");
    }
}
'''

REBASE_IMPORT = '''/// 📥️ An additive import against the current drawing: a lost or closed parent becomes the root, positions are clamped.
pub fn rebase_import(current:&DrawingSnapshot,mutations:&[DrawingMutation])->PublicationResult<DrawingMutation>{
 let created=mutations.iter().flat_map(created_layers).map(|layer|layer_base(layer).id.to_string_owner()).collect::<BTreeSet<_>>();
 let mut added=BTreeMap::<Option<String>,usize>::new();
 let mut settle=|parent:Option<String>,index:Option<usize>|->(Option<String>,Option<usize>){
  if parent.as_ref().is_some_and(|parent|created.contains(parent)){return (parent,index);}
  let (target,length)=match room(current,parent.as_deref()){Some(length)=>(parent.clone(),length),None=>(None,current.layers.len())};
  let count=added.entry(target.clone()).or_default();
  let index=index.map(|index|index.min(length+*count));
  *count+=1;
  (target,index)
 };
 let mut steps=Vec::with_capacity(mutations.len());
 for (at,mutation) in mutations.iter().enumerate(){
  match mutation{
   DrawingMutation::CreateLayer(create)=>{
    let (target,index)=settle(parent_of(create),create.index);
    steps.push(if target==parent_of(create)&&index==create.index{PublicationStep::Keep(at)}else{PublicationStep::New(readdressed(create,target,index))});
   }
   DrawingMutation::CreateLayers(list)=>{
    let mut readdressed_any=false;
    let rows=list.layers.iter().map(|row|{
     let parent=row.parent_id.as_ref().map(|parent|parent.to_string_owner());
     let (target,index)=settle(parent.clone(),row.index);
     readdressed_any|=target!=parent||index!=row.index;
     DrawingCreatedLayer{parent_id:target.map(Into::into),index,layer:row.layer.clone()}
    }).collect::<Vec<_>>();
    steps.push(if readdressed_any{PublicationStep::New(create_layers(rows.into()))}else{PublicationStep::Keep(at)});
   }
   @@UNCREATING@@=>steps.push(PublicationStep::Keep(at)),
  }
 }
 PublicationResult{mutations:steps,effects:None,selection:None}
}
'''


def commands():
    wrap = lambda path, old, new, count=1: edit(path, old, new, count)
    wrap(f"{C}/🌫️set-selected-opacity/🦀️.rs", "Ok(Emit::mutations(operations))", f"Ok(Emit::mutations({LISTS}(operations)))")
    wrap(f"{C}/🧵️patch-layers/🦀️.rs", "    Ok(Emit::mutations(operations))\n", f"    Ok(Emit::mutations(semio_s_artifact_draw_drawing_mutations::drawing_paint_lists(&payload.field, &operations).unwrap_or_else(|| {LISTS}(operations))))\n")
    wrap(f"{C}/🖨️paste-style/🦀️.rs", "Emit::mutations(operations) }", f"Emit::mutations({LISTS}(operations)) }}")
    wrap(f"{C}/✂️delete-selection/🦀️.rs", "else {Emit::mutations(mutations)};", f"else {{Emit::mutations({LISTS}(mutations))}};")
    wrap(f"{C}/🎛️edit-selection/🦀️.rs", "Emit::mutations(mutations)", f"Emit::mutations({LISTS}(mutations))", 4)
    wrap(f"{C}/🖼️artboard/🦀️.rs", "Ok(Emit::mutations(plan_size(doc.snapshot, &payload.dimension, payload.value)?))", f"Ok(Emit::mutations({LISTS}(plan_size(doc.snapshot, &payload.dimension, payload.value)?)))")
    wrap(f"{C}/🖼️artboard/🦀️.rs", "Ok(Emit::mutations(plan_fit(doc.snapshot)?))", f"Ok(Emit::mutations({LISTS}(plan_fit(doc.snapshot)?)))")
    wrap(f"{C}/🤏️canvas-pinch/🦀️.rs", "        leaves.extend(appearance_leaves(doc.snapshot, &names, matrix, scaling));\n        leaves\n", f"        leaves.extend(appearance_leaves(doc.snapshot, &names, matrix, scaling));\n        {LISTS}(leaves)\n")
    wrap(f"{E}/📋️clipboard/🧵️job/🦀️.rs", "Emit::mutations(std::mem::take(&mut workspace.mutations))", f"Emit::mutations({LISTS}(std::mem::take(&mut workspace.mutations)))")
    wrap(f"{C}/📥️import-document/🧵️admission/📖️pdf/🦀️.rs", " emit.artifact_mutations.extend(add_layers(layers));\n", f" emit.artifact_mutations.extend(add_layers(layers));\n emit.artifact_mutations={LISTS}(std::mem::take(&mut emit.artifact_mutations));\n")
    wrap(TOOL, "Emit::commit_transaction(transaction, mutations);", f"Emit::commit_transaction(transaction, {LISTS}(mutations));")
    place = f"{C}/🎛️edit-selection/🧵️region-job/🧭️place/🦀️.rs"
    wrap(place, "fn create_layers(layers: Vec<(Option<String>, usize, DrawingLayerNode)>) -> impl Iterator<Item = DrawingMutation> {\n    layers.into_iter().map(|(parent, index, node)| create(parent.as_deref(), index, node))\n}",
         f"fn create_layers(layers: Vec<(Option<String>, usize, DrawingLayerNode)>) -> Vec<DrawingMutation> {{\n    {LISTS}(layers.into_iter().map(|(parent, index, node)| create(parent.as_deref(), index, node)).collect())\n}}")
    wrap(place, "    ids.iter().map(|id| delete(id)).collect()\n", f"    {LISTS}(ids.iter().map(|id| delete(id)).collect())\n")

    panel = f"{C}/🎛️edit-selection/🎚️panel/🦀️.rs"
    one = "Some(drag.targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>())),\n"
    every = "Some(emit.artifact_mutations.iter().flat_map(|mutation| match mutation { DrawingMutation::DragLayers(part) => part.targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>(), " + others("DragLayers") + " => Vec::new() }).collect::<Vec<_>>())),\n"
    wrap(panel, "drag.dx, drag.dy], " + one, "drag.dx, drag.dy], " + every)
    wrap(panel, "    let mut emit = Emit::mutations(mutations);\n    if let Some(world) = world", f"    let mut emit = Emit::mutations({LISTS}(mutations));\n    if let Some(world) = world")
    admitted = D + "/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🚦️admit-edit/🦀️.rs"
    wrap(admitted, "    for mutation in mutations {\n        lengths.push(", f"    for mutation in &{LISTS}(mutations.to_vec()) {{\n        lengths.push(")
    after_step_c()
    law = f"{C}/🎛️edit-selection/🎚️panel/🧪️tests/🔬️unit/🦀️.rs"
    if "fn an_alt_drag_cut_into_several_operations_copies_every_layer" not in (read(law) or ""):
        source = read(law)
        files[law] = source + (CUT_DRAG_LAW.replace("\n", "\r\n") if "\r\n" in source else CUT_DRAG_LAW)
        changed.add(law)
    owners = f"{E}/🖐️gesture-owners/🦀️.rs"
    wrap(owners, "            DrawingMutation::UpdatePathGeometry(update) => matches!(find(",
         "            DrawingMutation::CreateLayers(list) => list.layers.iter().all(|row| find(&semio_s_artifact_draw_drawing_model::layer_base(&row.layer).id.to_string_owner()).is_some()),\n            DrawingMutation::UpdatePathGeometry(update) => matches!(find(")
    scripts = f"{D.rsplit('/🗿️artifacts', 1)[0]}/📦️packages/🟦️typescript/📜️script.ts"
    listed = 'join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧪️drag-path-points/🟦️.ts"), '
    wrap(scripts, listed, listed + 'join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧺️list-operations/🟦️.ts"), ')

    rebase = f"{E}/🔀️rebase/🦀️.rs"
    wrap(rebase, "use semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer;\n",
         "use semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer;\nuse semio_s_artifact_draw_drawing_structure::create_layers::mutation::{create_layers,DrawingCreatedLayer};\n")
    wrap(rebase, "/// 📦️ The same creation at another address; copies that one layer.\n",
         "/// 🌱️ The layers a mutation creates.\nfn created_layers(mutation:&DrawingMutation)->Vec<&DrawingLayerNode>{\n match mutation{\n  DrawingMutation::CreateLayer(create)=>vec![create.layer.as_ref()],\n  DrawingMutation::CreateLayers(list)=>list.layers.iter().map(|row|row.layer.as_ref()).collect(),\n  " + uncreating() + "=>Vec::new(),\n }\n}\n/// 📦️ The same creation at another address; copies that one layer.\n")
    start = " let own=mutations.iter().filter_map("
    source = read(rebase)
    at = source.find(start)
    if at >= 0:
        stop = source.index(".collect::<BTreeSet<_>>();", at)
        files[rebase] = source[:at] + " let own=mutations.iter().flat_map(created_layers).map(|layer|layer_base(layer).id.to_string_owner())" + source[stop:]
        changed.add(rebase)
    elif " let own=mutations.iter().flat_map(created_layers)" not in source:
        missing.append(f"{rebase}: the ids a mutation list creates are not found")
    readdressed_lists = (
         "  DrawingMutation::CreateLayers(list) if list.layers.iter().any(|row|row.parent_id.as_ref().map(|parent|parent.to_string_owner()).as_deref()==parent)=>{\n"
         "   let rows=list.layers.iter().map(|row|{\n    if row.parent_id.as_ref().map(|parent|parent.to_string_owner()).as_deref()!=parent{return row.clone();}\n    let row=DrawingCreatedLayer{parent_id:target.map(Into::into),index:Some(next),layer:row.layer.clone()};\n    next+=1;\n    row\n   }).collect::<Vec<_>>();\n"
         "   PublicationStep::New(create_layers(rows.into()))\n  }\n")
    listed_arm(rebase, r"\s*=>\s*PublicationStep::Keep\(index\),", readdressed_lists)
    source = read(rebase)
    if REBASE_IMPORT.replace("@@UNCREATING@@", uncreating()) not in source.replace("\r\n", "\n"):
        start = source.find("/// 📥️ An additive import against the current drawing")
        stop = source.find("#[cfg(test)]", start)
        if start < 0 or stop < 0:
            missing.append(f"{rebase}: rebase_import is not found")
        else:
            body = REBASE_IMPORT.replace("@@UNCREATING@@", uncreating()) + "\n"
            files[rebase] = source[:start] + (body.replace("\n", "\r\n") if "\r\n" in source else body) + source[stop:]
            changed.add(rebase)


# endregion 🎮️Commands


def after_step_c():
    """🔁️ The set `after-step-c`: what edits files of step C (section D3 of `🧵️plan-regions.md`). Skipped while they are not there."""
    region = f"{C}/🎛️edit-selection/🧵️region-job/🧭️place/🔁️republish/🦀️.rs"
    if read(region) is None:
        return skipped.append("after-step-c: region job republish of lists (run `apply-list-operations.py apply after-step-c` once step C is in)")
    wrap(region, "                DrawingMutation::DeleteLayer(value) => planned.deleted.push(value.layer_id.to_string_owner()),\n",
         "                DrawingMutation::DeleteLayer(value) => planned.deleted.push(value.layer_id.to_string_owner()),\n"
         "                DrawingMutation::DeleteLayers(list) => planned.deleted.extend(list.targets.iter().map(|target| target.to_string_owner())),\n"
         "                DrawingMutation::CreateLayers(list) => {\n                    for row in list.layers.iter() {\n                        let at = planned.drafts.len();\n"
         "                        planned.drafts.push(Draft { node: row.layer.clone(), owner: *owners.get(at)?, anchor: *anchors.get(at)? });\n                    }\n                }\n")
    if ARMS.search(read(region)):
        decide(region, rest)


ARMS = re.compile(r"DrawingMutation::\w+\([^)]*\)(?:\s*\|\s*DrawingMutation::\w+\([^)]*\)){3,}")


def listed(match):
    return re.findall(r"DrawingMutation::(\w+)", match.group(0))


def listed_arm(path, follows, insert):
    """Puts `insert` before the one explicit arm of `path` whose text goes on with `follows` (a pattern)."""
    source = read(path)
    found = [match for match in ARMS.finditer(source) if re.match(follows, source[match.end():])]
    if len(found) != 1:
        return missing.append(f"{path}: {len(found)} explicit arms before {follows!r}")
    text = insert.replace("\n", "\r\n") if "\r\n" in source else insert
    if text in source:
        return placed.append(path)
    at = source.rfind("\n", 0, found[0].start()) + 1
    files[path] = source[:at] + text + source[at:]
    changed.add(path)


def decide(path, takes):
    """Names the new events in the explicit arms of `path`: `takes(names, after)` says whether an arm takes them."""
    source = read(path)
    if source is None:
        return missing.append(f"{path}: the file is missing")
    out, last, seen = [], 0, 0
    for match in ARMS.finditer(source):
        names, after = listed(match), source[match.end(): match.end() + 160]
        seen += 1
        new = [name for name in VARIANTS if name not in names]
        if not new or not takes(names, after):
            continue
        out.append(source[last: match.end()] + "|" + pattern(new))
        last = match.end()
    if not seen:
        return missing.append(f"{path}: no explicit arm, apply explicit-mutation-arms first")
    if out:
        files[path] = "".join(out) + source[last:]
        changed.add(path)
    else:
        placed.append(path)


def rest(names, after):
    """An arm takes the new events unless it is the `true` side of a two-sided match (a `true` arm that closes its match is none)."""
    return not re.match(r"\s*=>\s*true\b(?!\s*\})", after)


def steps(names, after):
    """The candidate steps: the new events apply in place like the transforms, and arms after that step never see them."""
    if re.match(r"\s*=>\s*true\b", after):
        return "DuplicateLayer" in names
    applied_earlier = re.match(r"\s*=>\s*\{\s*(self\.apply_selection_transform|unreachable!)", after) or re.match(r"\s*=>\s*\{\}\s*\}\s*let address = self\.primary", after)
    return not applied_earlier and rest(names, after)


def decisions():
    hosted = f"{D}/🔨️modules/🏠️host/🧰️owned"
    decide(f"{E}/🔀️rebase/🦀️.rs", rest)
    decide(f"{hosted}/🧩️mutation-candidate/🦀️.rs", rest)
    decide(f"{hosted}/🔏️digest/🧾️mutation-digest/🦀️.rs", lambda names, after: "drawing_mutation_target_owner" not in after and rest(names, after))
    decide(f"{hosted}/🪜️candidate-step/🦀️.rs", steps)
    decide(f"{M}/🧳️retained/↩️inverse/🦀️.rs", rest)
    decide(f"{M}/🧳️retained/🔺️decision/🦀️.rs", rest)

    images = f"{E}/🔀️rebase/🖼️images/🦀️.rs"
    listed_arm(images, r"\s*=>\s*return true,", "   DrawingMutation::CreateLayers(list)=>return list.layers.iter().all(|row|match row.layer.as_ref(){DrawingLayerNode::Image(image)=>current.assets.get(&image.image_key).is_some()||added(&image.image_key.to_string_owner()),_=>true}),\n")
    decide(images, rest)
    edit(images, "use semio_s_artifact_draw_drawing_mutations::DrawingMutation;\n", "use semio_s_artifact_draw_drawing_mutations::DrawingMutation;\nuse semio_s_artifact_draw_drawing_structure::create_layers::mutation::create_layers;\n")
    edit(images, "  let DrawingMutation::CreateLayer(create)=mutation else{return step;};\n", RENAMED_LIST + "  let DrawingMutation::CreateLayer(create)=mutation else{return step;};\n")

    context = f"{D}/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs"
    listed_arm(context, r"\s*=>\s*None,", "        DrawingMutation::CreateLayers(list) => list.layers.iter().map(|row| layer_id(&row.layer).to_string()).collect(),\n")
    decide(context, rest)
    edit(context, "    let created = mutations.iter().filter_map(|mutation| match mutation {\n        DrawingMutation::CreateLayer(create) => Some(layer_id(&create.layer).to_string()),\n",
         "    let created = mutations.iter().flat_map(|mutation| match mutation {\n        DrawingMutation::CreateLayer(create) => vec![layer_id(&create.layer).to_string()],\n")
    source = read(context)
    arm = next((match for match in ARMS.finditer(source) if re.match(r"\s*=> None,", source[match.end():])), None)
    if arm:
        files[context] = source[: arm.end()] + source[arm.end():].replace("=> None,", "=> Vec::new(),", 1)
        changed.add(context)

    session = f"{D}/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs"
    source = read(session)
    start, stop = source.find("    for mutation in emit.artifact_mutations.iter_mut() {"), source.find("/// 🪆️ The ids from the top level down")
    if "let mut land = |" not in source:
        if start < 0 or stop < 0 or "DrawingMutation::CreateLayer(create)" not in source[start:stop]:
            missing.append(f"{session}: the placement in the entered group is not found")
        else:
            body = ENTERED.replace("@@UNCREATING@@", uncreating())
            files[session] = source[:start] + (body.replace("\n", "\r\n") if "\r\n" in source else body) + source[stop:]
            changed.add(session)


RENAMED_LIST = """  if let DrawingMutation::CreateLayers(list)=mutation{
   let rows=list.layers.iter().map(|row|{
    let mut row=row.clone();
    let id=semio_s_artifact_draw_drawing_model::layer_base(&row.layer).id.to_string_owner();
    match renamed.get(&id){
     Some(free)=>{if let DrawingLayerNode::Image(image)=row.layer.as_mut(){image.base.id=free.clone().into();}selected.push(free.clone());}
     None=>selected.push(id),
    }
    row
   }).collect::<Vec<_>>();
   return PublicationStep::New(create_layers(rows.into()));
  }
"""

ENTERED = """    let mut land = |parent: &mut Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>, at: &mut Option<usize>, layer: &mut DrawingLayerNode| {
        if parent.is_some() { return; }
        *parent = Some(group.as_str().into());
        *at = Some(index);
        index += 1;
        if world != [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] {
            let base = semio_s_artifact_draw_drawing_model::layer_base_mut(layer);
            let placed = semio_s_artifact_draw_drawing_geometry::multiply(inverse, semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform));
            base.transform = semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(placed);
        }
    };
    for mutation in emit.artifact_mutations.iter_mut() {
        match mutation {
            DrawingMutation::CreateLayer(create) => land(&mut create.parent_id, &mut create.index, &mut create.layer),
            DrawingMutation::CreateLayers(list) => {
                let mut rows = list.layers.iter().cloned().collect::<Vec<_>>();
                for row in &mut rows {
                    land(&mut row.parent_id, &mut row.index, &mut row.layer);
                }
                list.layers = rows.into();
            }
            @@UNCREATING@@ => {}
        }
    }
}

"""


def others(*taken):
    """Every event of the tree but `taken`: the explicit arm that stands where a catch-all would."""
    return pattern([name for name in enum_variants(read(f"{M}/🦀️.rs")) if name not in taken])


def spelled(source):
    """`source` with every `@@others:A,B@@` written out."""
    return re.sub(r"@@others:([\w,]*)@@", lambda match: others(*match.group(1).split(",")), source)


def main(argv):
    mode = argv[0] if argv else "check"
    only = argv[1:]
    if mode not in ("check", "apply") or only not in ([], ["after-step-c"]):
        sys.exit("usage: apply-list-operations.py check|apply [after-step-c]")
    indexed = "pub fn locate_layers" in (read(f"{DIFF}/🩹️apply-delta/🦀️.rs") or "")
    phase_b = "admit_edit(&emit.artifact_mutations)?;" in (read(f"{C}/🎛️edit-selection/🎚️panel/🦀️.rs") or "")
    if not indexed or not phase_b:
        sys.exit(f"apply-list-operations is batch 0: it is written against the tree after all of phase B and the shared rows, and can only be checked or applied there "
                 f"(missing: {', '.join(name for name, there in (('phase B', phase_b), ('`locate_layers` of apply-index.py', indexed)) if not there)}). `check-all-plans.py` checks it in that order.")
    if only:
        after_step_c()
    else:
        tags = aggregate()
        leaves(tags)
        fixtures()
        laws()
        mounts()
        surfaces()
        catalogs()
        grammars()
        host()
        commands()
        decisions()
    if missing:
        print("\n".join(missing))
        sys.exit(1)
    if mode == "apply":
        for path in sorted(changed):
            target = os.path.join(ROOT, path)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, "w", encoding="utf-8", newline="") as handle:
                handle.write(files[path])
    print(f"{mode}: {len(changed)} files {'written' if mode == 'apply' else 'would change'}, {len(placed)} edits already in place" + "".join(f"; skipped {name}" for name in skipped))


main(sys.argv[1:])
