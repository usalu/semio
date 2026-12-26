import sys, os, re
root = sys.argv[1] + "/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
def sub(path, old, new, count=1):
    s = open(root + path).read()
    assert s.count(old) == count, (path, old[:80], s.count(old))
    open(root + path, "w").write(s.replace(old, new))

M = "🧭️app-manifest/🦀️.rs"
# plumbing leaves menu, palette and search
for command, english, german in [("patchObject", "Patch Object", "Objekt aktualisieren"), ("patchSelection", "Patch Selection", "Auswahl aktualisieren"), ("dragAnnotation", "Drag Annotation", "Bemaßung oder Notiz ziehen")]:
    sub(M, f'.app_command("{command}", LocalizedLabel::native("{english}", "{german}"), "document", semio_plugin::ActionKind::Mutation)',
           f'.command(CommandDefinition::bounded_catalog("{command}", LocalizedLabel::native("{english}", "{german}"), "document", ActionKind::Mutation).with_in_palette(false))')
for action in ["setCamera", "setProjectionParam"]:
    s = open(root + M).read()
    at = s.index(f'ActionDefinition::new("{action}"')
    end = s.index("\n", at)
    line = s[at:end]
    assert line.endswith("))"), line
    open(root + M, "w").write(s[:at] + line[:-1] + ".in_palette(false))" + s[end:])

# arguments a person is asked for
sub(M, '''/// ▦ The grid steps as the choices of `setGridStep`.''', '''/// 🔢️ A number a person is asked for, starting at `first`, in `unit` and shown in `shown` (the unit times `factor`).
fn cad_number(id: &str, label: LocalizedLabel, first: f64, unit: Option<&str>, shown: Option<(&str, f64)>) -> ActionArgDef {
    let mut schema = ArgSchema::number(None, None, None, false);
    if let ArgSchema::Number { unit: stored, display_unit, display_factor, .. } = &mut schema {
        *stored = unit.map(str::to_string);
        *display_unit = shown.map(|(name, _)| name.to_string());
        *display_factor = shown.map(|(_, factor)| factor);
    }
    ActionArgDef::with_schema(id, label, schema).default_value(&first).required()
}

/// 📝️ A text a person is asked for.
fn cad_text(id: &str, english: &str, german: &str) -> ActionArgDef {
    ActionArgDef::text(id, LocalizedLabel::native(english, german)).required()
}

/// 🔭️ The projections `setProjection` offers, each as `field:value` of the viewport's projection.
const CAD_PROJECTION_WORDS: [(&str, &str, &str); 17] = [
    ("perspectiveKind:threePoint", "Perspective, 3-point", "Perspektive, 3-Punkt"),
    ("perspectiveKind:twoPoint", "Perspective, 2-point", "Perspektive, 2-Punkt"),
    ("perspectiveKind:onePoint", "Perspective, 1-point", "Perspektive, 1-Punkt"),
    ("perspectiveKind:curvilinear", "Perspective, curvilinear", "Perspektive, kurvilinear"),
    ("orthographicView:plan", "Plan", "Grundriss"),
    ("orthographicView:top", "Top", "Draufsicht"),
    ("orthographicView:bottom", "Bottom", "Untersicht"),
    ("orthographicView:front", "Front", "Vorderansicht"),
    ("orthographicView:back", "Back", "Rückansicht"),
    ("orthographicView:left", "Left", "Ansicht links"),
    ("orthographicView:right", "Right", "Ansicht rechts"),
    ("axonometricVariant:isometric", "Isometric", "Isometrie"),
    ("axonometricVariant:dimetric", "Dimetric", "Dimetrie"),
    ("axonometricVariant:trimetric", "Trimetric", "Trimetrie"),
    ("obliqueVariant:cabinet", "Oblique, cabinet", "Schrägprojektion, Kabinett"),
    ("obliqueVariant:cavalier", "Oblique, cavalier", "Schrägprojektion, Kavalier"),
    ("obliqueVariant:military", "Oblique, military", "Schrägprojektion, Militär"),
];

/// ▦ The grid steps as the choices of `setGridStep`.''')

