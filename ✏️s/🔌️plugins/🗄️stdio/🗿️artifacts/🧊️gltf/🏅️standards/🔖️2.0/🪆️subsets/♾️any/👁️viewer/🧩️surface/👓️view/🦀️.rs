//! 👓️ The view commands the editor and the read-only viewer share: hiding, folding, search, view options and the camera. They only change view configuration.

use super::config::{GltfViewConfig, GltfViewConfigMutation};
use super::faults::refuse;
use super::lineage::{self, Lineage};
use super::{camera, entity_id, entity_index, math};
use semio_framework_value::DslValue;
use semio_plugin::Fault;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument, GltfJson, GltfSnapshot};
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

/// 📇️ One command of the manifest: id, English and German name, English and German description, whether it edits the document, and its shortcuts with the argument each one passes.
pub struct CommandRow {
    pub id: &'static str,
    pub name: (&'static str, &'static str),
    pub description: (&'static str, &'static str),
    pub edits: bool,
    pub destructive: bool,
    pub shortcuts: &'static [(&'static str, &'static str, &'static str)],
}

/// 🏭️ A command without shortcuts that destroys nothing.
pub const fn row(id: &'static str, name: (&'static str, &'static str), description: (&'static str, &'static str), edits: bool) -> CommandRow {
    CommandRow { id, name, description, edits, destructive: false, shortcuts: &[] }
}

const fn keyed(id: &'static str, name: (&'static str, &'static str), description: (&'static str, &'static str), shortcuts: &'static [(&'static str, &'static str, &'static str)]) -> CommandRow {
    CommandRow { id, name, description, edits: false, destructive: false, shortcuts }
}

/// 📇️ Every view command, in manifest order.
pub const VIEW_COMMANDS: &[CommandRow] = &[
    keyed("gltfToggleHidden", ("Hide or Show", "Ein- oder ausblenden"), ("Hides the selected nodes in this view, or shows them again.", "Blendet die ausgewählten Knoten in dieser Ansicht aus oder wieder ein."), &[("h", "", "")]),
    keyed("gltfShowAll", ("Show All", "Alle einblenden"), ("Shows every hidden node again and leaves isolation.", "Blendet alle ausgeblendeten Knoten wieder ein und beendet die Isolierung."), &[("alt+h", "", "")]),
    keyed("gltfToggleIsolate", ("Isolate or Show Everything", "Isolieren oder alles zeigen"), ("Shows only the selected nodes with everything below them; again, leaves this isolation.", "Zeigt nur die ausgewählten Knoten mit allem darunter; erneut aufgerufen, endet die Isolierung."), &[("shift+h", "", "")]),
    keyed("gltfToggleFold", ("Collapse or Expand", "Ein- oder ausklappen"), ("Folds or unfolds the selected nodes in the outliner.", "Klappt die ausgewählten Knoten in der Gliederung ein oder aus."), &[("x", "", "")]),
    keyed("gltfCollapseAll", ("Collapse All", "Alle einklappen"), ("Folds every node that has children.", "Klappt jeden Knoten mit Unterknoten ein."), &[]),
    keyed("gltfExpandAll", ("Expand All", "Alle ausklappen"), ("Unfolds the whole outliner.", "Klappt die ganze Gliederung aus."), &[]),
    keyed("gltfSetViewOption", ("Set View Option", "Ansichtsoption setzen"), ("Sets shading, lighting, tone mapping, projection, exposure, the grid or the material variant of this view.", "Setzt Darstellung, Beleuchtung, Tonwertkurve, Projektion, Belichtung, Raster oder Materialvariante dieser Ansicht."), &[]),
    keyed("gltfSearch", ("Search Outliner", "Gliederung durchsuchen"), ("Filters the outliner by name.", "Filtert die Gliederung nach Namen."), &[]),
    keyed("gltfFrameSelection", ("Frame Selection", "Auswahl einrahmen"), ("Points the camera at the selection, or at everything when nothing is selected.", "Richtet die Kamera auf die Auswahl, ohne Auswahl auf alles."), &[("f", "", "")]),
    keyed("gltfViewPreset", ("View From", "Ansicht von"), ("Looks at the scene from the front, right or top.", "Zeigt die Szene von vorne, rechts oder oben."), &[("1", "view", "front"), ("3", "view", "right"), ("7", "view", "top")]),
    keyed("gltfExportPicture", ("Save Picture", "Bild speichern"), ("Downloads the current view as a PNG picture.", "Lädt die aktuelle Ansicht als PNG-Bild herunter."), &[]),
    keyed("setCamera", ("Move Camera", "Kamera bewegen"), ("Remembers where the viewport camera looks from.", "Merkt sich die Lage der Ansichtskamera."), &[]),
];

/// 🎛️ The palette form of `gltfSetViewOption`: every enumerated choice, the grid, and a number for the exposure.
pub fn view_option_args() -> Vec<semio_plugin::ActionArgDef> {
    use semio_plugin::{ActionArgDef, ActionArgOption};
    use semio_ui_locale::LocalizedLabel;
    let caption = |option: &str| match option {
        "shading" => ("Shading", "Darstellung"),
        "lighting" => ("Lighting", "Beleuchtung"),
        "projection" => ("Projection", "Projektion"),
        _ => ("Tone mapping", "Tonwertkurve"),
    };
    let mut choices: Vec<ActionArgOption> = VIEW_CHOICES.iter().map(|(option, value, en, de)| ActionArgOption::new(format!("{option}:{value}"), LocalizedLabel::native(&format!("{}: {en}", caption(option).0), &format!("{}: {de}", caption(option).1)))).collect();
    choices.push(ActionArgOption::new("grid:", LocalizedLabel::native("Grid on or off", "Raster ein oder aus")));
    choices.push(ActionArgOption::new("exposure:", LocalizedLabel::native("Exposure (number below)", "Belichtung (Zahl unten)")));
    vec![ActionArgDef::select("choice", LocalizedLabel::native("Option", "Option"), choices).default_value(&"shading:material"), ActionArgDef::number("value", LocalizedLabel::native("Exposure", "Belichtung"))]
}
/// 🔎️ A non-null argument.
pub fn member<'a>(args: &'a DslValue, key: &str) -> Option<&'a DslValue> {
    args.get(key).filter(|value| !matches!(value, DslValue::Null))
}

