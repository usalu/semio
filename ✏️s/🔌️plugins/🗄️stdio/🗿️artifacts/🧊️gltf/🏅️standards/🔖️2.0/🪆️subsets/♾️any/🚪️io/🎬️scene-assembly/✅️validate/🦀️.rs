//! ✅️ Findings for the common errors the Khronos validator reports. Reads the document and index bytes, never vertex data.
//!
//! @see https://github.com/KhronosGroup/glTF-Validator/blob/main/ISSUES.md

use super::body::{attribute, render_mode};
use super::{GltfFinding, GltfSeverity};
use crate::standards::v2_0::subsets::any::io::{data_uri, decode_indices_with, draco_mesh_with, draco_needed, element_size, is_index_component, json_index, json_member, view_bytes_with, DracoRefusal, GltfReadContext, MAX_DECODED_VIEW_BYTES};
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessorType, GltfCameraProjection, GltfComponentType, GltfDocument, GltfJson};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use std::collections::HashMap;

/// 🧩️ Extensions whose meaning the assembly honours.
pub const SUPPORTED_EXTENSIONS: [&str; 21] = [
    super::gpu_instancing::EXTENSION,
    "EXT_meshopt_compression",
    "EXT_texture_webp",
    "KHR_draco_mesh_compression",
    "KHR_lights_punctual",
    "KHR_materials_anisotropy",
    "KHR_materials_clearcoat",
    "KHR_materials_dispersion",
    "KHR_materials_emissive_strength",
    "KHR_materials_ior",
    "KHR_materials_iridescence",
    "KHR_materials_sheen",
    "KHR_materials_specular",
    "KHR_materials_transmission",
    "KHR_materials_unlit",
    "KHR_materials_variants",
    "KHR_materials_volume",
    "KHR_mesh_quantization",
    "KHR_texture_basisu",
    "KHR_texture_transform",
    "KHR_xmp_json_ld",
];

struct Report<'a>(&'a mut Vec<GltfFinding>);

impl Report<'_> {
    fn error(&mut self, code: &'static str, pointer: String, en: &str, de: &str) {
        self.0.push(GltfFinding::new(GltfSeverity::Error, code, pointer, en, de));
    }

    fn warning(&mut self, code: &'static str, pointer: String, en: &str, de: &str) {
        self.0.push(GltfFinding::new(GltfSeverity::Warning, code, pointer, en, de));
    }

    fn reference(&mut self, index: Option<usize>, length: usize, pointer: impl FnOnce() -> String) {
        if let Some(index) = index.filter(|index| *index >= length) {
            self.error("missing-reference", pointer(), &format!("Index {index} does not exist."), &format!("Index {index} existiert nicht."));
        }
    }
}

