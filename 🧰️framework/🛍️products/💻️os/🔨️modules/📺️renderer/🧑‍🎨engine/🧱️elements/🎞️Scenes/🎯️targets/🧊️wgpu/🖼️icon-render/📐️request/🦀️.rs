//! 📐️ Icon render request model: the authored request fields, the camera pose, the environment and the preview/export world scene both hosts build from them.

use semio_ui_declaration::ui::{SurfaceKind, UiComponentSceneNode, UiPresence};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconRenderCameraFields {
    pub position: [f64; 3],
    pub target: [f64; 3],
    #[serde(default = "icon_render_default_zoom")]
    pub zoom: f64,
    #[serde(default)]
    pub fov: Option<f64>,
    #[serde(default)]
    pub up: Option<[f64; 3]>,
    #[serde(default)]
    pub projection: IconRenderProjection,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IconRenderProjection {
    #[default]
    Perspective,
    Orthographic,
}

#[derive(Deserialize)]
pub struct IconRenderFitFields {
    pub enabled: bool,
    #[serde(default)]
    pub padding: Option<f64>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct IconRenderLightsFields {
    #[serde(default)]
    pub ambient_intensity: f64,
    #[serde(default)]
    pub ambient_color: Option<String>,
    #[serde(default)]
    pub sun_azimuth: f64,
    #[serde(default)]
    pub sun_elevation: f64,
    #[serde(default)]
    pub sun_intensity: f64,
    #[serde(default)]
    pub sun_color: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconRenderMaterialFields {
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub metalness: Option<f64>,
    #[serde(default)]
    pub roughness: Option<f64>,
    #[serde(default)]
    pub emissive: Option<String>,
    #[serde(default)]
    pub emissive_intensity: Option<f64>,
    #[serde(default)]
    pub stroke: Option<String>,
}

/// 🎨️ How faces are filled: by the lit material, by one colour or by discrete light tones.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IconRenderFillStyle {
    #[default]
    Shaded,
    Flat,
    Tones,
}

/// 🗂️ Restyles the lines and fills of one source layer; absent values keep the drawing's own style.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconRenderLayerMappingFields {
    pub source: String,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub width: Option<f32>,
    #[serde(default)]
    pub fill_color: Option<String>,
    #[serde(default)]
    pub opacity: Option<f64>,
    #[serde(default = "icon_render_default_layer_visible")]
    pub visible: bool,
}

fn icon_render_default_layer_visible() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct IconRenderDrawingFields {
    pub background: bool,
    pub fill: bool,
    pub fill_color: Option<String>,
    pub fill_opacity: f32,
    pub visible_lines: bool,
    pub hidden_lines: bool,
    pub outline_lines: bool,
    pub visible_color: Option<String>,
    pub hidden_color: Option<String>,
    pub outline_color: Option<String>,
    pub visible_width: f32,
    pub hidden_width: f32,
    pub outline_width: f32,
    /// ✂️ Width of cut outlines; twice the outline width when absent.
    pub section_width: Option<f32>,
    pub line_easing: f32,
    pub crease_angle: f32,
    pub intersection_lines: bool,
    pub fill_style: IconRenderFillStyle,
    pub fill_tones: u32,
    pub layer_mappings: Vec<IconRenderLayerMappingFields>,
}

impl Default for IconRenderDrawingFields {
    fn default() -> Self {
        Self {
            background: true,
            fill: true,
            fill_color: None,
            fill_opacity: 1.0,
            visible_lines: true,
            hidden_lines: false,
            outline_lines: false,
            visible_color: None,
            hidden_color: None,
            outline_color: None,
            visible_width: 1.0,
            hidden_width: 1.0,
            outline_width: 2.0,
            section_width: None,
            line_easing: 0.0,
            crease_angle: 30.0,
            intersection_lines: true,
            fill_style: IconRenderFillStyle::Shaded,
            fill_tones: 3,
            layer_mappings: Vec::new(),
        }
    }
}

/// ▨️ How a cut face is painted.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IconRenderHatch {
    None,
    Solid,
    Lines,
    Cross,
}