/// 🔤️ A text argument.
pub fn string<'a>(args: &'a DslValue, key: &str) -> Option<&'a str> {
    member(args, key).and_then(|value| value.as_str())
}

/// 🔢️ A finite number argument, typed text with a comma or point included.
pub fn number(args: &DslValue, key: &str) -> Option<f64> {
    member(args, key).and_then(|value| value.as_f64().or_else(|| value.as_str().and_then(|text| text.trim().replace(',', ".").parse().ok()))).filter(|value| value.is_finite())
}

/// 🙈️ Hidden nodes of the open document.
pub fn hidden_of(config: &GltfViewConfig, document_id: &str, count: usize) -> Vec<u32> {
    Lineage::of(config, document_id, count).indices(&lineage::marks(&config.hidden, document_id))
}

/// 🗂️ Folded nodes of the open document.
pub fn folded_of(config: &GltfViewConfig, document_id: &str, count: usize) -> Vec<u32> {
    Lineage::of(config, document_id, count).indices(&lineage::marks(&config.collapsed, document_id))
}

/// 🔍️ Isolated subtree roots of the open document, with the nodes created since the isolation began.
pub fn isolated_of(config: &GltfViewConfig, document_id: &str, count: usize) -> Vec<u32> {
    Lineage::of(config, document_id, count).isolation(config, document_id)
}

/// 🫥️ The nodes this view does not show: hidden subtrees and, while nodes are isolated, everything outside their subtrees.
pub fn concealed_of(config: &GltfViewConfig, document: &GltfDocument, document_id: &str) -> BTreeSet<usize> {
    let count = document.nodes.len();
    let mut concealed = super::viewport::concealed(document, &hidden_of(config, document_id, count));
    let isolated = isolated_of(config, document_id, count);
    if !isolated.is_empty() {
        let shown = super::viewport::concealed(document, &isolated);
        concealed.extend((0..count).filter(|index| !shown.contains(index)));
    }
    concealed
}