sub(M, '''            .command_args("loadRawRequest", cad_file_drop_args())''', '''            .command_args("loadRawRequest", cad_file_drop_args())
            .action_args("translateSelection", vec![cad_number("dx", LocalizedLabel::native("Along X (m)", "Entlang X (m)"), 1.0, Some("m"), None), cad_number("dy", LocalizedLabel::native("Along Y (m)", "Entlang Y (m)"), 0.0, Some("m"), None), cad_number("dz", LocalizedLabel::native("Along Z (m)", "Entlang Z (m)"), 0.0, Some("m"), None)])
            .action_args("rotateSelection", vec![cad_number("angle", LocalizedLabel::native("Angle (°)", "Winkel (°)"), std::f64::consts::FRAC_PI_2, Some("rad"), Some(("°", 180.0 / std::f64::consts::PI))), cad_number("ax", LocalizedLabel::native("Axis X", "Achse X"), 0.0, None, None), cad_number("ay", LocalizedLabel::native("Axis Y", "Achse Y"), 0.0, None, None), cad_number("az", LocalizedLabel::native("Axis Z", "Achse Z"), 1.0, None, None)])
            .action_args("scaleSelection", vec![cad_number("sx", LocalizedLabel::native("Factor X", "Faktor X"), 2.0, None, None), cad_number("sy", LocalizedLabel::native("Factor Y", "Faktor Y"), 2.0, None, None), cad_number("sz", LocalizedLabel::native("Factor Z", "Faktor Z"), 2.0, None, None)])
            .action_args("setProjection", vec![cad_view_choice("value", LocalizedLabel::native("Projection", "Projektion"), &CAD_PROJECTION_WORDS)])
            .action_args("setSunAzimuth", vec![cad_number("value", LocalizedLabel::native("Azimuth (°)", "Azimut (°)"), 180.0, Some("°"), None)])
            .action_args("setSunElevation", vec![cad_number("value", LocalizedLabel::native("Elevation (°)", "Höhe (°)"), 45.0, Some("°"), None)])
            .action_args("setSunIntensity", vec![cad_number("value", LocalizedLabel::native("Intensity", "Intensität"), 1.0, None, None)])
            .command_args("renameNode", vec![cad_text("value", "Name", "Name")])
            .command_args("patchAnnotation", vec![cad_text("value", "Text", "Text")])
            .command_args("renameConstructionPlane", vec![cad_text("value", "Name", "Name")])
            .command_args("renameLayer", vec![cad_text("value", "Name", "Name")])
            .command_args("setLayerColor", vec![ActionArgDef::with_schema("value", LocalizedLabel::native("Colour", "Farbe"), ActionArgDef::plain_string(Some(ArgFormat::Color))).default_value(&"#3b82f6").required()])
            .command_args("setLayerMaterial", vec![ActionArgDef::select("value", LocalizedLabel::native("Material", "Material"), semio_s_artifact_cad_cad_model::snapshot::CAD_MATERIALS.iter().map(|material| ActionArgOption::new(material.id, LocalizedLabel::native(material.label_en, material.label_de))).collect()).required()])
            .command_args("setLayerHidden", vec![ActionArgDef::toggle("hidden", LocalizedLabel::native("Hidden", "Verborgen")).default_value(&true).required()])
            .command_args("setLayerLocked", vec![ActionArgDef::toggle("locked", LocalizedLabel::native("Locked", "Gesperrt")).default_value(&true).required()])
            .command_args("moveLayer", vec![cad_view_choice("offset", LocalizedLabel::native("Direction", "Richtung"), &[("-1", "Up", "Nach oben"), ("1", "Down", "Nach unten")])])''')
sub(M, "use semio_plugin::{ActionArgDef, ", "use semio_plugin::{ArgFormat, ArgSchema, ActionArgDef, ")