pub(super) fn validate(reader: &GltfReadContext<'_>, snapshot: &GltfSnapshot, findings: &mut Vec<GltfFinding>) {
    let mut report = Report(findings);
    let document = &snapshot.document;
    if !document.asset.version.starts_with("2.") {
        report.error("unsupported-version", "/asset/version".into(), "Only glTF 2.x is supported.", "Nur glTF 2.x wird unterstützt.");
    }
    for name in &document.extensions_required {
        if !SUPPORTED_EXTENSIONS.contains(&name.as_str()) {
            report.error("unsupported-required-extension", "/extensionsRequired".into(), &format!("The required extension {name} is not supported; the content is kept unchanged but may show incompletely."), &format!("Die erforderliche Erweiterung {name} wird nicht unterstützt; der Inhalt bleibt unverändert, wird aber womöglich unvollständig angezeigt."));
        }
        if !document.extensions_used.contains(name) {
            report.warning("required-extension-not-used", "/extensionsRequired".into(), &format!("{name} is required but not listed in extensionsUsed."), &format!("{name} ist erforderlich, fehlt aber in extensionsUsed."));
        }
    }
    for name in document.extensions_used.iter().filter(|name| !SUPPORTED_EXTENSIONS.contains(&name.as_str()) && !document.extensions_required.contains(name)) {
        report.0.push(GltfFinding::new(GltfSeverity::Info, "unsupported-extension", "/extensionsUsed", &format!("The extension {name} is kept but not shown."), &format!("Die Erweiterung {name} bleibt erhalten, wird aber nicht angezeigt.")));
    }
    let oversized = reader.decoded_bytes() > MAX_DECODED_VIEW_BYTES;
    let draco = document.meshes.iter().flat_map(|mesh| &mesh.primitives).any(|primitive| crate::standards::v2_0::subsets::any::io::draco_extension(primitive).is_some());
    let required = document.extensions_required.iter().any(|name| name == "EXT_meshopt_compression");
    let missing_fallback = || document.buffer_views.iter().enumerate()
        .filter(|(_, view)| json_member(view.extensions.as_ref(), "EXT_meshopt_compression").is_some())
        .any(|(index, _)| crate::standards::v2_0::subsets::any::io::meshopt_core_fallback(document, &snapshot.buffers, index, required).is_none());
    if oversized && (draco || missing_fallback()) {
        report.error("compressed-data-too-large", "/bufferViews".into(), "The compressed data unpacks to more than can be shown.", "Die komprimierten Daten sind entpackt größer als darstellbar.");
    }
    for (index, buffer) in document.buffers.iter().enumerate() {
        let length = snapshot.buffers.get(index).map_or(0, Vec::len);
        let fallback = crate::standards::v2_0::subsets::any::io::export::is_absent_required_meshopt_fallback(snapshot, index);
        if length >= buffer.byte_length || fallback {
            continue;
        }
        let pointer = format!("/buffers/{index}");
        match buffer.uri.as_deref() {
            Some(uri) if data_uri::has_scheme(uri) => report.error("invalid-data-uri", pointer, "The embedded data of the buffer cannot be decoded or is too short.", "Die eingebetteten Daten des Puffers sind nicht lesbar oder zu kurz."),
            Some(_) if length == 0 => report.error("unresolved-uri", pointer, "The external buffer file is missing. Open it together with the document.", "Die externe Pufferdatei fehlt. Öffnen Sie sie zusammen mit dem Dokument."),
            _ => report.error("buffer-too-short", pointer, "The buffer holds fewer bytes than it declares.", "Der Puffer enthält weniger Bytes als angegeben."),
        }
    }
    for (index, view) in document.buffer_views.iter().enumerate() {
        report.reference(Some(view.buffer), document.buffers.len(), || format!("/bufferViews/{index}/buffer"));
        let length = document.buffers.get(view.buffer).map_or(0, |buffer| buffer.byte_length);
        if view.byte_offset.checked_add(view.byte_length).is_none_or(|end| end > length) {
            report.error("buffer-view-out-of-bounds", format!("/bufferViews/{index}"), "The bufferView reaches beyond its buffer.", "Die BufferView reicht über ihren Puffer hinaus.");
        }
        if view.byte_stride.is_some_and(|stride| !(4..=252).contains(&stride) || stride % 4 != 0) {
            report.warning("invalid-byte-stride", format!("/bufferViews/{index}/byteStride"), "byteStride must be a multiple of 4 between 4 and 252.", "byteStride muss ein Vielfaches von 4 zwischen 4 und 252 sein.");
        }
    }
    for (index, accessor) in document.accessors.iter().enumerate() {
        let pointer = format!("/accessors/{index}");
        report.reference(accessor.buffer_view, document.buffer_views.len(), || format!("{pointer}/bufferView"));
        if let Some(sparse) = &accessor.sparse {
            report.reference(Some(sparse.indices.buffer_view), document.buffer_views.len(), || format!("{pointer}/sparse/indices/bufferView"));
            report.reference(Some(sparse.values.buffer_view), document.buffer_views.len(), || format!("{pointer}/sparse/values/bufferView"));
            if sparse.count > accessor.count || !is_index_component(sparse.indices.component_type) {
                report.error("invalid-sparse-accessor", format!("{pointer}/sparse"), "The sparse substitution is inconsistent.", "Die spärliche Ersetzung ist inkonsistent.");
            }
        }
        if accessor.count == 0 {
            report.error("empty-accessor", format!("{pointer}/count"), "An accessor needs at least one element.", "Ein Accessor braucht mindestens ein Element.");
        }
        let Some(view) = accessor.buffer_view.and_then(|view| document.buffer_views.get(view)) else { continue };
        let size = element_size(accessor.component_type, accessor.kind);
        let stride = view.byte_stride.unwrap_or(size);
        let end = accessor.count.saturating_sub(1).checked_mul(stride).and_then(|end| end.checked_add(accessor.byte_offset)).and_then(|end| end.checked_add(size));
        if stride < size || end.is_none_or(|end| end > view.byte_length) {
            report.error("accessor-out-of-bounds", pointer.clone(), "The accessor reaches beyond its bufferView.", "Der Accessor reicht über seine BufferView hinaus.");
        }
        if (accessor.byte_offset % accessor.component_type.byte_size()) != 0 {
            report.warning("accessor-misaligned", format!("{pointer}/byteOffset"), "The offset is not a multiple of the component size.", "Der Versatz ist kein Vielfaches der Komponentengröße.");
        }
    }
    let accessors = document.accessors.len();
    let mut highest: HashMap<usize, Option<u32>> = HashMap::new();
    for (mesh_index, mesh) in document.meshes.iter().enumerate() {
        for (primitive_index, primitive) in mesh.primitives.iter().enumerate() {
            let pointer = format!("/meshes/{mesh_index}/primitives/{primitive_index}");
            report.reference(primitive.material, document.materials.len(), || format!("{pointer}/material"));
            report.reference(primitive.indices, accessors, || format!("{pointer}/indices"));
            for (name, accessor) in primitive.attributes.iter().chain(primitive.targets.iter().flat_map(|target| target.0.iter())) {
                report.reference(Some(*accessor), accessors, || format!("{pointer}/attributes/{name}"));
            }
            if draco_needed(document, primitive) {
                if let Err(refusal) = draco_mesh_with(reader, &snapshot.buffers, primitive) {
                    let code = match refusal {
                        DracoRefusal::Version { .. } | DracoRefusal::Unsupported(_) => "unsupported-draco",
                        DracoRefusal::TooLarge => "compressed-data-too-large",
                        DracoRefusal::NotDraco | DracoRefusal::Malformed(_) | DracoRefusal::MissingAttribute(_) => "invalid-draco",
                    };
                    report.error(code, format!("{pointer}/extensions/KHR_draco_mesh_compression"), &format!("The Draco geometry cannot be decoded and is not shown. It is saved unchanged ({refusal})."), &format!("Die Draco-Geometrie kann nicht dekodiert werden und wird nicht angezeigt. Sie wird unverändert gespeichert ({refusal})."));
                    continue;
                }
            }
            if render_mode(primitive.mode.unwrap_or(4)).is_none() {
                report.error("invalid-primitive-mode", format!("{pointer}/mode"), "The primitive mode is not one of 0 to 6.", "Der Primitivmodus liegt nicht zwischen 0 und 6.");
            }
            let Some(position) = attribute(&primitive.attributes, "POSITION").and_then(|accessor| document.accessors.get(accessor)) else {
                report.error("missing-position", format!("{pointer}/attributes"), "The primitive has no POSITION and is not shown.", "Das Primitiv hat keine POSITION und wird nicht angezeigt.");
                continue;
            };
            if position.min.as_ref().is_none_or(|min| min.len() != 3) || position.max.as_ref().is_none_or(|max| max.len() != 3) {
                report.error("missing-position-bounds", format!("{pointer}/attributes/POSITION"), "The POSITION accessor needs min and max.", "Der POSITION-Accessor braucht min und max.");
            }
            if position.kind != GltfAccessorType::Vec3 {
                report.error("invalid-attribute-type", format!("{pointer}/attributes/POSITION"), "POSITION must be VEC3.", "POSITION muss VEC3 sein.");
            }
            for (name, accessor) in primitive.attributes.iter().chain(primitive.targets.iter().flat_map(|target| target.0.iter())) {
                if document.accessors.get(*accessor).is_some_and(|accessor| accessor.count != position.count) {
                    report.error("attribute-count-mismatch", format!("{pointer}/attributes/{name}"), "All attributes of a primitive need the same count.", "Alle Attribute eines Primitivs brauchen dieselbe Anzahl.");
                }
            }
            for (name, accessor) in primitive.attributes.iter().filter(|(name, _)| name.starts_with("TEXCOORD_")) {
                let fits = document.accessors.get(*accessor).is_some_and(|accessor| accessor.kind == GltfAccessorType::Vec2 && accessor.count == position.count);
                if !fits || !super::readable(reader, snapshot, *accessor) {
                    report.error("unreadable-attribute", format!("{pointer}/attributes/{name}"), "The texture coordinates cannot be read and are shown as zero.", "Die Texturkoordinaten sind nicht lesbar und werden als null angezeigt.");
                }
            }
            if attribute(&primitive.attributes, "JOINTS_1").is_some() && attribute(&primitive.attributes, "WEIGHTS_1").is_some() {
                report.0.push(GltfFinding::new(GltfSeverity::Info, "joint-influences-reduced", format!("{pointer}/attributes/JOINTS_1"), "Vertices are deformed by their four strongest joint influences.", "Eckpunkte werden durch ihre vier stärksten Gelenkeinflüsse verformt."));
            }
            let Some(indices) = primitive.indices.filter(|indices| *indices < accessors) else { continue };
            match *highest.entry(indices).or_insert_with(|| highest_index(reader, snapshot, indices)) {
                Some(highest) if highest as usize >= position.count => report.error("index-out-of-range", format!("{pointer}/indices"), "An index refers to a vertex that does not exist; affected elements are not shown.", "Ein Index verweist auf einen nicht vorhandenen Eckpunkt; betroffene Elemente werden nicht angezeigt."),
                Some(_) => {}
                None => report.error("invalid-indices", format!("{pointer}/indices"), "The indices cannot be read as unsigned integers.", "Die Indizes sind nicht als vorzeichenlose Ganzzahlen lesbar."),
            }
        }
    }
    let nodes = document.nodes.len();
    let mut parents = vec![0usize; nodes];
    for (index, node) in document.nodes.iter().enumerate() {
        let pointer = format!("/nodes/{index}");
        report.reference(node.mesh, document.meshes.len(), || format!("{pointer}/mesh"));
        report.reference(node.camera, document.cameras.len(), || format!("{pointer}/camera"));
        report.reference(node.skin, document.skins.len(), || format!("{pointer}/skin"));
        for child in &node.children {
            report.reference(Some(*child), nodes, || format!("{pointer}/children"));
            if let Some(count) = parents.get_mut(*child) {
                *count += 1;
                if *count == 2 {
                    report.error("node-multiple-parents", format!("/nodes/{child}"), "The node has more than one parent.", "Der Knoten hat mehr als einen Elternknoten.");
                }
            }
        }
        if node.matrix.is_some() && (node.translation.is_some() || node.rotation.is_some() || node.scale.is_some()) {
            report.error("matrix-and-trs", pointer.clone(), "A node has either a matrix or translation, rotation and scale.", "Ein Knoten hat entweder eine Matrix oder Verschiebung, Drehung und Skalierung.");
        }
    }
    cycles(snapshot, &mut report);
    report.reference(document.scene, document.scenes.len(), || "/scene".into());
    for (index, scene) in document.scenes.iter().enumerate() {
        for root in &scene.nodes {
            report.reference(Some(*root), nodes, || format!("/scenes/{index}/nodes"));
            if parents.get(*root).is_some_and(|count| *count > 0) {
                report.warning("scene-root-has-parent", format!("/scenes/{index}/nodes"), "A scene root is also a child of another node.", "Ein Szenenwurzelknoten ist zugleich Kind eines anderen Knotens.");
            }
        }
    }
    for (index, skin) in document.skins.iter().enumerate() {
        report.reference(skin.skeleton, nodes, || format!("/skins/{index}/skeleton"));
        report.reference(skin.inverse_bind_matrices, accessors, || format!("/skins/{index}/inverseBindMatrices"));
        for joint in &skin.joints {
            report.reference(Some(*joint), nodes, || format!("/skins/{index}/joints"));
        }
    }
    for (index, material) in document.materials.iter().enumerate() {
        let pbr = material.pbr_metallic_roughness.as_ref();
        for (slot, texture) in [
            ("baseColorTexture", pbr.and_then(|pbr| pbr.base_color_texture.as_ref()).map(|info| info.index)),
            ("metallicRoughnessTexture", pbr.and_then(|pbr| pbr.metallic_roughness_texture.as_ref()).map(|info| info.index)),
            ("normalTexture", material.normal_texture.as_ref().map(|info| info.index)),
            ("occlusionTexture", material.occlusion_texture.as_ref().map(|info| info.index)),
            ("emissiveTexture", material.emissive_texture.as_ref().map(|info| info.index)),
        ] {
            report.reference(texture, document.textures.len(), || format!("/materials/{index}/{slot}"));
        }
    }
    for (index, texture) in document.textures.iter().enumerate() {
        report.reference(texture.source, document.images.len(), || format!("/textures/{index}/source"));
        report.reference(texture.sampler, document.samplers.len(), || format!("/textures/{index}/sampler"));
        if let Some(webp) = json_member(texture.extensions.as_ref(), "EXT_texture_webp") {
            let pointer = || format!("/textures/{index}/extensions/EXT_texture_webp/source");
            if let Some(image) = json_index(json_member(Some(webp), "source")) {
                report.reference(Some(image), document.images.len(), pointer);
            } else {
                report.error("invalid-webp-source", pointer(), "The WebP texture source must be a nonnegative image index.", "Die WebP-Texturquelle muss ein nichtnegativer Bildindex sein.");
            }
        }
    }
    for (index, image) in document.images.iter().enumerate() {
        report.reference(image.buffer_view, document.buffer_views.len(), || format!("/images/{index}/bufferView"));
        if image.buffer_view.is_some() == image.uri.is_some() {
            report.error("invalid-image-source", format!("/images/{index}"), "An image has exactly one of uri and bufferView.", "Ein Bild hat genau eines von uri und bufferView.");
        }
    }
    for (index, animation) in document.animations.iter().enumerate() {
        for (position, channel) in animation.channels.iter().enumerate() {
            report.reference(Some(channel.sampler), animation.samplers.len(), || format!("/animations/{index}/channels/{position}/sampler"));
            report.reference(channel.target.node, nodes, || format!("/animations/{index}/channels/{position}/target/node"));
        }
        for (position, sampler) in animation.samplers.iter().enumerate() {
            report.reference(Some(sampler.input), accessors, || format!("/animations/{index}/samplers/{position}/input"));
            report.reference(Some(sampler.output), accessors, || format!("/animations/{index}/samplers/{position}/output"));
        }
    }
    if let Some(GltfJson::Array(lights)) = json_member(json_member(document.extensions.as_ref(), "KHR_lights_punctual"), "lights") {
        if lights.is_empty() {
            report.warning("empty-lights", "/extensions/KHR_lights_punctual/lights".into(), "The light list is empty.", "Die Lichtliste ist leer.");
        }
    }
    values(document, &mut report);
}