/// 🌐️ The ids of the nodes this view shows, in document order: what Select All reaches.
pub fn shown_node_ids(config: &GltfViewConfig, document: &GltfDocument, document_id: &str) -> Vec<String> {
    let concealed = concealed_of(config, document, document_id);
    (0..document.nodes.len()).filter(|index| !concealed.contains(index)).map(|index| entity_id("node", index)).collect()
}

/// 🌍️ Every node as the selectable universe of the flat selection domain.
pub fn topology(document: &GltfDocument) -> semio_plugin::InteractionTopology {
    let ordered = (0..document.nodes.len()).map(|index| semio_plugin::TopologyNode { id: entity_id("node", index), granularity: super::GRANULARITY.into(), parent: None }).collect();
    semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(super::DOMAIN.to_string(), semio_plugin::DomainTopology { ordered })]) }
}

/// 🧹️ Removes what one document's entries hold.
pub fn forget_document(entries: &[String], document_id: &str) -> Vec<String> {
    lineage::stored(entries, document_id, None)
}

/// 🌿️ A node and everything below it, parents before children, each once.
pub fn subtree(document: &GltfDocument, root: usize, seen: &mut BTreeSet<usize>) -> Vec<usize> {
    let mut order = Vec::new();
    let mut pending = vec![root];
    while let Some(index) = pending.pop() {
        if index < document.nodes.len() && seen.insert(index) {
            order.push(index);
            pending.extend(document.nodes[index].children.iter().rev().copied());
        }
    }
    order
}

fn chosen(args: &DslValue, selected: &[String]) -> Vec<u32> {
    let named = string(args, "id").map(str::to_string);
    named.iter().chain(selected.iter().filter(|_| named.is_none())).filter_map(|id| entity_index(id, "node")).filter_map(|index| u32::try_from(index).ok()).collect()
}

fn toggled(current: &[u32], chosen: Vec<u32>) -> Vec<u32> {
    let mut set: BTreeSet<u32> = current.iter().copied().collect();
    let clear = !chosen.is_empty() && chosen.iter().all(|index| set.contains(index));
    chosen.into_iter().for_each(|index| {
        if clear {
            set.remove(&index);
        } else {
            set.insert(index);
        }
    });
    set.into_iter().collect()
}

fn selection_bounds(snapshot: &GltfSnapshot, selected: &[String], hidden: &BTreeSet<usize>) -> Option<([f64; 3], [f64; 3])> {
    let document = &snapshot.document;
    let parents = math::parents(document);
    let mut bounds: Option<([f64; 3], [f64; 3])> = None;
    let mut seen = BTreeSet::new();
    for index in selected.iter().filter_map(|id| entity_index(id, "node")) {
        for node in subtree(document, index, &mut seen) {
            if hidden.contains(&node) { continue; }
            let world = scene_assembly::to_scene(math::world_matrix(document, &parents, node));
            let mut corners: Vec<[f64; 3]> = Vec::new();
            for primitive in document.nodes[node].mesh.and_then(|mesh| document.meshes.get(mesh)).into_iter().flat_map(|mesh| &mesh.primitives) {
                let Some(index) = primitive.attributes.iter().find(|(name, _)| name == "POSITION").map(|(_, at)| *at) else { continue };
                if let Some((lower, upper)) = scene_assembly::local_bounds(snapshot, index) {
                    corners.extend((0..8).map(|corner| std::array::from_fn(|axis| if corner >> axis & 1 == 0 { lower[axis] } else { upper[axis] })));
                }
            }
            for corner in corners {
                let point: [f64; 3] = std::array::from_fn(|row| world[row] * corner[0] + world[4 + row] * corner[1] + world[8 + row] * corner[2] + world[12 + row]);
                let (lower, upper) = bounds.get_or_insert((point, point));
                (0..3).for_each(|axis| {
                    lower[axis] = lower[axis].min(point[axis]);
                    upper[axis] = upper[axis].max(point[axis]);
                });
            }
        }
    }
    bounds
}