C = "⌨️command-from-action/🦀️.rs"
s = open(root + C).read()
a = s.index('"setProjection" => CadCommand::SetProjection(')
b = s.index('"setProjectionParam" =>', a)
block = s[a:b]
new = block.replace('field: str_field("field"),', 'field: str_field("field").or_else(|| projection_choice().map(|(field, _)| field)),').replace('value_str: args.and_then(|value| value.get("value")).and_then(semio_framework_value::DslValue::as_str).map(String::from),', 'value_str: projection_choice().filter(|_| str_field("field").is_none()).map(|(_, value)| value).or_else(|| str_field("value")),')
assert new != block
s = s[:a] + new + s[b:]
s = s.replace('offset: f64_field("offset").unwrap_or(0.0) }),', 'offset: f64_field("offset").or_else(|| str_field("offset").and_then(|offset| offset.parse().ok())).unwrap_or(0.0) }),')
s = s.replace('field: str_field("field").unwrap_or_default(), value: value_string(), delta: f64_field("delta") }),', 'field: str_field("field").unwrap_or_else(|| "text".to_string()), value: value_string(), delta: f64_field("delta") }),', 1) if '"patchAnnotation" => CadCommand::PatchAnnotation(patch_annotation::PatchAnnotation { annotation_id: str_field("annotationId").unwrap_or_default(), field: str_field("field").unwrap_or_default()' in s else s
open(root + C, "w").write(s)

K = "🧰️kit/🦀️.rs"
sub(K, '''/// 🗂️ The node `element` hangs on.''', '''/// 🎯️ The entry a command means: `named`, else the selected one of `known`, else the only one there is. With none there, or
/// several and none selected, the refusal tells the person which.
pub fn cad_target<'a>(named: &str, selected: &[String], known: impl Iterator<Item = &'a str>) -> Result<String, Fault> {
    if !named.is_empty() {
        return Ok(named.to_string());
    }
    let known: Vec<&str> = known.collect();
    if let Some(id) = selected.iter().find(|id| known.contains(&id.as_str())) {
        return Ok(id.clone());
    }
    match known.as_slice() {
        [only] => Ok((*only).to_string()),
        [] => Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.command.nothing-there"), "the document holds nothing this command changes")),
        _ => Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.command.choose-one"), "several entries could be meant")),
    }
}

/// 🗂️ The node `element` hangs on.''')

F = "📣️fault-notices/🦀️.rs"
s = open(root + F).read()
a = s.index('    ("cad.edit.nothing-selected",')
s = s[:a] + '''    ("cad.command.choose-one", "There are several. Select the one you mean in the artifact panel and run this again.", "Es gibt mehrere. Wähle im Artefaktbereich das gemeinte aus und führe den Befehl erneut aus."),
    ("cad.command.nothing-there", "There is nothing of this kind in the document yet.", "Im Dokument gibt es noch nichts dieser Art."),
    ("cad.command.unchanged", "Nothing was changed: it is already so.", "Nichts wurde geändert: Es ist bereits so."),
''' + s[a:]
s = re.sub(r"(CAD_IMPORT_NOTICE_TEXTS: \[\(&str, &str, &str\); )(\d+)", lambda m: m.group(1) + str(int(m.group(2)) + 3), s)
open(root + F, "w").write(s)

