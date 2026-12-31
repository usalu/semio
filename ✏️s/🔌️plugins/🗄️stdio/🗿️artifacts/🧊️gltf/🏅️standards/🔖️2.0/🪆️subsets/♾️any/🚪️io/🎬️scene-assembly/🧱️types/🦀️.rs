//! 🧱️ The wire types of the scene assembly: render records, rig, statistics and findings.

use semio_ui_locale::LocalizedLabel;

/// 🚨️ How grave a finding is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum GltfSeverity {
    #[default]
    Error,
    Warning,
    Info,
}

impl semio_framework_value::ToValue for GltfSeverity {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::String(match self { Self::Error => "error", Self::Warning => "warning", Self::Info => "info" }.into())
    }
}

/// 🩺️ One validation result: a stable code, a JSON pointer into the document and a message in every language.
#[derive(Clone, Debug, PartialEq)]
pub struct GltfFinding {
    pub severity: GltfSeverity,
    pub code: &'static str,
    pub pointer: String,
    pub message: LocalizedLabel,
}

impl GltfFinding {
    /// 🏭️ Builds a finding from its English and German message.
    pub fn new(severity: GltfSeverity, code: &'static str, pointer: impl Into<String>, en: &str, de: &str) -> Self {
        Self { severity, code, pointer: pointer.into(), message: LocalizedLabel::native(en, de) }
    }
}

impl semio_framework_value::ToValue for GltfFinding {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::object([
            ("severity".to_string(), semio_framework_value::ToValue::to_value(&self.severity)),
            ("code".to_string(), semio_framework_value::DslValue::String(self.code.into())),
            ("pointer".to_string(), semio_framework_value::DslValue::String(self.pointer.clone())),
            ("message".to_string(), semio_framework_value::ToValue::to_value(&self.message)),
        ])
    }
}

/// 🔺️ How a render body's indices group into elements; strips, fans and loops are already expanded to lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GltfRenderMode {
    #[default]
    Triangles,
    Lines,
    Points,
}

impl GltfRenderMode {
    /// 🔤️ The wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Triangles => "triangles",
            Self::Lines => "lines",
            Self::Points => "points",
        }
    }
}

impl semio_framework_value::ToValue for GltfRenderMode {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::String(self.as_str().into())
    }
}

/// 🎚️ Texture sampler parameters in the OpenGL codes glTF uses.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRenderSampler {
    pub wrap_s: u64,
    pub wrap_t: u64,
    #[value(skip_serializing_if = "Option::is_none")]
    pub mag_filter: Option<u64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub min_filter: Option<u64>,
}

/// 🧭️ `KHR_texture_transform` of one texture member.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
pub struct GltfTextureTransform {
    pub offset: [f64; 2],
    pub rotation: f64,
    pub scale: [f64; 2],
}

/// 🖼️ One texture member of a material: the image record it shows and how it is sampled.
#[derive(Clone, Debug, PartialEq)]
pub struct GltfRenderTexture {
    pub slot: &'static str,
    pub image: String,
    pub fallback_image: Option<String>,
    pub texture_coordinate: u64,
    pub sampler: GltfRenderSampler,
    pub transform: Option<GltfTextureTransform>,
}