/// 🔪️ A section cut in world space; the half space the normal points to is removed.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconRenderSectionFields {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub hatch: IconRenderHatch,
    #[serde(default)]
    pub fill: Option<String>,
    #[serde(default)]
    pub fill_opacity: Option<f64>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IconRenderFormat {
    #[serde(rename = "svg")]
    Svg,
    #[serde(rename = "png")]
    Png,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconRenderRequestFields {
    #[serde(default, deserialize_with = "icon_render_present")]
    pub asset_url: Option<String>,
    #[serde(default, deserialize_with = "icon_render_present")]
    pub sources: Option<Vec<IconRenderSourceFields>>,
    #[serde(default, deserialize_with = "icon_render_present")]
    pub transform: Option<IconRenderTransformFields>,
    pub format: IconRenderFormat,
    pub camera: IconRenderCameraFields,
    #[serde(default)]
    pub fit: Option<IconRenderFitFields>,
    #[serde(default)]
    pub lights: Option<IconRenderLightsFields>,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub shape: Option<String>,
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub shadow_enabled: Option<bool>,
    #[serde(default)]
    pub shadow_opacity: Option<f64>,
    #[serde(default)]
    pub shadow_softness: Option<f64>,
    #[serde(default)]
    pub drawing: Option<IconRenderDrawingFields>,
    #[serde(default)]
    pub section: Option<IconRenderSectionFields>,
    #[serde(default)]
    pub material: Option<IconRenderMaterialFields>,
    #[serde(default)]
    pub resolution: Option<f64>,
    #[serde(default)]
    pub scale: Option<f64>,
}

impl IconRenderRequestFields {
    /// 🧩️ Admits either one asset or an ordered assembly without mixing the two forms.
    pub fn validate_sources(&self) -> Result<(), &'static str> {
        match (&self.asset_url, &self.sources) {
            (Some(url), None) if !url.is_empty() => {},
            (None, Some(sources)) => {
                if self.transform.is_some() { return Err("icon assembly cannot use a top-level transform") }
                icon_render_validate_sources(sources.iter())?;
            },
            _ => return Err("icon request needs exactly one asset URL or source list"),
        }
        if self.transform.is_some_and(|transform| !transform.is_finite()) { return Err("icon transform must be finite") }
        Ok(())
    }

    /// 📦️ Returns the single-model input only when the native renderer can consume it.
    pub fn single_asset_url(&self) -> Result<&str, &'static str> {
        self.validate_sources()?;
        self.asset_url.as_deref().ok_or("native icon assemblies are not yet supported")
    }

    /// 📏️ The sheet resolution in dots per inch.
    pub fn dpi(&self) -> f64 {
        self.resolution.unwrap_or(96.0)
    }

    /// 🖊️ The factor from line widths at 96 dpi to pixels of this sheet.
    pub fn line_scale(&self) -> f32 {
        (self.dpi() / 96.0) as f32
    }

    /// 📐️ The sheet width and height in millimetres.
    pub fn sheet_millimetres(&self) -> (f64, f64) {
        (self.width / self.dpi() * 25.4, self.height / self.dpi() * 25.4)
    }
}

fn icon_render_present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// 🪓️ A source contributes visible subject geometry or acts as a cutter.
#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IconRenderSourceRole {
    #[default]
    Subject,
    Cutter,
}

/// 🧱️ One ordered source instance, independently transformed and faded.
#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconRenderSourceFields {
    pub id: String,
    pub asset_url: String,
    #[serde(default)]
    pub role: IconRenderSourceRole,
    #[serde(default, deserialize_with = "icon_render_present")]
    pub transform: Option<IconRenderTransformFields>,
    #[serde(default, deserialize_with = "icon_render_present")]
    pub opacity: Option<f64>,
}

/// 🛂️ Validates the ordered sources independently of their asset custody.
pub fn icon_render_validate_sources<'a>(sources: impl IntoIterator<Item = &'a IconRenderSourceFields>) -> Result<(), &'static str> {
    let mut ids = std::collections::HashSet::new();
    for (index, source) in sources.into_iter().enumerate() {
        if index >= 256 { return Err("icon assembly exceeded 256 sources") }
        if source.id.is_empty() || source.asset_url.is_empty() { return Err("icon source ID and asset URL must not be empty") }
        if !ids.insert(source.id.as_str()) { return Err("icon source IDs must be unique") }
        if source.opacity.is_some_and(|opacity| !opacity.is_finite() || !(0.0..=1.0).contains(&opacity)) { return Err("icon source opacity must be between zero and one") }
        if source.transform.is_some_and(|transform| !transform.is_finite()) { return Err("icon source transform must be finite") }
    }
    Ok(())
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IconRenderTransformFields {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl IconRenderTransformFields {
    fn is_finite(self) -> bool {
        self.position.into_iter().chain(self.rotation).chain(self.scale).all(f32::is_finite)
    }
}

impl Default for IconRenderTransformFields {
    fn default() -> Self { Self { position: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] } }
}