fn frame(snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String], preset: Option<&str>, document_id: &str, scene: Option<usize>) -> GltfViewConfigMutation {
    let document = &snapshot.document;
    let mut hidden = concealed_of(config, document, document_id);
    let scene = scene.and_then(|index| document.scenes.get(index));
    if let Some(scene) = scene {
        let mut visible = BTreeSet::new();
        for root in &scene.nodes {
            subtree(document, *root, &mut visible);
        }
        hidden.extend((0..document.nodes.len()).filter(|index| !visible.contains(index)));
    }
    let roots = || {
        let indices = scene.map_or_else(|| (0..document.nodes.len()).collect(), |scene| scene.nodes.clone());
        indices.into_iter().map(|index| entity_id("node", index)).collect::<Vec<_>>()
    };
    let bounds = selection_bounds(snapshot, selected, &hidden).or_else(|| selection_bounds(snapshot, &roots(), &hidden)).unwrap_or(([-1.0; 3], [1.0; 3]));
    let direction = match (preset, config.camera.as_slice()) {
        (Some(preset), _) => camera::preset_direction(preset),
        (None, [x, y, z, a, b, c, ..]) => [x - a, y - b, z - c],
        _ => camera::preset_direction(""),
    };
    GltfViewConfigMutation::Camera(camera::framing(bounds, direction))
}

fn camera_args(args: &DslValue, config: &GltfViewConfig) -> Option<Vec<f64>> {
    let pose = member(args, "camera").unwrap_or(args);
    let triple = |key: &str| -> Option<Vec<f64>> { member(pose, key)?.as_array()?.iter().map(|value| value.as_f64()).collect::<Option<Vec<_>>>().filter(|values| values.len() == 3) };
    let mut camera = triple("position")?;
    camera.extend(triple("target")?);
    camera.push(number(pose, "fov").unwrap_or(camera::FIELD_OF_VIEW));
    camera.extend(number(pose, "zoom").filter(|zoom| config.projection == "orthographic" && *zoom > 0.0 && (*zoom - 1.0).abs() > 1e-9));
    Some(camera)
}

/// 🎛️ The choices of the enumerated view options: option, value, English and German.
pub const VIEW_CHOICES: &[(&str, &str, &str, &str)] = &[
    ("shading", "material", "Material", "Material"),
    ("shading", "clay", "Clay", "Ton"),
    ("shading", "normals", "Normals", "Normalen"),
    ("shading", "uv", "Texture coordinates", "Texturkoordinaten"),
    ("shading", "wireframe", "Wireframe", "Drahtgitter"),
    ("shading", "overlay", "Wireframe over material", "Drahtgitter über Material"),
    ("lighting", "studio", "Studio", "Studio"),
    ("lighting", "outdoor", "Outdoor", "Im Freien"),
    ("lighting", "neutral", "Neutral", "Neutral"),
    ("lighting", "scene", "Lights of the file", "Lichter der Datei"),
    ("toneMapping", "neutral", "Neutral", "Neutral"),
    ("toneMapping", "aces", "ACES", "ACES"),
    ("toneMapping", "agx", "AgX", "AgX"),
    ("toneMapping", "none", "None", "Keine"),
    ("projection", "perspective", "Perspective", "Perspektivisch"),
    ("projection", "orthographic", "Orthographic", "Orthografisch"),
];

/// 🧭️ The view presets: value, English and German.
pub const PRESETS: &[(&str, &str, &str)] = &[("front", "Front", "Vorne"), ("back", "Back", "Hinten"), ("right", "Right", "Rechts"), ("left", "Left", "Links"), ("top", "Top", "Oben"), ("bottom", "Bottom", "Unten")];

/// 🎛️ The palette form of `gltfViewPreset`.
pub fn preset_args() -> Vec<semio_plugin::ActionArgDef> {
    use semio_plugin::{ActionArgDef, ActionArgOption};
    use semio_ui_locale::LocalizedLabel;
    vec![ActionArgDef::select("view", LocalizedLabel::native("View from", "Ansicht von"), PRESETS.iter().map(|(value, en, de)| ActionArgOption::new(*value, LocalizedLabel::native(*en, *de))).collect()).default_value(&"front")]
}

const PICTURE_SIDE_LIMIT: f64 = 8192.0;