/// 🎨️ The material record of one mesh record, with glTF defaults applied. Extension members are absent at their defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct GltfRenderMaterial {
    pub material: Option<usize>,
    pub name: String,
    pub base_color: [f64; 4],
    pub metallic: f64,
    pub roughness: f64,
    pub emissive: [f64; 3],
    pub normal_scale: f64,
    pub occlusion_strength: f64,
    pub alpha_mode: &'static str,
    pub alpha_cutoff: f64,
    pub double_sided: bool,
    pub unlit: bool,
    pub textures: Vec<GltfRenderTexture>,
    pub coefficients: Vec<(&'static str, f64)>,
    pub colors: Vec<(&'static str, [f64; 3])>,
}

impl semio_framework_value::ToValue for GltfRenderMaterial {
    fn to_value(&self) -> semio_framework_value::DslValue {
        use semio_framework_value::{DslValue, ToValue};
        let mut members: Vec<(String, DslValue)> = vec![
            ("baseColor".into(), self.base_color.to_value()),
            ("metallic".into(), DslValue::float(self.metallic)),
            ("roughness".into(), DslValue::float(self.roughness)),
            ("emissive".into(), self.emissive.to_value()),
            ("normalScale".into(), DslValue::float(self.normal_scale)),
            ("occlusionStrength".into(), DslValue::float(self.occlusion_strength)),
            ("alphaMode".into(), DslValue::String(self.alpha_mode.into())),
            ("alphaCutoff".into(), DslValue::float(self.alpha_cutoff)),
            ("doubleSided".into(), DslValue::Bool(self.double_sided)),
        ];
        if self.unlit {
            members.push(("unlit".into(), DslValue::Bool(true)));
        }
        members.extend(self.coefficients.iter().map(|(name, value)| ((*name).to_string(), DslValue::float(*value))));
        members.extend(self.colors.iter().map(|(name, value)| ((*name).to_string(), value.to_value())));
        if !self.textures.is_empty() {
            members.extend(self.textures.iter().map(|texture| (texture.slot.to_string(), DslValue::String(texture.image.clone()))));
            let fallbacks: Vec<(String, DslValue)> = self.textures.iter().filter_map(|texture| texture.fallback_image.as_ref().map(|image| (texture.slot.to_string(), DslValue::String(image.clone())))).collect();
            if !fallbacks.is_empty() { members.push(("textureFallbacks".into(), DslValue::Object(fallbacks))); }
            members.push(("textureCoordinates".into(), DslValue::object(self.textures.iter().map(|texture| (texture.slot.to_string(), texture.texture_coordinate.to_value())))));
            members.push(("textureSamplers".into(), DslValue::object(self.textures.iter().map(|texture| (texture.slot.to_string(), texture.sampler.to_value())))));
            let transforms: Vec<(String, DslValue)> = self.textures.iter().filter_map(|texture| texture.transform.as_ref().map(|transform| (texture.slot.to_string(), transform.to_value()))).collect();
            if !transforms.is_empty() {
                members.push(("textureTransforms".into(), DslValue::Object(transforms)));
            }
        }
        DslValue::object(members)
    }
}

/// 🕸️ One mesh record `mesh-{m}-{p}`; its body comes from [`super::mesh_body_json`] while `key` changes.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRenderMesh {
    pub id: String,
    pub mesh: usize,
    pub primitive: usize,
    pub name: String,
    pub mode: GltfRenderMode,
    pub vertex_count: usize,
    pub element_count: usize,
    pub key: String,
    pub material: GltfRenderMaterial,
}

/// 🏞️ One image record `image-{i}`; its body comes from [`super::image_body_json`] while `key` changes.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRenderImage {
    pub id: String,
    pub image: usize,
    pub name: String,
    pub mime: String,
    pub byte_length: usize,
    #[value(skip_serializing_if = "Option::is_none")]
    pub size: Option<[u32; 2]>,
    pub key: String,
}

/// 📍️ One placed primitive; `matrix` is column-major in the Z-up scene frame.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRenderInstance {
    pub id: String,
    pub interaction_id: String,
    pub mesh_id: String,
    pub node: usize,
    pub name: String,
    pub matrix: [f64; 16],
}

/// 🦴️ One node of the rig, in the index order of the document; `parent` is `-1` for roots.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
pub struct GltfRigNode {
    pub id: String,
    pub parent: i64,
    pub translation: [f64; 3],
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
    pub weights: Vec<f64>,
}

/// 🫙️ A base64 little-endian `f32` buffer.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue)]
pub struct GltfFloatBuffer {
    pub f32: String,
}

/// 🧍️ One skin: joint node indices and their inverse bind matrices.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRigSkin {
    pub joints: Vec<usize>,
    pub inverse_bind: GltfFloatBuffer,
}

/// 🔗️ Which skin deforms an instance.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
pub struct GltfRigBinding {
    pub instance: String,
    pub node: usize,
    pub skin: usize,
}