R = "🧵️retained-command-tools/🦀️.rs"
sub(R, '''fn cad_retained_reduce(input''', '''/// 🖱️ Gestures and panel plumbing: what they leave unchanged is nothing a person has to be told.
const CAD_GESTURE_TOOL_IDS: [&str; 10] = ["dragAnnotation", "patchCadPlayReference", "patchObject", "patchSelection", "engagementSubmit", "engagementPossibleSelect", "worldPointerDown", "worldPointerUp", "worldToolPick", "applyTransformation"];

/// 📣️ An edit a person asked for that changes nothing ends in a notice, never in silence.
fn told_when_unchanged(command_id: &str, mut emit: Emit<CadMutation, CadConfigMutation, NoDraftMutation>, view: Option<&semio_plugin::ViewModel>) -> Emit<CadMutation, CadConfigMutation, NoDraftMutation> {
    let edits = CAD_RETAINED_ARTIFACT_TOOL_IDS.contains(&command_id) && !CAD_GESTURE_TOOL_IDS.contains(&command_id);
    let silent = emit.artifact_mutations.is_empty() && emit.child_preparations.is_empty() && emit.config_mutations.is_empty() && emit.window_config_mutations.is_empty() && emit.effects.is_empty();
    if let Some(view) = view.filter(|_| edits && silent) {
        let notices = semio_framework::fault_notice_definitions(<CadPlayApp as ArtifactEditor>::fault_notices());
        if let Some(message) = semio_framework::fault_notice_text(&notices, "cad.command.unchanged", None, view.terminology, view.locale) {
            emit.effects.push(semio_framework::kernel::Effect::Notify { message });
        }
    }
    emit
}

fn cad_retained_reduce(input''')
sub(R, '''    let emit = semio_s_artifact_cad_cad_kit::cad_admit_emit(snapshot, &doc.children, emit)?;
    Ok((emit, ctx.next_window_transient.take()))''', '''    let emit = semio_s_artifact_cad_cad_kit::cad_admit_emit(snapshot, &doc.children, emit)?;
    let emit = told_when_unchanged(command_id, emit, input.context.and_then(|context| context.view_state.as_deref()));
    Ok((emit, ctx.next_window_transient.take()))''')

def use_kit(path, name):
    s = open(root + path).read()
    lines = s.split("\n")
    for i, line in enumerate(lines):
        if line.startswith("use semio_s_artifact_cad_cad_kit::{"):
            lines[i] = line.replace("kit::{", "kit::{" + name + ", ", 1)
            break
    else:
        at = next(i for i, l in enumerate(lines) if l.startswith("use "))
        lines.insert(at, f"use semio_s_artifact_cad_cad_kit::{name};")
    open(root + path, "w").write("\n".join(lines))

N = "🎮️commands/🕸️node/🦀️.rs"
sub(N, '''    pub fn handle(payload: &RenameNode, _doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        if payload.node_id.is_empty() || payload.value.is_empty() {
            return Ok(Emit::default());
        }
        Ok(Emit::mutations(vec![CadMutation::RenameNode(RenameNodeMutation { node_id: payload.node_id.clone(), new_label: payload.value.clone() })]))''', '''    pub fn handle(payload: &RenameNode, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let node_id = cad_target(&payload.node_id, &runtime_of(cfg, &ctx.window_transient).selected_node_ids, doc.snapshot.nodes.iter().map(|node| node.id.as_str()))?;
        if payload.value.is_empty() || doc.snapshot.nodes.iter().any(|node| node.id == node_id && node.label == payload.value) {
            return Ok(Emit::default());
        }
        Ok(Emit::mutations(vec![CadMutation::RenameNode(RenameNodeMutation { node_id, new_label: payload.value.clone() })]))''')
use_kit(N, "cad_target")

A = "🎮️commands/🗒️annotation/🦀️.rs"
sub(A, '''    pub fn handle(payload: &PatchAnnotation, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let Some(current) = doc.snapshot.annotations.iter().find(|row| row.id == payload.annotation_id) else''', '''    pub fn handle(payload: &PatchAnnotation, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let named = cad_target(&payload.annotation_id, &runtime_of(cfg, &ctx.window_transient).selected_node_ids, doc.snapshot.annotations.iter().map(|row| row.id.as_str()))?;
        let Some(current) = doc.snapshot.annotations.iter().find(|row| row.id == named) else''')