/// 📸️ The next picture request of `config`: a new id, the optional sides in pixels, transparency and the file name.
fn picture_request(config: &GltfViewConfig, args: &DslValue) -> Result<GltfViewConfigMutation, Fault> {
    let previous = semio_framework_pack_json::parse(&config.picture, semio_framework_pack_json::JsonMemberPolicy::Reject).ok().and_then(|request| semio_framework_pack_json::to_dsl_value(&request).get("id").and_then(DslValue::as_f64));
    let mut request = vec![("id".to_string(), DslValue::float(previous.unwrap_or(0.0) + 1.0))];
    for side in ["width", "height"] {
        if string(args, side).is_some_and(|text| text.trim().is_empty()) || member(args, side).is_none() {
            continue;
        }
        let pixels = number(args, side).filter(|pixels| pixels.fract() == 0.0 && (1.0..=PICTURE_SIDE_LIMIT).contains(pixels)).ok_or_else(|| refuse("a picture side lies between 1 and 8192 pixels"))?;
        request.push((side.to_string(), DslValue::float(pixels)));
    }
    let transparent = member(args, "transparent").is_some_and(|value| value.as_bool() == Some(true) || value.as_str() == Some("true"));
    request.push(("transparent".to_string(), DslValue::Bool(transparent)));
    let filename: String = string(args, "filename").unwrap_or_default().trim().chars().take(96).collect();
    request.push(("filename".to_string(), DslValue::String(if filename.is_empty() { "model".to_string() } else { filename })));
    Ok(GltfViewConfigMutation::Picture(semio_framework_pack_json::to_json_string(&DslValue::Object(request))))
}

/// 🎛️ The palette form of `gltfExportPicture`.
pub fn picture_args() -> Vec<semio_plugin::ActionArgDef> {
    use semio_plugin::ActionArgDef;
    use semio_ui_locale::LocalizedLabel;
    vec![
        ActionArgDef::number("width", LocalizedLabel::native("Width in pixels (empty: as shown)", "Breite in Pixeln (leer: wie angezeigt)")),
        ActionArgDef::toggle("transparent", LocalizedLabel::native("Transparent background", "Transparenter Hintergrund")),
        ActionArgDef::text("filename", LocalizedLabel::native("File name", "Dateiname")),
    ]
}

fn member_array<'a>(value: Option<&'a GltfJson>, key: &str) -> &'a [GltfJson] {
    match json_member(value, key) {
        Some(GltfJson::Array(items)) => items,
        _ => &[],
    }
}

fn json_member<'a>(value: Option<&'a GltfJson>, key: &str) -> Option<&'a GltfJson> {
    match value? {
        GltfJson::Object(members) => members.iter().find(|(name, _)| name == key).map(|(_, value)| value),
        _ => None,
    }
}

const VARIANTS: &str = "KHR_materials_variants";

pub(super) const VARIANT_PAGE_SIZE: usize = 30;

pub(super) fn variants(document: &GltfDocument) -> &[GltfJson] {
    member_array(json_member(document.extensions.as_ref(), VARIANTS), "variants")
}

pub(super) fn variant_label(variant: &GltfJson) -> Option<&str> {
    match json_member(Some(variant), "name") {
        Some(GltfJson::String(name)) if !name.is_empty() => Some(name),
        _ => None,
    }
}

pub(super) fn variant_pages(count: usize) -> usize {
    count.div_ceil(VARIANT_PAGE_SIZE).max(1)
}

fn variant_choice(document: &GltfDocument, index: usize) -> Option<String> {
    let list = variants(document);
    let mut stamp = DefaultHasher::new();
    variant_label(list.get(index)?).hash(&mut stamp);
    Some(format!("{}:{}:{:x}", entity_id("variant", index), list.len(), stamp.finish()))
}

pub(super) fn selected_variant(document: &GltfDocument, choice: &str) -> Option<usize> {
    let (id, _) = choice.split_once(':')?;
    let index = entity_index(id, "variant")?;
    variant_choice(document, index).filter(|current| current == choice).map(|_| index)
}

/// 👗️ The names of the document's material variants, in their order; an unnamed one is named by its number.
pub fn variant_names(document: &GltfDocument) -> Vec<String> {
    variants(document).iter().enumerate().map(|(index, variant)| variant_label(variant).map_or_else(|| index.to_string(), str::to_string)).collect()
}