/// 📈️ One animation channel with its own copy of the sampler data.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
pub struct GltfRigChannel {
    pub node: usize,
    pub path: String,
    pub interpolation: String,
    pub times: GltfFloatBuffer,
    pub values: GltfFloatBuffer,
}

/// 🎬️ One animation.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
pub struct GltfRigClip {
    pub id: String,
    pub name: String,
    pub duration: f64,
    pub channels: Vec<GltfRigChannel>,
}

/// 💡️ One placed `KHR_lights_punctual` light.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRigLight {
    pub node: usize,
    #[value(rename = "type")]
    pub kind: String,
    pub color: [f64; 3],
    pub intensity: f64,
    pub range: Option<f64>,
    pub inner_cone_angle: f64,
    pub outer_cone_angle: f64,
}

/// 📷️ One placed camera.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRigCamera {
    pub node: usize,
    pub id: String,
    pub name: String,
    #[value(rename = "type")]
    pub kind: String,
    pub yfov: f64,
    pub aspect_ratio: Option<f64>,
    pub znear: f64,
    pub zfar: Option<f64>,
    pub xmag: f64,
    pub ymag: f64,
}

/// 🔀️ The material one mesh record shows while a variant is chosen.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRigVariantMaterial {
    pub mesh_id: String,
    pub material: GltfRenderMaterial,
}

/// 👗️ One `KHR_materials_variants` variant; records it does not list keep their own material.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
pub struct GltfRigVariant {
    pub name: String,
    pub materials: Vec<GltfRigVariantMaterial>,
}

/// 📐️ A placed copy's local transform, before its authored node's pose and the scene frame.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue)]
pub struct GltfRigInstanceOffset {
    pub instance: String,
    pub node: usize,
    pub matrix: [f64; 16],
}

/// 🎞️ The rig lane: everything the host needs to animate, light and frame the scene itself.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GltfRig {
    pub nodes: Vec<GltfRigNode>,
    pub frame: [f64; 16],
    pub skins: Vec<GltfRigSkin>,
    pub bindings: Vec<GltfRigBinding>,
    #[value(skip_serializing_if = "Vec::is_empty")]
    pub instance_offsets: Vec<GltfRigInstanceOffset>,
    pub clips: Vec<GltfRigClip>,
    pub lights: Vec<GltfRigLight>,
    pub cameras: Vec<GltfRigCamera>,
    pub variants: Vec<GltfRigVariant>,
}

/// 📊️ Counts of the document; `triangles` and `vertices` count every placed instance.
#[derive(Clone, Debug, Default, PartialEq, Eq, value_derive::ToValue)]
pub struct GltfStatistics {
    pub nodes: usize,
    pub meshes: usize,
    pub primitives: usize,
    pub triangles: u64,
    pub vertices: u64,
    pub materials: usize,
    pub textures: usize,
    pub images: usize,
    pub animations: usize,
    pub skins: usize,
    pub bytes: u64,
}

/// 🎭️ The assembled scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GltfAssembly {
    pub meshes: Vec<GltfRenderMesh>,
    pub images: Vec<GltfRenderImage>,
    pub instances: Vec<GltfRenderInstance>,
    pub rig: GltfRig,
    pub bounds: Option<([f64; 3], [f64; 3])>,
    pub statistics: GltfStatistics,
    pub findings: Vec<GltfFinding>,
}

impl semio_framework_value::ToValue for GltfAssembly {
    fn to_value(&self) -> semio_framework_value::DslValue {
        use semio_framework_value::{DslValue, ToValue};
        let bounds = self.bounds.map(|(minimum, maximum)| [minimum, maximum]);
        DslValue::object([
            ("meshes".to_string(), self.meshes.to_value()),
            ("images".to_string(), self.images.to_value()),
            ("instances".to_string(), self.instances.to_value()),
            ("rig".to_string(), self.rig.to_value()),
            ("bounds".to_string(), bounds.to_value()),
            ("statistics".to_string(), self.statistics.to_value()),
            ("findings".to_string(), self.findings.to_value()),
        ])
    }
}

/// 📐️ A node-local transform: translation, rotation and scale, or a matrix when it shears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GltfTransform {
    Matrix { matrix: [f64; 16] },
    Trs { translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3] },
}