/// 🎚️ Values glTF does not allow. Mutations store them as they are, so that every undo applies; this is where they show.
fn values(document: &GltfDocument, report: &mut Report<'_>) {
    let factor = |values: &[f64]| values.iter().all(|value| (0.0..=1.0).contains(value));
    for (index, material) in document.materials.iter().enumerate() {
        let pointer = format!("/materials/{index}");
        let surface = material.pbr_metallic_roughness.as_ref();
        for (name, valid) in [
            ("pbrMetallicRoughness/baseColorFactor", surface.is_none_or(|surface| factor(&surface.base_color_factor))),
            ("pbrMetallicRoughness/metallicFactor", surface.is_none_or(|surface| factor(&[surface.metallic_factor]))),
            ("pbrMetallicRoughness/roughnessFactor", surface.is_none_or(|surface| factor(&[surface.roughness_factor]))),
            ("emissiveFactor", factor(&material.emissive_factor)),
            ("occlusionTexture/strength", material.occlusion_texture.as_ref().is_none_or(|info| factor(&[info.strength]))),
            ("alphaCutoff", material.alpha_cutoff >= 0.0),
        ] {
            if !valid {
                report.error("value-out-of-range", format!("{pointer}/{name}"), "The value lies outside the range glTF allows.", "Der Wert liegt außerhalb des in glTF erlaubten Bereichs.");
            }
        }
    }
    for (index, sampler) in document.samplers.iter().enumerate() {
        let wrap = |value: u64| [33071, 33648, 10497].contains(&value);
        for (name, valid) in [
            ("wrapS", wrap(sampler.wrap_s)),
            ("wrapT", wrap(sampler.wrap_t)),
            ("magFilter", sampler.mag_filter.is_none_or(|value| [9728, 9729].contains(&value))),
            ("minFilter", sampler.min_filter.is_none_or(|value| [9728, 9729, 9984, 9985, 9986, 9987].contains(&value))),
        ] {
            if !valid {
                report.error("invalid-sampler-value", format!("/samplers/{index}/{name}"), "The sampler uses a value glTF does not know.", "Der Sampler verwendet einen in glTF unbekannten Wert.");
            }
        }
    }
    let positive = |value: f64| value.is_finite() && value > 0.0;
    for (index, camera) in document.cameras.iter().enumerate() {
        let valid = match &camera.projection {
            GltfCameraProjection::Perspective(lens) => positive(lens.yfov) && positive(lens.znear) && lens.zfar.is_none_or(|far| far > lens.znear) && lens.aspect_ratio.is_none_or(positive),
            GltfCameraProjection::Orthographic(lens) => lens.xmag != 0.0 && lens.ymag != 0.0 && lens.znear >= 0.0 && lens.zfar > lens.znear,
        };
        if !valid {
            report.error("invalid-camera-value", format!("/cameras/{index}"), "The planes, extents or angles of the camera are out of range.", "Ebenen, Ausmaße oder Winkel der Kamera liegen außerhalb des gültigen Bereichs.");
        }
    }
    let targets = |mesh: usize, count: usize| count == 0 || document.meshes.get(mesh).is_none_or(|mesh| mesh.primitives.iter().all(|primitive| primitive.targets.len() == count));
    let arity = |report: &mut Report<'_>, pointer: String| report.error("morph-weight-count", pointer, "The number of weights differs from the number of morph targets.", "Die Anzahl der Gewichte weicht von der Anzahl der Morph-Ziele ab.");
    for (index, mesh) in document.meshes.iter().enumerate() {
        if !targets(index, mesh.weights.len()) {
            arity(report, format!("/meshes/{index}/weights"));
        }
    }
    for (index, node) in document.nodes.iter().enumerate() {
        if !node.weights.is_empty() && node.mesh.is_none_or(|mesh| !targets(mesh, node.weights.len())) {
            arity(report, format!("/nodes/{index}/weights"));
        }
    }
    for (index, skin) in document.skins.iter().enumerate() {
        let mut seen = std::collections::HashSet::new();
        if skin.joints.is_empty() || !skin.joints.iter().all(|joint| seen.insert(*joint)) {
            report.error("invalid-skin-joints", format!("/skins/{index}/joints"), "A skin needs joints, each only once.", "Eine Haut braucht Gelenke, jedes nur einmal.");
        }
        let matrices = skin.inverse_bind_matrices.and_then(|accessor| document.accessors.get(accessor));
        if matrices.is_some_and(|accessor| accessor.kind != GltfAccessorType::Mat4 || accessor.component_type != GltfComponentType::Float || accessor.count < skin.joints.len()) {
            report.error("invalid-inverse-bind-matrices", format!("/skins/{index}/inverseBindMatrices"), "The inverse bind matrices need one float MAT4 per joint.", "Die inversen Bindungsmatrizen brauchen eine Gleitkomma-MAT4 je Gelenk.");
        }
    }
    for (index, image) in document.images.iter().enumerate() {
        if image.buffer_view.is_some() && image.mime_type.is_none() {
            report.error("missing-image-media-type", format!("/images/{index}/mimeType"), "An image in a bufferView needs a media type.", "Ein Bild in einer BufferView braucht einen Medientyp.");
        }
    }
    for (index, animation) in document.animations.iter().enumerate() {
        let mut seen = std::collections::HashSet::new();
        for (position, channel) in animation.channels.iter().enumerate() {
            if channel.target.node.is_some_and(|node| !seen.insert((node, channel.target.path as u8))) {
                report.error("duplicate-animation-target", format!("/animations/{index}/channels/{position}/target"), "Another channel already animates this property.", "Ein anderer Kanal animiert diese Eigenschaft bereits.");
            }
        }
    }
    let lights = json_member(json_member(document.extensions.as_ref(), "KHR_lights_punctual"), "lights");
    let Some(GltfJson::Array(lights)) = lights else { return };
    for (index, light) in lights.iter().enumerate() {
        let number = |value: Option<&GltfJson>, fallback: f64| match value {
            Some(GltfJson::Number(number)) => *number,
            Some(_) => f64::NAN,
            None => fallback,
        };
        let member = |name: &str| json_member(Some(light), name);
        let color = match member("color") {
            Some(GltfJson::Array(channels)) => channels.len() == 3 && channels.iter().all(|channel| (0.0..=1.0).contains(&number(Some(channel), 0.0))),
            other => other.is_none(),
        };
        let kind = match member("type") {
            Some(GltfJson::String(kind)) => kind.as_str(),
            _ => "",
        };
        let spot = member("spot");
        let inner = number(json_member(spot, "innerConeAngle"), 0.0);
        let outer = number(json_member(spot, "outerConeAngle"), std::f64::consts::FRAC_PI_4);
        let cone = kind != "spot" || (inner >= 0.0 && inner < outer && outer <= std::f64::consts::FRAC_PI_2);
        let range = member("range").is_none_or(|range| number(Some(range), 0.0) > 0.0);
        if !["directional", "point", "spot"].contains(&kind) || !color || !cone || !range || !(number(member("intensity"), 1.0) >= 0.0) {
            report.error("invalid-light-value", format!("/extensions/KHR_lights_punctual/lights/{index}"), "The light has values glTF does not allow.", "Das Licht hat Werte, die glTF nicht erlaubt.");
        }
    }
}