/// 🎨️ The names of the variants in which some primitive shows `material`.
pub fn variants_of_material(document: &GltfDocument, material: usize) -> Vec<String> {
    let names = variant_names(document);
    let mut used = BTreeSet::new();
    for primitive in document.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        for mapping in member_array(json_member(primitive.extensions.as_ref(), VARIANTS), "mappings") {
            if matches!(json_member(Some(mapping), "material"), Some(GltfJson::Number(index)) if *index == material as f64) {
                used.extend(member_array(Some(mapping), "variants").iter().filter_map(|variant| if let GltfJson::Number(index) = variant { Some(*index as usize) } else { None }));
            }
        }
    }
    used.into_iter().filter_map(|index| names.get(index).cloned()).collect()
}

/// 🎬️ The selected preview of this document, when its scene is still present.
pub fn preview_scene(document: &GltfDocument, config: &GltfViewConfig, document_id: &str) -> Option<usize> {
    entity_index(lineage::entry(&config.preview_scenes, document_id)?, "scene").filter(|index| *index < document.scenes.len())
}

fn view_option(document: &GltfDocument, config: &GltfViewConfig, args: &DslValue, document_id: &str) -> Result<GltfViewConfigMutation, Fault> {
    let choice = string(args, "choice").and_then(|choice| choice.split_once(':'));
    let option = choice.map(|(option, _)| option).or_else(|| string(args, "option"));
    let value = choice.map(|(_, value)| value).filter(|value| !value.is_empty()).or_else(|| string(args, "value")).unwrap_or_default().to_string();
    let one_of = |allowed: &[&str]| if allowed.contains(&value.as_str()) { Ok(value.clone()) } else { Err(refuse("unknown view option value")) };
    Ok(match option {
        Some("shading") => GltfViewConfigMutation::Shading(one_of(&["material", "clay", "normals", "uv", "wireframe", "overlay"])?),
        Some("lighting") => GltfViewConfigMutation::Lighting(one_of(&["studio", "outdoor", "neutral", "scene"])?),
        Some("toneMapping") => GltfViewConfigMutation::ToneMapping(one_of(&["none", "aces", "agx", "neutral"])?),
        Some("exposure") => GltfViewConfigMutation::Exposure(number(args, "value").ok_or_else(|| refuse("a number is required"))?.clamp(0.05, 16.0)),
        Some("grid") => GltfViewConfigMutation::GridOff(!config.grid_off),
        Some("projection") => GltfViewConfigMutation::Projection(one_of(&["perspective", "orthographic"])?),
        Some("variant") if value.is_empty() => GltfViewConfigMutation::Variant(value),
        Some("variant") => {
            let key = entity_index(&value, "variant").and_then(|at| variant_choice(document, at)).ok_or_else(|| refuse("an existing material variant is required"))?;
            GltfViewConfigMutation::Variant(key)
        }
        Some("variantPage") => {
            let page = number(args, "value").filter(|page| page.fract() == 0.0 && *page >= 1.0 && *page <= variant_pages(variants(document).len()) as f64).ok_or_else(|| refuse("an existing variant page is required"))?;
            GltfViewConfigMutation::VariantPage(page as u32)
        }
        Some("scene") => {
            let scene = if value.is_empty() { None } else {
                let index = entity_index(&value, "scene").filter(|index| *index < document.scenes.len()).ok_or_else(|| refuse("an existing scene is required"))?;
                Some(entity_id("scene", index))
            };
            let previews = if lineage::entry(&config.preview_scenes, document_id) == scene.as_deref() {
                config.preview_scenes.clone()
            } else {
                lineage::stored(&config.preview_scenes, document_id, scene)
            };
            GltfViewConfigMutation::PreviewScenes(previews)
        }
        _ => return Err(refuse("unknown view option")),
    })
}

/// 🫳️ A continuous control sends `{value, gesture, commit}`, nested under `value` or beside the bound arguments.
pub fn flattened(args: &DslValue) -> DslValue {
    let (Some(entries), Some(nested)) = (args.as_object(), args.get("value").and_then(DslValue::as_object)) else { return args.clone() };
    let mut merged: Vec<(String, DslValue)> = entries.iter().filter(|(key, _)| key != "value").cloned().collect();
    merged.extend(nested.iter().cloned());
    DslValue::Object(merged)
}