/// 🧮️ The world matrix of one source's transform, or identity when absent.
pub fn icon_render_transform_model(transform: Option<IconRenderTransformFields>) -> ui_scene::math::Mat4 {
    let transform = transform.unwrap_or_default();
    ui_scene::math::Instance3d::model_from_trs(transform.position, transform.rotation, transform.scale)
}

pub fn icon_render_model(request: &IconRenderRequestFields) -> ui_scene::math::Mat4 {
    icon_render_transform_model(request.transform)
}

/// 📦️ The world bounds of one transformed source's local axis-aligned bounds.
pub fn icon_render_transform_bounds(transform: Option<IconRenderTransformFields>, bounds: ([f32; 3], [f32; 3])) -> ([f64; 3], [f64; 3]) {
    let model = icon_render_transform_model(transform).cols.map(|column| column.map(f64::from));
    let mut minimum = [f64::INFINITY; 3];
    let mut maximum = [f64::NEG_INFINITY; 3];
    for corner in 0..8 {
        let local = [0, 1, 2].map(|axis| f64::from(if corner & (1 << axis) == 0 { bounds.0[axis] } else { bounds.1[axis] }));
        for axis in 0..3 {
            let world = (0..3).map(|local_axis| model[local_axis][axis] * local[local_axis]).sum::<f64>() + model[3][axis];
            minimum[axis] = minimum[axis].min(world);
            maximum[axis] = maximum[axis].max(world);
        }
    }
    (minimum, maximum)
}

/// 🗺️ Union of the world bounds of all supplied source instances; an empty assembly has no bounds.
pub fn icon_render_assembly_bounds(sources: impl IntoIterator<Item = (Option<IconRenderTransformFields>, ([f32; 3], [f32; 3]))>) -> Result<Option<([f64; 3], [f64; 3])>, &'static str> {
    let mut union: Option<([f64; 3], [f64; 3])> = None;
    for (transform, (minimum, maximum)) in sources {
        if transform.is_some_and(|value| !value.is_finite()) || (0..3).any(|axis| !minimum[axis].is_finite() || !maximum[axis].is_finite() || minimum[axis] > maximum[axis]) {
            return Err("icon source bounds and transform must be finite and ordered");
        }
        let (low, high) = icon_render_transform_bounds(transform, (minimum, maximum));
        if low.iter().chain(&high).any(|value| !value.is_finite()) { return Err("icon source world bounds must be finite") }
        if let Some((minimum, maximum)) = &mut union {
            for axis in 0..3 { minimum[axis] = minimum[axis].min(low[axis]); maximum[axis] = maximum[axis].max(high[axis]); }
        } else {
            union = Some((low, high));
        }
    }
    Ok(union)
}

pub fn icon_render_subject_bounds(request: &IconRenderRequestFields, bounds: ([f32; 3], [f32; 3])) -> ([f64; 3], [f64; 3]) {
    icon_render_transform_bounds(request.transform, bounds)
}

pub fn icon_render_default_zoom() -> f64 {
    1.0
}

pub struct IconRenderCameraPose {
    pub position: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub zoom: f64,
    pub fov: f64,
    pub parallel: bool,
}

impl IconRenderCameraPose {
    pub fn effective_fov(&self) -> f64 {
        (2.0 * ((self.fov.to_radians() * 0.5).tan() / self.zoom).atan()).to_degrees()
    }
}

/// 🎥️ The camera a request shows: its own, fitted to the subject when asked, at the drawing scale of a parallel projection.
pub fn icon_render_camera_pose(request: &IconRenderRequestFields, subject_bounds: Option<([f32; 3], [f32; 3])>) -> IconRenderCameraPose {
    icon_render_fitted_pose(request, subject_bounds.map(|bounds| icon_render_subject_bounds(request, bounds)))
}