sub(A, '''        let named = if payload.annotation_id.is_empty() { runtime.selected_node_ids.first().cloned().unwrap_or_default() } else { payload.annotation_id.clone() };''', '''        let named = cad_target(&payload.annotation_id, &runtime.selected_node_ids, doc.snapshot.annotations.iter().map(|row| row.id.as_str()))?;''')
sub(A, '''    pub fn handle(payload: &RenameConstructionPlane, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let Some((index, plane)) = doc.snapshot.construction_planes.iter().enumerate().find(|(_, plane)| plane.id == payload.plane_id) else''', '''    pub fn handle(payload: &RenameConstructionPlane, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let plane_id = cad_target(&payload.plane_id, &runtime_of(cfg, &ctx.window_transient).selected_node_ids, doc.snapshot.construction_planes.iter().map(|plane| plane.id.as_str()))?;
        let Some((index, plane)) = doc.snapshot.construction_planes.iter().enumerate().find(|(_, plane)| plane.id == plane_id) else''')
sub(A, '''CadMutation::DeleteConstructionPlane(DeleteConstructionPlaneMutation { plane_id: payload.plane_id.clone() }),
            CadMutation::CreateConstructionPlane''', '''CadMutation::DeleteConstructionPlane(DeleteConstructionPlaneMutation { plane_id }),
            CadMutation::CreateConstructionPlane''')
sub(A, '''    pub fn handle(payload: &DeleteConstructionPlane, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        Ok(if doc.snapshot.construction_planes.iter().any(|plane| plane.id == payload.plane_id && !doc.snapshot.layers.iter().any(|layer| layer.locked && layer.id == plane.layer)) { Emit::mutations(vec![CadMutation::DeleteConstructionPlane(DeleteConstructionPlaneMutation { plane_id: payload.plane_id.clone() })]) } else { Emit::default() })''', '''    pub fn handle(payload: &DeleteConstructionPlane, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let plane_id = cad_target(&payload.plane_id, &runtime_of(cfg, &ctx.window_transient).selected_node_ids, doc.snapshot.construction_planes.iter().map(|plane| plane.id.as_str()))?;
        Ok(if doc.snapshot.construction_planes.iter().any(|plane| plane.id == plane_id && !doc.snapshot.layers.iter().any(|layer| layer.locked && layer.id == plane.layer)) { Emit::mutations(vec![CadMutation::DeleteConstructionPlane(DeleteConstructionPlaneMutation { plane_id })]) } else { Emit::default() })''')
use_kit(A, "cad_target")

L = "🎮️commands/🗂️layer/🦀️.rs"
sub(L, '''/// 🪜️ `mutation` alone''', '''/// 🎯️ The layer a verb means: the named one, the selected one or the only one.
fn meant(document: &CadSnapshot, cfg: &ConfigView<'_, CadConfig>, ctx: &CadDispatchCtx, layer_id: &str) -> Result<String, Fault> {
    cad_target(layer_id, &runtime_of(cfg, &ctx.window_transient).selected_node_ids, document.layers.iter().map(|layer| layer.id.as_str()))
}

/// 🪜️ `mutation` alone''')
s = open(root + L).read()
for name in ["RenameLayer", "SetLayerColor", "SetLayerMaterial", "SetLayerHidden", "SetLayerLocked", "MoveLayer", "DeleteLayer"]:
    head = f"pub fn handle(payload: &{name}, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {{\n"
    at = s.index(head)
    end = s.index("\n    }\n", at)
    body = s[at + len(head):end]
    body = body.replace("&payload.layer_id", "&layer_id").replace("payload.layer_id.clone()", "layer_id.clone()").replace("layer.id == payload.layer_id", "layer.id == layer_id")
    assert "payload.layer_id" not in body, name
    new_head = head.replace("_cfg:", "cfg:").replace("_ctx:", "ctx:")
    s = s[:at] + new_head + "        let layer_id = meant(doc.snapshot, cfg, ctx, &payload.layer_id)?;\n" + body + s[end:]
open(root + L, "w").write(s)
use_kit(L, "cad_target")