/// 🧠️ The configuration changes of a view command, `None` when `tool` is not one.
pub fn plan(tool: &str, args: &DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String], document_id: &str, preview: bool) -> Option<Result<Vec<GltfViewConfigMutation>, Fault>> {
    let flat = flattened(args);
    let args = &flat;
    if string(args, "gesture").is_some() && member(args, "abort").is_some() {
        return VIEW_COMMANDS.iter().any(|row| row.id == tool).then(|| Ok(Vec::new()));
    }
    let document = &snapshot.document;
    let count = document.nodes.len();
    let lineage = Lineage::of(config, document_id, count);
    let scene = || preview.then(|| preview_scene(document, config, document_id)).flatten().or_else(|| scene_assembly::shown_scene(document));
    let folding = || document.nodes.iter().enumerate().filter(|(_, node)| !node.children.is_empty()).filter_map(|(index, _)| u32::try_from(index).ok()).collect::<Vec<_>>();
    let planned = match tool {
        "gltfToggleHidden" => Ok(GltfViewConfigMutation::Hidden(lineage.marked(config, &config.hidden, document_id, &toggled(&hidden_of(config, document_id, count), chosen(args, selected))))),
        "gltfShowAll" => Ok(GltfViewConfigMutation::Hidden(forget_document(&config.hidden, document_id))),
        "gltfToggleIsolate" => {
            let next = if isolated_of(config, document_id, count).is_empty() {
                let next: Vec<u32> = chosen(args, selected).into_iter().filter(|index| (*index as usize) < count).collect();
                if next.is_empty() { Err(refuse("a node to isolate is required")) } else { Ok(next) }
            } else {
                Ok(Vec::new())
            };
            next.map(|next| GltfViewConfigMutation::Isolated(lineage.isolating(config, document_id, &next)))
        }
        "gltfToggleFold" => Ok(GltfViewConfigMutation::Collapsed(lineage.marked(config, &config.collapsed, document_id, &toggled(&folded_of(config, document_id, count), chosen(args, selected))))),
        "gltfCollapseAll" => Ok(GltfViewConfigMutation::Collapsed(lineage.marked(config, &config.collapsed, document_id, &folding()))),
        "gltfExpandAll" => Ok(GltfViewConfigMutation::Collapsed(forget_document(&config.collapsed, document_id))),
        "gltfSetViewOption" => view_option(document, config, args, document_id),
        "gltfExportPicture" => picture_request(config, args),
        "gltfSearch" => Ok(GltfViewConfigMutation::Query(string(args, "value").unwrap_or_default().chars().take(128).collect())),
        "gltfFrameSelection" => Ok(frame(snapshot, config, selected, None, document_id, scene())),
        "gltfViewPreset" => Ok(frame(snapshot, config, selected, Some(string(args, "view").or_else(|| string(args, "value")).unwrap_or_default()), document_id, scene())),
        "setCamera" => camera_args(args, config).map(GltfViewConfigMutation::Camera).ok_or_else(|| refuse("a camera pose is required")),
        _ => return None,
    };
    let repair = matches!(tool, "gltfToggleHidden" | "gltfToggleIsolate" | "gltfToggleFold" | "gltfCollapseAll").then(|| lineage.repair(config, document_id)).flatten();
    Some(planned.map(|mutation| {
        let mut changes = match &mutation {
            GltfViewConfigMutation::PreviewScenes(previews) if previews == &config.preview_scenes => Vec::new(),
            GltfViewConfigMutation::PreviewScenes(_) => vec![mutation, GltfViewConfigMutation::Camera(Vec::new()), GltfViewConfigMutation::FrameEpoch(config.frame_epoch + 1.0)],
            GltfViewConfigMutation::Projection(_) if config.camera.len() > 7 => vec![mutation, GltfViewConfigMutation::Camera(config.camera[..7].to_vec())],
            GltfViewConfigMutation::Hidden(_) if tool == "gltfShowAll" && lineage::entry(&config.isolated, document_id).is_some() => vec![mutation, GltfViewConfigMutation::Isolated(forget_document(&config.isolated, document_id))],
            _ => vec![mutation],
        };
        changes.extend(repair.map(GltfViewConfigMutation::Nodes));
        changes
    }))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