/// 🖼️ The same camera fitted to world bounds; exact vertex bounds give the frame every renderer shares.
pub fn icon_render_fitted_pose(request: &IconRenderRequestFields, world_bounds: Option<([f64; 3], [f64; 3])>) -> IconRenderCameraPose {
    let mut pose = icon_render_framed_pose(request, world_bounds);
    if let Some(scale) = request.scale.filter(|_| pose.parallel) {
        pose.zoom = 1000.0 / scale / 25.4 * request.dpi();
    }
    pose
}

fn icon_render_framed_pose(request: &IconRenderRequestFields, world_bounds: Option<([f64; 3], [f64; 3])>) -> IconRenderCameraPose {
    let camera = &request.camera;
    let up = camera.up.unwrap_or([0.0, 0.0, 1.0]);
    let up_length = up.iter().map(|value| value.powi(2)).sum::<f64>().sqrt();
    let up = if up_length > 0.0 { up.map(|value| value / up_length) } else { [0.0, 1.0, 0.0] };
    let direction = [0, 1, 2].map(|axis| camera.position[axis] - camera.target[axis]);
    let length = direction.iter().map(|value| value.powi(2)).sum::<f64>().sqrt();
    let unit_direction = if length > 0.0 { direction.map(|value| value / length) } else { [0.0; 3] };
    let right_squared: f64 = (0..3).map(|axis| {
        let next = (axis + 1) % 3;
        let last = (axis + 2) % 3;
        (up[next] * unit_direction[last] - up[last] * unit_direction[next]).powi(2)
    }).sum();
    let up = if right_squared > 1e-8 { up } else if up[2].abs() > 0.5 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let mut pose = IconRenderCameraPose {
        position: camera.position,
        target: camera.target,
        up,
        zoom: camera.zoom,
        fov: camera.fov.unwrap_or(50.0),
        parallel: camera.projection == IconRenderProjection::Orthographic,
    };
    let Some((fit, (minimum, maximum))) = request.fit.as_ref().filter(|fit| fit.enabled).zip(world_bounds) else { return pose };
    let radius = (0..3).map(|axis| (maximum[axis] - minimum[axis]).powi(2)).sum::<f64>().sqrt() * 0.5;
    if !radius.is_finite() || radius <= 0.0 {
        return pose;
    }
    let padding = fit.padding.unwrap_or(1.25).max(1.0);
    let direction = if length > 1e-6 {
        unit_direction
    } else {
        [1.0, -1.0, 0.85].map(|value| value / (2.0 + 0.85_f64.powi(2)).sqrt())
    };
    let distance = if pose.parallel {
        pose.zoom = (request.width.min(request.height) * 0.5 / (radius * padding).max(0.5)).max(1e-3);
        length.max(radius + 0.1)
    } else {
        let vertical = pose.effective_fov().to_radians() * 0.5;
        let horizontal = (vertical.tan() * (request.width / request.height)).atan();
        (radius.max(1e-4) / vertical.min(horizontal).sin() * padding).max(radius + 0.1)
    };
    pose.target = [0, 1, 2].map(|axis| (minimum[axis] + maximum[axis]) * 0.5);
    pose.position = [0, 1, 2].map(|axis| pose.target[axis] + direction[axis] * distance);
    pose
}

pub fn icon_render_camera_json(request: &IconRenderRequestFields, subject_bounds: Option<([f32; 3], [f32; 3])>, preview_scale: f64) -> String {
    icon_render_pose_json(&icon_render_camera_pose(request, subject_bounds), preview_scale)
}

/// 🧾️ The world scene camera of one pose.
pub fn icon_render_pose_json(pose: &IconRenderCameraPose, preview_scale: f64) -> String {
    let effective_fov = if pose.parallel { pose.fov } else { pose.effective_fov() };
    let mode = if pose.parallel { json!({ "kind": "orthographic" }) } else { json!({ "kind": "threePoint", "fov": effective_fov }) };
    json!({
        "position": pose.position,
        "target": pose.target,
        "up": pose.up,
        "fov": effective_fov,
        "zoom": if pose.parallel { pose.zoom * preview_scale } else { 1.0 },
        "projection": { "mode": mode, "orientation": { "type": "free" } },
        "projectionFrame": "preserveCamera",
    })
    .to_string()
}

