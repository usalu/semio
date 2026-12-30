//! 🔍️ The inspector: typed fields, texture slots and actions of whatever is selected in the viewport or outliner, and what can be added when nothing is.

use crate::editor::gltf::commands::records::{lights, member, LIGHTS};
use crate::editor::gltf::commands::extensions::{slot_info, transform_of, TEXTURE_SLOTS, UNLIT};
use crate::editor::gltf::commands::{FieldKind, EXTENSION_FIELDS};
use crate::editor::gltf::commands::{chosen_nodes, hex_of_linear, node_fields};
use crate::viewer::gltf::surface::panels::{input_row, label};
use crate::viewer::gltf::surface::thumbnail;
#[path = "🎞️keyframes/🦀️.rs"]
mod keyframes;
#[path = "🦴️rigging/🦀️.rs"]
mod rigging;
#[path = "👗️variants/🦀️.rs"]
mod variants;
use crate::viewer::gltf::surface::view::variants_of_material;
use crate::viewer::gltf::surface::{entity_index, text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren, tree_item_desc, tree_item_with_action, ActionFactory, BuiltNode, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiText, UiValue};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfAlphaMode, GltfCameraProjection, GltfDocument, GltfInterpolation, GltfJson, GltfSnapshot};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::data_uri;
use semio_ui_locale::Locale;

fn full() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "gltf inspector admission failed")
}

fn arguments(entries: &[(&str, &str)]) -> UiAssemblyResult<Option<UiValue>> {
    let mut map = semio_plugin::UiMapBuilder::try_new().ok_or_else(full)?;
    for (key, value) in entries {
        map.push((*key).to_string(), UiValue::Text(UiText::try_from_str(value).ok_or_else(full)?)).map_err(|_| full())?;
    }
    Ok(Some(UiValue::Map(map.finish())))
}

enum Row {
    Fact(String, String),
    Input { key: String, caption: String, kind: InputKind, value: String, action: &'static str, args: Vec<(&'static str, String)> },
    Button { key: String, caption: String, action: &'static str, args: Vec<(&'static str, String)> },
    Picture { key: String, caption: String, source: String },
    Slider { key: String, caption: String, value: f64, minimum: f64, maximum: f64, action: &'static str, args: Vec<(&'static str, String)> },
    Select { key: String, caption: String, value: String, options: Vec<(String, String)>, action: &'static str, args: Vec<(&'static str, String)> },
    Toggle { key: String, caption: String, on: bool, action: &'static str, args: Vec<(&'static str, String)> },
}

fn input(key: impl Into<String>, caption: impl Into<String>, kind: InputKind, value: impl Into<String>, action: &'static str, args: Vec<(&'static str, String)>) -> Row {
    Row::Input { key: key.into(), caption: caption.into(), kind, value: value.into(), action, args }
}

fn button(locale: Locale, key: impl Into<String>, en: &str, de: &str, action: &'static str, args: Vec<(&'static str, String)>) -> Row {
    Row::Button { key: key.into(), caption: text(locale, en, de).to_string(), action, args }
}

fn property(id: &str, field: &str, caption: &str, kind: InputKind, value: impl Into<String>) -> Row {
    input(format!("{id}.{field}"), caption, kind, value, "gltfSetProperty", vec![("id", id.into()), ("field", field.into())])
}

fn choices(options: &[(&str, &str)]) -> Vec<(String, String)> {
    options.iter().map(|(value, name)| (value.to_string(), name.to_string())).collect()
}

const PICKED: usize = 31;

fn clipped(name: &str) -> String {
    name.chars().take(80).collect()
}

/// 🗳️ A choice among `count` entries or `none`; past the capacity of a select, the entries around the current one and a number field.
#[expect(clippy::too_many_arguments, reason = "one control and the command it dispatches")]
fn picker(locale: Locale, key: String, caption: String, current: Option<usize>, count: usize, name: impl Fn(usize) -> String, none: &str, action: &'static str, args: Vec<(&'static str, String)>) -> Vec<Row> {
    let start = current.map_or(0, |current| current.saturating_sub(PICKED / 2)).min(count.saturating_sub(PICKED));
    let mut options = vec![("none".to_string(), none.to_string())];
    options.extend((start..count.min(start + PICKED)).map(|at| (at.to_string(), clipped(&name(at)))));
    let mut rows = vec![Row::Select { key: key.clone(), caption: caption.clone(), value: current.filter(|current| *current < count).map_or_else(|| "none".to_string(), |current| current.to_string()), options, action, args: args.clone() }];
    if count > PICKED {
        rows.push(input(format!("{key}.number"), format!("{caption}: {}", text(locale, "number", "Nummer")), InputKind::Number, optional(current), action, args));
    }
    rows
}