/// 🔝️ The largest index of an accessor; plain accessors are scanned in place.
fn highest_index(reader: &GltfReadContext<'_>, snapshot: &GltfSnapshot, index: usize) -> Option<u32> {
    let document = &snapshot.document;
    let accessor = &document.accessors[index];
    if !is_index_component(accessor.component_type) || accessor.kind != GltfAccessorType::Scalar || accessor.normalized {
        return None;
    }
    match accessor.buffer_view.filter(|_| accessor.sparse.is_none()) {
        Some(view) => {
            let size = accessor.component_type.byte_size();
            let bytes = view_bytes_with(reader, &snapshot.buffers, view).ok()?;
            let end = accessor.count.checked_mul(size).and_then(|length| length.checked_add(accessor.byte_offset))?;
            Some(bytes.get(accessor.byte_offset..end)?.chunks_exact(size).map(|value| value.iter().rev().fold(0u32, |out, byte| (out << 8) | u32::from(*byte))).max().unwrap_or(0))
        }
        None => Some(decode_indices_with(reader, &snapshot.buffers, index).ok()?.into_iter().max().unwrap_or(0)),
    }
}

fn cycles(snapshot: &GltfSnapshot, report: &mut Report<'_>) {
    let nodes = &snapshot.document.nodes;
    let mut state = vec![0u8; nodes.len()];
    for start in 0..nodes.len() {
        if state[start] != 0 {
            continue;
        }
        state[start] = 1;
        let mut stack = vec![(start, 0usize)];
        while let Some((node, next)) = stack.pop() {
            let Some(&child) = nodes[node].children.get(next) else {
                state[node] = 2;
                continue;
            };
            stack.push((node, next + 1));
            match state.get(child) {
                Some(0) => {
                    state[child] = 1;
                    stack.push((child, 0));
                }
                Some(1) => report.error("node-cycle", format!("/nodes/{node}/children"), "The node hierarchy contains a cycle.", "Die Knotenhierarchie enthält einen Zyklus."),
                _ => {}
            }
        }
    }
}