pub fn icon_render_environment_json(request: &IconRenderRequestFields) -> String {
    let lights = request.lights.clone().unwrap_or_default();
    let mut value = json!({
        "ambient": { "intensity": lights.ambient_intensity, "color": lights.ambient_color },
        "sun": {
            "enabled": true,
            "azimuth": lights.sun_azimuth,
            "elevation": lights.sun_elevation,
            "intensity": lights.sun_intensity,
            "color": lights.sun_color,
        },
        "shadow": { "enabled": request.shadow_enabled.unwrap_or(false) },
    });
    if let Some(shadow) = value.get_mut("shadow").and_then(serde_json::Value::as_object_mut) {
        if let Some(opacity) = request.shadow_opacity { shadow.insert("opacity".into(), json!(opacity)); }
        if let Some(softness) = request.shadow_softness { shadow.insert("softness".into(), json!(softness)); }
    }
    if let Some(object) = value.as_object_mut() {
        let material = request.material.as_ref();
        object.insert(
            "material".into(),
            json!({
                "color": material.map(|material| material.color.as_deref().unwrap_or("#9aa0ab")),
                "metalness": material.and_then(|material| material.metalness),
                "roughness": material.and_then(|material| material.roughness),
                "emissive": material.and_then(|material| material.emissive.as_deref()),
                "emissiveIntensity": material.and_then(|material| material.emissive_intensity),
                "stroke": material.and_then(|material| material.stroke.as_deref()).unwrap_or("#000000"),
            }),
        );
        if let Some(background) = &request.background {
            object.insert("background".into(), json!(background));
        }
    }
    value.to_string()
}

pub fn icon_render_shadow_profile(request: &IconRenderRequestFields) -> infinite_world::world::World3dShadowProfile {
    if matches!(request.format, IconRenderFormat::Svg) {
        infinite_world::world::World3dShadowProfile::IconSvg
    } else if request.material.is_some() {
        infinite_world::world::World3dShadowProfile::IconPng
    } else {
        infinite_world::world::World3dShadowProfile::Unshadowed
    }
}

/// 🎬️ Shared preview and export scene construction at the requested camera scale.
pub fn icon_render_world_scene(request: &IconRenderRequestFields, asset_url: &str, mesh_id: &str, subject_bounds: Option<([f32; 3], [f32; 3])>, preview_scale: f64) -> semio_ui_declaration::ui::World3dScene {
    let transform = request.transform.unwrap_or_default();
    let instances_json = json!([{
        "id": "icon-render-subject",
        "meshId": mesh_id,
        "position": transform.position,
        "rotation": transform.rotation,
        "scale": transform.scale,
    }])
    .to_string();
    let mut synthetic_world = semio_plugin::world3d_scene(
        icon_render_camera_json(request, subject_bounds, preview_scale),
        json!([{ "id": mesh_id, "url": asset_url }]).to_string(),
        instances_json,
        semio_plugin::default_world3d_selection(),
        &semio_plugin::WorldSunConfig::default(),
    );
    synthetic_world.environment_json = Some(icon_render_environment_json(request));
    synthetic_world.presentation_json = Some(json!({ "showGrid": false, "showGizmo": false, "interactive": false, "viewportMask": if request.shape.as_deref() == Some("ellipse") { "ellipse" } else { "rectangle" }, "clear": "transparent", "sourceAspect": request.width.max(1.0) / request.height.max(1.0) }).to_string());

    synthetic_world
}

/// 📤️ Wraps the shared Icon request scene in the exact component envelope consumed by World3d.
pub fn icon_render_world_component_scene(
    request: &IconRenderRequestFields,
    asset_url: &str,
    mesh_id: &str,
    subject_bounds: Option<([f32; 3], [f32; 3])>,
    preview_scale: f64,
    host_id: String,
    surface_id: String,
    controller_id: String,
) -> UiComponentSceneNode {
    UiComponentSceneNode {
        presence: UiPresence::default(),
        host_id,
        surface_id,
        controller_id,
        component_kind: SurfaceKind::World3d,
        pane_id: None,
        binding_id: None,
        canvas_2d: None,
        world_3d: Some(icon_render_world_scene(request, asset_url, mesh_id, subject_bounds, preview_scale)),
        node_graph: None,
        text_editor: None,
        table: None,
        paint_2d: None,
        virtual_file_system: None,
        tiled_map: None,
        board2d: None,
        icon_render: None,
        ink_canvas: None,
        graph_timeline: None,
        diff_view: None,
        event_feed: None,
        block_list: None,
        menu: None,
    }
}