fn optional(value: Option<usize>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

fn picture(snapshot: &GltfSnapshot, key: &str, index: usize, locale: Locale) -> Option<Row> {
    let image = snapshot.document.images.get(index)?;
    let source = match (&image.uri, image.buffer_view) {
        (Some(uri), _) if uri.starts_with("data:image/") => thumbnail::of_data_uri(uri)?,
        (_, Some(view)) => {
            let view = snapshot.document.buffer_views.get(view)?;
            let bytes = snapshot.buffers.get(view.buffer)?.get(view.byte_offset..view.byte_offset.checked_add(view.byte_length)?)?;
            thumbnail::of_bytes(bytes, image.mime_type.as_deref().unwrap_or("image/png"))?
        }
        (Some(uri), None) if data_uri::has_scheme(uri) => {
            let mime = image.mime_type.as_deref().filter(|mime| mime.starts_with("image/"))?;
            let bytes = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri(uri).ok()?;
            thumbnail::of_bytes(&bytes, mime)?
        }
        _ => return None,
    };
    Some(Row::Picture { key: key.to_string(), caption: image.name.clone().unwrap_or_else(|| format!("{} {index}", text(locale, "Image", "Bild"))), source })
}

fn texture_picture(snapshot: &GltfSnapshot, key: &str, texture: usize, locale: Locale) -> Option<Row> {
    let (index, bytes, mime) = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::texture_image_data(snapshot, texture)?;
    if let Some(source) = thumbnail::of_bytes(&bytes, &mime) {
        let image = snapshot.document.images.get(index)?;
        return Some(Row::Picture { key: key.to_string(), caption: image.name.clone().unwrap_or_else(|| format!("{} {index}", text(locale, "Image", "Bild"))), source });
    }
    let core = snapshot.document.textures.get(texture)?.source.filter(|core| *core != index)?;
    picture(snapshot, key, core, locale)
}

fn slot_rows(snapshot: &GltfSnapshot, id: &str, locale: Locale, slot: &str, en: &str, de: &str, texture: Option<usize>) -> Vec<Row> {
    let document = &snapshot.document;
    let target = || vec![("id", id.to_string()), ("slot", slot.to_string())];
    let caption = text(locale, en, de);
    let image_of = |at: usize| document.textures.get(at).and_then(|texture| texture.source).and_then(|image| document.images.get(image));
    let name = |at: usize| document.textures.get(at).and_then(|texture| texture.name.clone()).or_else(|| image_of(at).and_then(|image| image.name.clone())).unwrap_or_else(|| format!("{} {at}", text(locale, "Texture", "Textur")));
    let mut rows = picker(locale, format!("slot.{slot}"), caption.to_string(), texture, document.textures.len(), name, text(locale, "None", "Keine"), "gltfSetTexture", target());
    rows.extend(texture.and_then(|texture| texture_picture(snapshot, &format!("slot.{slot}"), texture, locale)));
    let mut open = target();
    open.push(("mode", "image".to_string()));
    rows.push(Row::Button { key: format!("slot.{slot}.file"), caption: format!("{caption}: {}", text(locale, "load image", "Bild laden")), action: "gltfOpenFiles", args: open });
    rows.extend(texture.and_then(|texture| save_row(snapshot, texture, format!("slot.{slot}.save"), Some(caption), locale)));
    let Some(info) = entity_index(id, "material").and_then(|at| document.materials.get(at)).and_then(|material| slot_info(material, slot)) else { return rows };
    let transform = transform_of(info.extensions.as_ref());
    let mut fields = vec![
        ("texCoord", text(locale, "UV set", "UV-Satz"), info.tex_coord as f64),
        ("offsetX", text(locale, "offset X", "Versatz X"), transform.offset[0]),
        ("offsetY", text(locale, "offset Y", "Versatz Y"), transform.offset[1]),
        ("rotation", text(locale, "rotation (degrees)", "Drehung (Grad)"), transform.rotation.to_degrees()),
        ("scaleX", text(locale, "scale X", "Skalierung X"), transform.scale[0]),
        ("scaleY", text(locale, "scale Y", "Skalierung Y"), transform.scale[1]),
    ];
    if slot == "clearcoatNormal" {
        fields.push(("scale", text(locale, "strength", "Stärke"), info.scale));
    }
    for (field, name, value) in fields {
        let mut args = target();
        args.push(("field", field.to_string()));
        rows.push(input(format!("slot.{slot}.{field}"), format!("{caption}: {name}"), InputKind::Number, number(value), "gltfSetTexture", args));
    }
    rows
}

/// 💾️ Saving the picture a texture shows as a file.
fn save_row(snapshot: &GltfSnapshot, texture: usize, key: String, caption: Option<&str>, locale: Locale) -> Option<Row> {
    let record = snapshot.document.textures.get(texture)?;
    let image = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::texture_image_data(snapshot, texture).map(|(index, _, _)| index).or(record.source)?;
    let save = text(locale, "save image", "Bild speichern");
    Some(Row::Button { key, caption: caption.map_or_else(|| save.to_string(), |caption| format!("{caption}: {save}")), action: "gltfExportFile", args: vec![("image", image.to_string())] })
}

fn number(value: f64) -> String {
    let shown = format!("{value:.4}");
    let shown = shown.trim_end_matches('0').trim_end_matches('.');
    if shown == "-0" { "0".to_string() } else { shown.to_string() }
}

fn name_row(id: &str, name: &Option<String>, locale: Locale) -> Row {
    Row::Input { key: "name".into(), caption: text(locale, "Name", "Name").into(), kind: InputKind::Text, value: name.clone().unwrap_or_default(), action: "gltfRenameEntity", args: vec![("id", id.into())] }
}

fn fact(locale: Locale, en: &str, de: &str, value: impl std::fmt::Display) -> Row {
    Row::Fact(text(locale, en, de).to_string(), value.to_string())
}

fn mesh_rows(document: &GltfDocument, index: usize, node: Option<usize>, locale: Locale) -> Vec<Row> {
    let Some(mesh) = document.meshes.get(index) else { return Vec::new() };
    let count = |accessor: Option<usize>| accessor.and_then(|at| document.accessors.get(at)).map_or(0, |accessor| accessor.count);
    let mut rows = vec![fact(locale, "Mesh", "Netz", mesh.name.clone().unwrap_or_else(|| index.to_string()))];
    for (at, primitive) in mesh.primitives.iter().enumerate() {
        let vertices = count(primitive.attributes.iter().find(|(name, _)| name == "POSITION").map(|(_, at)| *at));
        let attributes = primitive.attributes.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ");
        let target = vec![("mesh", index.to_string()), ("primitive", at.to_string())];
        rows.push(Row::Fact(format!("{} {at}", text(locale, "Primitive", "Primitiv")), format!("{vertices} {} · {attributes}", text(locale, "vertices", "Eckpunkte"))));
        rows.push(input(format!("primitive.{at}.material"), format!("{} {at}: {}", text(locale, "Primitive", "Primitiv"), text(locale, "material number", "Materialnummer")), InputKind::Number, optional(primitive.material), "gltfAssignMaterial", target));
    }
    rows.extend(rigging::morph_rows(document, node, index, locale));
    rows.extend(variants::primitive_rows(document, index, locale));
    rows
}

fn node_rows(document: &GltfDocument, id: &str, index: usize, locale: Locale) -> Vec<Row> {
    let Some(node) = document.nodes.get(index) else { return Vec::new() };
    let mut rows = vec![name_row(id, &node.name, locale)];
    let captions = [("translation", text(locale, "Position", "Position")), ("rotation", text(locale, "Rotation (degrees)", "Drehung (Grad)")), ("scale", text(locale, "Scale", "Skalierung"))];
    for ((field, caption), values) in captions.into_iter().zip(node_fields(node)) {
        for (axis, value) in ["x", "y", "z"].into_iter().zip(values) {
            rows.push(Row::Input { key: format!("{field}.{axis}"), caption: format!("{caption} {}", axis.to_uppercase()), kind: InputKind::Number, value: number(value), action: "gltfSetTransform", args: vec![("id", id.into()), ("field", field.into()), ("axis", axis.into())] });
        }
    }
    if node.matrix.is_none() {
        for (key, en, de, action) in [
            ("animate-translation", "Animate translation", "Position animieren", "gltfAddTranslationAnimation"),
            ("animate-rotation", "Animate rotation", "Drehung animieren", "gltfAddRotationAnimation"),
            ("animate-scale", "Animate scale", "Skalierung animieren", "gltfAddScaleAnimation"),
        ] {
            rows.push(button(locale, key, en, de, action, vec![("id", id.into())]));
        }
    }
    if let Some(mesh) = node.mesh {
        rows.extend(mesh_rows(document, mesh, Some(index), locale));
        if node.matrix.is_none() && document.meshes.get(mesh).is_some_and(|mesh| mesh.primitives.first().is_some_and(|primitive| !primitive.targets.is_empty())) {
            rows.push(button(locale, "animate-weights", "Animate morph weights", "Morph-Gewichte animieren", "gltfAddWeightsAnimation", vec![("id", id.into())]));
        }
    }
    if let Some(skin) = node.skin {
        rows.extend(rigging::skin_rows(document, skin, locale));
    }
    if let Some(camera) = node.camera {
        rows.extend(camera_rows(document, camera, locale));
    }
    if let Some(GltfJson::Number(light)) = node.extensions.as_ref().and_then(|extensions| member(extensions, LIGHTS)).and_then(|extension| member(extension, "light")) {
        rows.extend(light_rows(document, *light as usize, locale));
    }
    for (key, action, en, de) in [("hide", "gltfToggleHidden", "Hide or show", "Ein- oder ausblenden"), ("duplicate", "gltfDuplicateSelection", "Duplicate", "Duplizieren"), ("delete", "gltfDeleteSelection", "Delete", "Löschen")] {
        rows.push(Row::Button { key: key.into(), caption: text(locale, en, de).into(), action, args: Vec::new() });
    }
    rows
}

fn material_rows(snapshot: &GltfSnapshot, id: &str, index: usize, locale: Locale) -> Vec<Row> {
    let document = &snapshot.document;
    let Some(material) = document.materials.get(index) else { return Vec::new() };
    let surface = material.pbr_metallic_roughness.clone().unwrap_or_default();
    let mode = match material.alpha_mode {
        GltfAlphaMode::Opaque => "OPAQUE",
        GltfAlphaMode::Mask => "MASK",
        GltfAlphaMode::Blend => "BLEND",
    };
    let target = |name: &str| vec![("id", id.to_string()), ("field", name.to_string())];
    let field = |name: &str, en: &str, de: &str, kind: InputKind, value: String| input(name, text(locale, en, de), kind, value, "gltfSetMaterial", target(name));
    let slider = |name: &str, en: &str, de: &str, value: f64, maximum: f64| Row::Slider { key: name.into(), caption: text(locale, en, de).into(), value, minimum: 0.0, maximum, action: "gltfSetMaterial", args: target(name) };
    let [red, green, blue, alpha] = surface.base_color_factor;
    let mut rows = vec![
        field("name", "Name", "Name", InputKind::Text, material.name.clone().unwrap_or_default()),
        field("baseColor", "Base colour", "Grundfarbe", InputKind::Color, hex_of_linear([red, green, blue])),
        slider("alpha", "Opacity", "Deckkraft", alpha, 1.0),
        slider("metallic", "Metallic", "Metallisch", surface.metallic_factor, 1.0),
        slider("roughness", "Roughness", "Rauheit", surface.roughness_factor, 1.0),
        field("emissive", "Emissive colour", "Leuchtfarbe", InputKind::Color, hex_of_linear(material.emissive_factor)),
        Row::Select { key: "alphaMode".into(), caption: text(locale, "Alpha mode", "Alphamodus").into(), value: mode.into(), options: choices(&[("OPAQUE", text(locale, "Opaque", "Deckend")), ("MASK", text(locale, "Cut out", "Ausgeschnitten")), ("BLEND", text(locale, "Blended", "Gemischt"))]), action: "gltfSetMaterial", args: target("alphaMode") },
        slider("alphaCutoff", "Alpha cutoff", "Alpha-Schwellwert", material.alpha_cutoff, 1.0),
        Row::Toggle { key: "doubleSided".into(), caption: text(locale, "Double-sided", "Zweiseitig").into(), on: material.double_sided, action: "gltfSetMaterial", args: target("doubleSided") },
    ];
    if let Some(occlusion) = &material.occlusion_texture {
        rows.push(slider("occlusionStrength", "Occlusion strength", "Verdeckungsstärke", occlusion.strength, 1.0));
    }
    if let Some(normal) = &material.normal_texture {
        rows.push(slider("normalScale", "Normal strength", "Normalenstärke", normal.scale, 2.0));
    }
    let block = |extension: &str| material.extensions.as_ref().and_then(|extensions| member(extensions, extension));
    rows.push(Row::Toggle { key: "unlit".into(), caption: text(locale, "Unlit", "Unbeleuchtet").into(), on: block(UNLIT).is_some(), action: "gltfSetMaterial", args: target("unlit") });
    for (at, (name, extension, key, kind)) in EXTENSION_FIELDS.iter().enumerate() {
        let current = block(extension).and_then(|extension| member(extension, key));
        let (en, de) = extension_caption(name);
        let number_or = |default: f64| match current {
            Some(GltfJson::Number(value)) => *value,
            _ => default,
        };
        rows.push(match *kind {
            FieldKind::Unit(default) => slider(name, en, de, number_or(default), 1.0),
            FieldKind::Color(default) => {
                let parts: [f64; 3] = match current {
                    Some(GltfJson::Array(parts)) if parts.len() == 3 => std::array::from_fn(|at| if let GltfJson::Number(value) = parts[at] { value } else { 1.0 }),
                    _ => default,
                };
                field(name, en, de, InputKind::Color, hex_of_linear(parts))
            }
            FieldKind::Number { default, .. } => field(name, en, de, InputKind::Number, number(number_or(default))),
            FieldKind::Distance => field(name, en, de, InputKind::Text, current.map_or_else(String::new, |_| number(number_or(0.0)))),
            FieldKind::Angle => field(name, en, de, InputKind::Number, number(number_or(0.0).to_degrees())),
        });
        if EXTENSION_FIELDS.get(at + 1).is_none_or(|next| next.1 != *extension) && block(extension).is_some() {
            rows.push(button(locale, format!("remove.{extension}"), &format!("Remove {extension}"), &format!("{extension} entfernen"), "gltfSetMaterial", vec![("id", id.into()), ("field", "removeExtension".into()), ("value", extension.to_string())]));
        }
    }
    rows.push(button(locale, "duplicate", "Duplicate material", "Material duplizieren", "gltfDuplicateMaterial", vec![("id", id.into())]));
    rows.push(button(locale, "assign", "Assign to selected meshes", "Ausgewählten Netzen zuweisen", "gltfAssignMaterial", vec![("id", id.into())]));
    let variants = variants_of_material(document, index);
    if !variants.is_empty() {
        rows.push(fact(locale, "Used by variants", "Verwendet in Varianten", variants.join(", ")));
    }
    for (slot, _, _) in TEXTURE_SLOTS {
        let (en, de) = slot_caption(slot);
        rows.extend(slot_rows(snapshot, id, locale, slot, en, de, slot_info(material, slot).map(|info| info.index)));
    }
    rows
}

fn slot_caption(slot: &str) -> (&'static str, &'static str) {
    match slot {
        "baseColor" => ("Base colour texture", "Grundfarbtextur"),
        "metallicRoughness" => ("Metallic-roughness texture", "Metall-Rauheits-Textur"),
        "normal" => ("Normal texture", "Normalentextur"),
        "occlusion" => ("Occlusion texture", "Verdeckungstextur"),
        "emissive" => ("Emissive texture", "Leuchttextur"),
        "clearcoat" => ("Clearcoat texture", "Klarlacktextur"),
        "clearcoatRoughness" => ("Clearcoat roughness texture", "Klarlack-Rauheitstextur"),
        "clearcoatNormal" => ("Clearcoat normal texture", "Klarlack-Normalentextur"),
        "sheenColor" => ("Sheen colour texture", "Schimmerfarbtextur"),
        "sheenRoughness" => ("Sheen roughness texture", "Schimmer-Rauheitstextur"),
        "specular" => ("Specular texture", "Spiegelungstextur"),
        "specularColor" => ("Specular colour texture", "Spiegelfarbtextur"),
        "transmission" => ("Transmission texture", "Lichtdurchlasstextur"),
        "thickness" => ("Thickness texture", "Dickentextur"),
        "iridescence" => ("Iridescence texture", "Irisiertextur"),
        "iridescenceThickness" => ("Iridescence thickness texture", "Irisier-Dickentextur"),
        _ => ("Anisotropy texture", "Anisotropietextur"),
    }
}

fn extension_caption(field: &str) -> (&'static str, &'static str) {
    match field {
        "clearcoat" => ("Clearcoat", "Klarlack"),
        "clearcoatRoughness" => ("Clearcoat roughness", "Klarlack-Rauheit"),
        "transmission" => ("Transmission", "Lichtdurchlass"),
        "specular" => ("Specular", "Spiegelung"),
        "specularColor" => ("Specular colour", "Spiegelfarbe"),
        "sheenColor" => ("Sheen colour", "Schimmerfarbe"),
        "sheenRoughness" => ("Sheen roughness", "Schimmer-Rauheit"),
        "iridescence" => ("Iridescence", "Irisieren"),
        "anisotropy" => ("Anisotropy", "Anisotropie"),
        "anisotropyRotation" => ("Anisotropy rotation (degrees)", "Anisotropiedrehung (Grad)"),
        "iridescenceIor" => ("Iridescence index of refraction", "Irisier-Brechungsindex"),
        "iridescenceThicknessMinimum" => ("Iridescence thickness minimum (nm)", "Kleinste Irisierdicke (nm)"),
        "iridescenceThicknessMaximum" => ("Iridescence thickness maximum (nm)", "Größte Irisierdicke (nm)"),
        "thickness" => ("Thickness", "Dicke"),
        "attenuationDistance" => ("Absorption distance (blank for none)", "Absorptionsweite (leer für keine)"),
        "dispersion" => ("Dispersion", "Dispersion"),
        "attenuationColor" => ("Absorption colour", "Absorptionsfarbe"),
        "ior" => ("Index of refraction", "Brechungsindex"),
        _ => ("Emissive strength", "Leuchtstärke"),
    }
}

fn camera_rows(document: &GltfDocument, index: usize, locale: Locale) -> Vec<Row> {
    let Some(camera) = document.cameras.get(index) else { return Vec::new() };
    let id = format!("camera-{index}");
    let field = |name: &str, en: &str, de: &str, value: String| property(&id, name, text(locale, en, de), InputKind::Number, value);
    let optional_number = |name: &str, en: &str, de: &str, value: String| property(&id, name, text(locale, en, de), InputKind::Text, value);
    let mut rows = vec![property(&id, "name", text(locale, "Camera name", "Kameraname"), InputKind::Text, camera.name.clone().unwrap_or_default())];
    match &camera.projection {
        GltfCameraProjection::Perspective(lens) => rows.extend([
            field("yfov", "Vertical field of view (degrees)", "Vertikaler Bildwinkel (Grad)", number(lens.yfov.to_degrees())),
            optional_number("aspectRatio", "Aspect ratio (blank for automatic)", "Seitenverhältnis (leer für automatisch)", lens.aspect_ratio.map_or_else(String::new, number)),
            field("znear", "Near plane", "Nahe Ebene", number(lens.znear)),
            optional_number("zfar", "Far plane (blank for none)", "Ferne Ebene (leer für keine)", lens.zfar.map_or_else(String::new, number)),
        ]),
        GltfCameraProjection::Orthographic(lens) => rows.extend([
            field("xmag", "Half width", "Halbe Breite", number(lens.xmag)),
            field("ymag", "Half height", "Halbe Höhe", number(lens.ymag)),
            field("znear", "Near plane", "Nahe Ebene", number(lens.znear)),
            field("zfar", "Far plane", "Ferne Ebene", number(lens.zfar)),
        ]),
    }
    rows
}

fn light_rows(document: &GltfDocument, index: usize, locale: Locale) -> Vec<Row> {
    let Some(light) = lights(document).get(index).cloned() else { return Vec::new() };
    let id = format!("light-{index}");
    let word = |key: &str| match member(&light, key) {
        Some(GltfJson::String(value)) => value.clone(),
        _ => String::new(),
    };
    let value = |of: Option<&GltfJson>, default: f64| match of {
        Some(GltfJson::Number(value)) => *value,
        _ => default,
    };
    let color = match member(&light, "color") {
        Some(GltfJson::Array(parts)) if parts.len() == 3 => std::array::from_fn(|at| value(parts.get(at), 1.0)),
        _ => [1.0; 3],
    };
    let kind = word("type");
    let mut rows = vec![
        fact(locale, "Light", "Licht", light_kind(&kind, locale)),
        property(&id, "name", text(locale, "Light name", "Lichtname"), InputKind::Text, word("name")),
        property(&id, "color", text(locale, "Light colour", "Lichtfarbe"), InputKind::Color, hex_of_linear(color)),
        property(&id, "intensity", text(locale, "Intensity", "Stärke"), InputKind::Number, number(value(member(&light, "intensity"), 1.0))),
    ];
    if kind != "directional" {
        let range = member(&light, "range").map_or_else(String::new, |range| number(value(Some(range), 0.0)));
        rows.push(property(&id, "range", text(locale, "Range (blank for none)", "Reichweite (leer für keine)"), InputKind::Text, range));
    }
    if kind == "spot" {
        let spot = member(&light, "spot");
        for (name, en, de, default) in [("innerConeAngle", "Inner cone (degrees)", "Innerer Kegel (Grad)", 0.0), ("outerConeAngle", "Outer cone (degrees)", "Äußerer Kegel (Grad)", std::f64::consts::FRAC_PI_4)] {
            rows.push(property(&id, name, text(locale, en, de), InputKind::Number, number(value(spot.and_then(|spot| member(spot, name)), default).to_degrees())));
        }
    }
    rows
}

fn light_kind(kind: &str, locale: Locale) -> &str {
    match kind {
        "point" => text(locale, "Point light", "Punktlicht"),
        "spot" => text(locale, "Spot light", "Spotlicht"),
        "directional" => text(locale, "Directional light", "Richtungslicht"),
        other => other,
    }
}

fn texture_rows(snapshot: &GltfSnapshot, id: &str, index: usize, locale: Locale) -> Vec<Row> {
    let Some(texture) = snapshot.document.textures.get(index) else { return Vec::new() };
    let mut rows = vec![
        property(id, "name", text(locale, "Name", "Name"), InputKind::Text, texture.name.clone().unwrap_or_default()),
        property(id, "source", text(locale, "Image number", "Bildnummer"), InputKind::Number, optional(texture.source)),
        property(id, "sampler", text(locale, "Sampler number", "Samplernummer"), InputKind::Number, optional(texture.sampler)),
    ];
    rows.extend(texture_picture(snapshot, "texture", index, locale));
    rows.extend(save_row(snapshot, index, "texture.save".into(), None, locale));
    if let Some((at, sampler)) = texture.sampler.and_then(|at| snapshot.document.samplers.get(at).map(|sampler| (at, sampler))) {
        let id = format!("sampler-{at}");
        let wraps = vec![("10497", text(locale, "Repeat", "Wiederholen")), ("33071", text(locale, "Clamp to edge", "Am Rand festhalten")), ("33648", text(locale, "Mirrored repeat", "Gespiegelt wiederholen"))];
        let magnifications = vec![("9729", text(locale, "Linear", "Linear")), ("9728", text(locale, "Nearest", "Nächster"))];
        let minifications = vec![("9729", text(locale, "Linear", "Linear")), ("9728", text(locale, "Nearest", "Nächster")), ("9987", text(locale, "Linear, linear mipmaps", "Linear, lineare Mipmaps")), ("9985", text(locale, "Linear, nearest mipmap", "Linear, nächste Mipmap")), ("9986", text(locale, "Nearest, linear mipmaps", "Nächster, lineare Mipmaps")), ("9984", text(locale, "Nearest, nearest mipmap", "Nächster, nächste Mipmap"))];
        for (name, en, de, value, options) in [("wrapS", "Wrap across", "Wiederholung quer", sampler.wrap_s, wraps.clone()), ("wrapT", "Wrap down", "Wiederholung längs", sampler.wrap_t, wraps), ("magFilter", "Magnification", "Vergrößerung", sampler.mag_filter.unwrap_or(9729), magnifications), ("minFilter", "Minification", "Verkleinerung", sampler.min_filter.unwrap_or(9987), minifications)] {
            rows.push(Row::Select { key: format!("{id}.{name}"), caption: text(locale, en, de).into(), value: value.to_string(), options: choices(&options), action: "gltfSetProperty", args: vec![("id", id.clone()), ("field", name.into())] });
        }
    }
    rows
}

fn animation_rows(document: &GltfDocument, id: &str, index: usize, locale: Locale) -> Vec<Row> {
    let Some(animation) = document.animations.get(index) else { return Vec::new() };
    let edit = |key: String, caption: String, kind: InputKind, value: String, field: &str, at: usize| input(key, caption, kind, value, "gltfSetProperty", vec![("id", id.into()), ("field", field.into()), ("row", at.to_string())]);
    let mut rows = vec![property(id, "name", text(locale, "Name", "Name"), InputKind::Text, animation.name.clone().unwrap_or_default())];
    for (at, sampler) in animation.samplers.iter().enumerate() {
        let value = match sampler.interpolation {
            GltfInterpolation::Linear => "LINEAR",
            GltfInterpolation::Step => "STEP",
            GltfInterpolation::CubicSpline => "CUBICSPLINE",
        };
        let options = vec![("LINEAR", text(locale, "Linear", "Linear")), ("STEP", text(locale, "Step", "Stufen")), ("CUBICSPLINE", text(locale, "Cubic spline", "Kubischer Spline"))];
        rows.push(Row::Select { key: format!("sampler.{at}"), caption: format!("{} {at}: {}", text(locale, "Sampler", "Sampler"), text(locale, "interpolation", "Interpolation")), value: value.into(), options: choices(&options), action: "gltfSetProperty", args: vec![("id", id.into()), ("field", "interpolation".into()), ("row", at.to_string())] });
    }
    for (at, channel) in animation.channels.iter().enumerate() {
        rows.push(edit(format!("channel.{at}"), format!("{} {at}: {}", text(locale, "Channel", "Kanal"), text(locale, "target node number", "Zielknotennummer")), InputKind::Number, optional(channel.target.node), "target", at));
    }
    for (key, en, de, action) in [
        ("add-translation", "Add translation channel — node name or number", "Positionskanal hinzufügen — Knotenname oder Nummer", "gltfAppendTranslationTrack"),
        ("add-rotation", "Add rotation channel — node name or number", "Drehungskanal hinzufügen — Knotenname oder Nummer", "gltfAppendRotationTrack"),
        ("add-scale", "Add scale channel — node name or number", "Skalierungskanal hinzufügen — Knotenname oder Nummer", "gltfAppendScaleTrack"),
        ("add-weights", "Add morph-weight channel — node name or number", "Morph-Gewicht-Kanal hinzufügen — Knotenname oder Nummer", "gltfAppendWeightsTrack"),
    ] {
        rows.push(input(key, text(locale, en, de), InputKind::Text, "", action, vec![("id", id.into())]));
    }
    rows.push(button(locale, "delete-animation", "Delete animation", "Animation löschen", "gltfDeleteAnimation", vec![("id", id.into())]));
    rows
}

/// ➕️ What can be added while nothing is selected.
fn creation_rows(locale: Locale) -> Vec<Row> {
    let mut rows = Vec::new();
    for (shape, en, de) in [("box", "Add box", "Quader hinzufügen"), ("plane", "Add plane", "Ebene hinzufügen"), ("sphere", "Add sphere", "Kugel hinzufügen"), ("cylinder", "Add cylinder", "Zylinder hinzufügen"), ("cone", "Add cone", "Kegel hinzufügen"), ("torus", "Add torus", "Torus hinzufügen")] {
        rows.push(button(locale, shape, en, de, "gltfAddShape", vec![("shape", shape.into())]));
    }
    for (kind, en, de) in [("point", "Add point light", "Punktlicht hinzufügen"), ("spot", "Add spot light", "Spotlicht hinzufügen"), ("directional", "Add directional light", "Richtungslicht hinzufügen")] {
        rows.push(button(locale, kind, en, de, "gltfAddLight", vec![("kind", kind.into())]));
    }
    for (kind, en, de) in [("perspective", "Add perspective camera", "Perspektivkamera hinzufügen"), ("orthographic", "Add orthographic camera", "Orthografische Kamera hinzufügen")] {
        rows.push(button(locale, kind, en, de, "gltfAddCamera", vec![("kind", kind.into())]));
    }
    rows.push(button(locale, "scene", "Add scene", "Szene hinzufügen", "gltfAddScene", Vec::new()));
    rows.push(button(locale, "node", "Add empty node", "Leeren Knoten hinzufügen", "gltfAddNode", Vec::new()));
    rows.push(button(locale, "material", "Add material", "Material hinzufügen", "gltfAddMaterial", Vec::new()));
    rows
}

fn document_rows(locale: Locale) -> Vec<Row> {
    let mut rows = vec![
        button(locale, "open", "Open files", "Dateien öffnen", "gltfOpenFiles", vec![("mode", "open".into())]),
        button(locale, "import", "Import into scene", "In Szene importieren", "gltfOpenFiles", vec![("mode", "add".into())]),
    ];
    for (format, en, de) in [("glb", "Save as .glb", "Als .glb speichern"), ("gltf", "Save as .gltf", "Als .gltf speichern")] {
        rows.push(button(locale, format, en, de, "gltfExportFile", vec![("format", format.into())]));
    }
    rows.push(button(locale, "clean", "Remove unused", "Ungenutztes entfernen", "gltfCleanUnused", Vec::new()));
    rows.push(button(locale, "picture", "Save picture", "Bild speichern", "gltfExportPicture", Vec::new()));
    rows
}

fn rows(snapshot: &GltfSnapshot, id: &str, locale: Locale) -> Vec<Row> {
    let document = &snapshot.document;
    let at = |family| entity_index(id, family);
    if let Some(index) = at("node") {
        node_rows(document, id, index, locale)
    } else if let Some(index) = at("material") {
        material_rows(snapshot, id, index, locale)
    } else if let Some(index) = at("camera") {
        camera_rows(document, index, locale)
    } else if let Some((index, scene)) = at("scene").and_then(|index| document.scenes.get(index).map(|scene| (index, scene))) {
        let mut rows = vec![name_row(id, &scene.name, locale), fact(locale, "Root nodes", "Wurzelknoten", scene.nodes.len()), fact(locale, "Default scene", "Standardszene", if document.scene == Some(index) { text(locale, "Yes", "Ja") } else { text(locale, "No", "Nein") })];
        if document.scene != Some(index) { rows.push(button(locale, format!("{id}.default"), "Set as default scene", "Als Standardszene festlegen", "gltfSetDefaultScene", vec![("id", id.into())])); }
        rows
    } else if let Some(index) = at("texture") {
        texture_rows(snapshot, id, index, locale)
    } else if let Some((index, image)) = at("image").and_then(|index| document.images.get(index).map(|image| (index, image))) {
        let mut rows = vec![fact(locale, "MIME type", "MIME-Typ", image.mime_type.clone().unwrap_or_default())];
        rows.extend(picture(snapshot, "image", index, locale));
        rows.push(button(locale, "replace", "Replace from a file", "Aus Datei ersetzen", "gltfOpenFiles", vec![("mode", "image".into()), ("id", id.into())]));
        rows.push(button(locale, "save", "Save image", "Bild speichern", "gltfExportFile", vec![("image", index.to_string())]));
        rows
    } else if let Some(index) = at("animation") {
        animation_rows(document, id, index, locale)
    } else if at("asset").is_some() {
        let asset = &document.asset;
        let mut rows = vec![
            fact(locale, "glTF version", "glTF-Version", &asset.version),
            property(id, "generator", text(locale, "Generator", "Erzeugt von"), InputKind::Text, asset.generator.clone().unwrap_or_default()),
            property(id, "copyright", text(locale, "Copyright", "Urheberrecht"), InputKind::Text, asset.copyright.clone().unwrap_or_default()),
            fact(locale, "Extensions used", "Verwendete Erweiterungen", document.extensions_used.join(", ")),
        ];
        rows.extend(variants::manage_rows(document, locale));
        rows
    } else if let Some(index) = at("mesh") {
        mesh_rows(document, index, None, locale)
    } else {
        creation_rows(locale)
    }
}

fn control(id: &str, caption: &str, mut child: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let caption = label(caption)?;
    child.accessibility.label = Some(caption.clone());
    semio_ui_contract::tree_item(caption).try_id(id).map_err(|_| full())?.try_child(child).map_err(|_| full())?.try_build().map_err(|_| full())
}

/// 🎯️ The entity the inspector shows: a selected material before the first selected entity, so that it can be assigned to the selected nodes.
pub fn focus(selected: &[String]) -> String {
    selected.iter().find(|id| entity_index(id, "material").is_some()).or(selected.first()).cloned().unwrap_or_default()
}

fn entity_name(document: &GltfDocument, id: &str, locale: Locale) -> String {
    let at = |family| entity_index(id, family);
    let named = |name: &Option<String>, en: &str, de: &str, index: usize| name.clone().unwrap_or_else(|| format!("{} {index}", text(locale, en, de)));
    at("node").and_then(|index| document.nodes.get(index).map(|node| named(&node.name, "Node", "Knoten", index)))
        .or_else(|| at("material").and_then(|index| document.materials.get(index).map(|material| named(&material.name, "Material", "Material", index))))
        .or_else(|| at("mesh").and_then(|index| document.meshes.get(index).map(|mesh| named(&mesh.name, "Mesh", "Mesh", index))))
        .or_else(|| at("camera").and_then(|index| document.cameras.get(index).map(|camera| named(&camera.name, "Camera", "Kamera", index))))
        .or_else(|| at("scene").and_then(|index| document.scenes.get(index).map(|scene| named(&scene.name, "Scene", "Szene", index))))
        .or_else(|| at("texture").and_then(|index| document.textures.get(index).map(|texture| named(&texture.name, "Texture", "Textur", index))))
        .or_else(|| at("image").and_then(|index| document.images.get(index).map(|image| named(&image.name, "Image", "Bild", index))))
        .or_else(|| at("animation").and_then(|index| document.animations.get(index).map(|animation| named(&animation.name, "Animation", "Animation", index))))
        .unwrap_or_else(|| if at("asset").is_some() { text(locale, "Document", "Dokument").to_string() } else { id.to_string() })
}

/// 🧮️ Describes the focused fields and the node actions available with several entities selected.
fn selection_row(document: &GltfDocument, selected: &[String], id: &str, locale: Locale) -> Option<Row> {
    let count = selected.len();
    (count > 1).then(|| {
        let name: String = entity_name(document, id, locale).chars().take(24).collect();
        let mut detail = format!("{}{name}{}", text(locale, "Fields edit “", "Felder ändern „"), text(locale, "”.", "“."));
        if !chosen_nodes(document, selected).is_empty() {
            detail.push_str(text(locale, " Delete and duplicate apply to selected nodes.", " Löschen und Duplizieren betreffen ausgewählte Knoten."));
        }
        Row::Fact(format!("{count} {}", text(locale, "selected", "ausgewählt")), detail)
    })
}

fn required_extension_notices(document: &GltfDocument, locale: Locale) -> Vec<String> {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::SUPPORTED_EXTENSIONS;

    document.extensions_required.iter()
        .filter(|name| !SUPPORTED_EXTENSIONS.contains(&name.as_str()))
        .map(|name| format!("{}: {} {name} {}",
            text(locale, "Error", "Fehler"),
            text(locale, "The required extension", "Die erforderliche Erweiterung"),
            text(locale,
                "is not supported; the content is kept unchanged but may show incompletely.",
                "wird nicht unterstützt; der Inhalt bleibt unverändert, wird aber womöglich unvollständig angezeigt.",
            ),
        ))
        .collect()
}

/// 🔍️ The inspector body for the focused entity; only the visible window of its rows is built.
pub fn render(snapshot: &GltfSnapshot, selected: &[String], windows: &TreeWindows<'_>, locale: Locale, controller: &'static str) -> UiAssemblyResult<BuiltNode> {
    let id = focus(selected);
    let title = if id.is_empty() { text(locale, "Add", "Hinzufügen") } else { text(locale, "Properties", "Eigenschaften") };
    let fields: Vec<(usize, Row)> = selection_row(&snapshot.document, selected, &id, locale).into_iter().chain(rows(snapshot, &id, locale)).enumerate().collect();
    let document: Vec<(usize, Row)> = document_rows(locale).into_iter().enumerate().collect();
    let arguments_of = |args: &[(&'static str, String)]| arguments(&args.iter().map(|(key, value)| (*key, value.as_str())).collect::<Vec<_>>());
    let render_row = |(position, row): &(usize, Row)| match row {
            Row::Fact(name, value) => tree_item_desc(format!("gltf-inspector.fact:{position}"), label(&format!("{name}: {value}"))?, None),
            Row::Input { key, caption, kind, value, action, args } => input_row(&format!("gltf-inspector.{key}"), caption, *kind, value, controller, action, arguments_of(args)?),
            Row::Button { key, caption, action, args } => tree_item_with_action(format!("gltf-inspector.action:{key}"), label(caption)?, None, ActionFactory::new(controller).action(action, arguments_of(args)?)?),
            Row::Slider { key, caption, value, minimum, maximum, action, args } => {
                let (action, args) = ActionFactory::new(controller).action(action, arguments_of(args)?)?;
                let slider = semio_ui_contract::slider(*value).min(*minimum).max(*maximum).step(0.01).precision(2).try_id(format!("gltf-inspector.{key}.input")).map_err(|_| full())?;
                let slider = match args {
                    Some(args) => slider.try_on_with(Trigger::Change, action, args),
                    None => slider.try_on(Trigger::Change, action),
                }
                .map_err(|_| full())?;
                control(&format!("gltf-inspector.{key}"), caption, slider.try_build().map_err(|_| full())?)
            }
            Row::Toggle { key, caption, on, action, args } => {
                let (action, args) = ActionFactory::new(controller).action(action, arguments_of(args)?)?;
                let toggle = semio_ui_contract::toggle(*on).try_id(format!("gltf-inspector.{key}.input")).map_err(|_| full())?;
                let toggle = match args {
                    Some(args) => toggle.try_on_with(Trigger::Change, action, args),
                    None => toggle.try_on(Trigger::Change, action),
                }
                .map_err(|_| full())?;
                control(&format!("gltf-inspector.{key}"), caption, toggle.try_build().map_err(|_| full())?)
            }
            Row::Select { key, caption, value, options, action, args } => {
                let (action, args) = ActionFactory::new(controller).action(action, arguments_of(args)?)?;
                let mut select = semio_ui_contract::select(UiText::try_from_str(value).ok_or_else(full)?).try_id(format!("gltf-inspector.{key}.input")).map_err(|_| full())?;
                for (option, name) in options {
                    select = select.try_item(UiText::try_from_str(option).ok_or_else(full)?, label(name)?).map_err(|_| full())?;
                }
                let select = match args {
                    Some(args) => select.try_on_with(Trigger::Change, action, args),
                    None => select.try_on(Trigger::Change, action),
                }
                .map_err(|_| full())?;
                control(&format!("gltf-inspector.{key}"), caption, select.try_build().map_err(|_| full())?)
            }
            Row::Picture { key, caption, source } => semio_ui_contract::tree_item(label(caption)?)
                .try_id(format!("gltf-inspector.picture:{key}"))
                .map_err(|_| full())?
                .try_child(semio_plugin::image_with_source(&format!("gltf-inspector.picture:{key}.image"), source, label(caption)?)?)
                .map_err(|_| full())?
                .try_build()
                .map_err(|_| full()),
    };
    let notices: Vec<_> = required_extension_notices(&snapshot.document, locale).into_iter().enumerate().collect();
    let builder = PanelTreeBuilder::new("gltf-inspector")?;
    let builder = if notices.is_empty() { builder } else {
        builder.window_section(windows, "gltf-inspector.required-extensions", Some(label(text(locale, "Required extensions", "Erforderliche Erweiterungen"))?), true, &notices, |(index, notice)| {
            tree_item_desc(format!("gltf-inspector.required-extension:{index}"), label(notice)?, Some("/extensionsRequired".into()))
        })?
    };
    let builder = builder.window_section(windows, "gltf-inspector.fields", Some(label(title)?), true, &fields, &render_row)?;
    let builder = if let Some(animation) = entity_index(&id, "animation") { keyframes::append(builder, windows, snapshot, &id, animation, locale, &render_row)? } else { builder };
    builder.window_section(windows, "gltf-inspector.document", Some(label(text(locale, "Document", "Dokument"))?), true, &document, render_row)?.build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
