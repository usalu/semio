//! 📷️ Shooting play app commands — shot labeling and field patches, adding, duplicating, deleting and reordering shots, and drawing styles.

use crate::editor::shooting::ui_helpers_and_io::{sheet_of, sheet_pixels, target_shots, CUSTOM_SHEET, SHOT_ROW_PREFIX};
use crate::editor::shooting::config::{ShootingConfig, ShootingConfigMutation};
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
use crate::mutations::change_shot_format::ChangeShotFormat;
use crate::mutations::change_shot_height::ChangeShotHeight;
use crate::mutations::change_shot_shape::ChangeShotShape;
use crate::mutations::change_shot_width::ChangeShotWidth;
use crate::mutations::create_shot::CreateShot;
use crate::mutations::create_saved_camera::CreateSavedCamera;
use crate::mutations::delete_saved_camera::DeleteSavedCamera;
use crate::mutations::delete_shot::DeleteShot;
use crate::mutations::reorder_shots::ReorderShots;
use crate::mutations::set_shot_drawing::SetShotDrawing;
use crate::mutations::set_shot_section::SetShotSection as SetShotSectionMutation;
use crate::mutations::set_shot_sheet::SetShotSheet;
use crate::mutations::patch_shot_camera::PatchShotCamera;
use crate::mutations::rename_shot::RenameShot;
use crate::mutations::set_active_shot::SetActiveShot as SetActiveShotMutation;
use crate::mutations::set_shot_auto_fit::SetShotAutoFit;
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
use crate::editor::shooting::transient::{layers_token, ShootingModelLayers};
use crate::standards::v1::subsets::any::io::text::snapshot::{shooting_shot_assets, ShootingShotModel};
use crate::{ShootingAsset, ShootingSection, ShootingShot};
use semio_framework_pack_json::json;
use semio_framework_pack_json::Value;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

pub use crate::editor::shooting::ui_helpers_and_io::{section_preset_normal, style_preset, MIXED_VALUE, SECTION_PRESETS, STYLE_PRESETS};

/// 🖼️ The pixel size a new shot starts with.
pub const NEW_SHOT_SIZE: (u32, u32) = (1200, 900);

/// 🔢️ Reads a pixel count from a number or a decimal string.
fn shot_dimension(value: &Value) -> Option<u32> {
    value.as_u64().and_then(|value| u32::try_from(value).ok()).or_else(|| value.as_str()?.parse::<u32>().ok())
}

/// 🩹️ Builds the single-field `ShootingMutation` of a `patchShots`/`setActiveShot*` write addressed at `id`.
pub fn shot_mutation_for_field(id: String, field: &str, value: &Value) -> Option<ShootingMutation> {
    match field {
        "label" => value.as_str().map(|v| ShootingMutation::RenameShot(RenameShot { id, new_label: v.into() })),
        "width" => shot_dimension(value).map(|new_width| ShootingMutation::ChangeShotWidth(ChangeShotWidth { id, new_width })),
        "height" => shot_dimension(value).map(|new_height| ShootingMutation::ChangeShotHeight(ChangeShotHeight { id, new_height })),
        "format" => value.as_str().map(|v| ShootingMutation::ChangeShotFormat(ChangeShotFormat { id, new_format: v.into() })),
        "shape" => value.as_str().map(|v| ShootingMutation::ChangeShotShape(ChangeShotShape { id, new_shape: v.into() })),
        "autoFit" => {
            let auto_fit = match value.as_str()? {
                "scene" => None,
                "fit" => Some(true),
                "manual" => Some(false),
                _ => return None,
            };
            Some(ShootingMutation::SetShotAutoFit(SetShotAutoFit { id, auto_fit }))
        }
        _ => None,
    }
}

fn active_shot_id(snapshot: &crate::ShootingSnapshot) -> Option<String> {
    crate::active_shot(snapshot).map(|shot| shot.id.clone())
}

fn invalid_value(field: &str, value: &str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("shooting.shot.value-invalid"), format!("'{value}' is not a valid value for '{field}'")).with_param("value", value.to_owned())
}

/// 📏️ The edits one sheet field needs on `shot`; `None` when `field` is not a sheet field. Millimetres become pixels at the shot's resolution, and a new resolution keeps the millimetres, on a paper size its exact ones.
pub fn sheet_mutations(shot: &ShootingShot, field: &str, raw: &str) -> Option<Result<Vec<ShootingMutation>, Fault>> {
    if !matches!(field, "widthMm" | "heightMm" | "resolution" | "scale" | "sheetSize") {
        return None;
    }
    let value = raw.trim();
    let number = value.parse::<f64>().ok().filter(|number| number.is_finite());
    let pixels = |millimetres: f64, resolution: f64| ShootingShot::pixels_from_millimetres(millimetres, resolution).ok_or_else(|| invalid_value(field, raw));
    let id = shot.id.clone();
    Some((|| -> Result<Vec<ShootingMutation>, Fault> {
        let mut mutations = Vec::new();
        match field {
            "sheetSize" => {
                if value == CUSTOM_SHEET {
                    return Ok(mutations);
                }
                let (width, height) = sheet_pixels(value, shot.dpi()).ok_or_else(|| invalid_value(field, raw))?;
                if width != shot.width {
                    mutations.push(ShootingMutation::ChangeShotWidth(ChangeShotWidth { id: id.clone(), new_width: width }));
                }
                if height != shot.height {
                    mutations.push(ShootingMutation::ChangeShotHeight(ChangeShotHeight { id, new_height: height }));
                }
            }
            "widthMm" | "heightMm" => {
                let size = pixels(number.ok_or_else(|| invalid_value(field, raw))?, shot.dpi())?;
                if field == "widthMm" && size != shot.width {
                    mutations.push(ShootingMutation::ChangeShotWidth(ChangeShotWidth { id, new_width: size }));
                } else if field == "heightMm" && size != shot.height {
                    mutations.push(ShootingMutation::ChangeShotHeight(ChangeShotHeight { id, new_height: size }));
                }
            }
            _ => {
                let next = if value.is_empty() { None } else { Some(number.ok_or_else(|| invalid_value(field, raw))?) };
                let (resolution, scale) = if field == "resolution" { (next, shot.scale) } else { (shot.resolution, next) };
                if !ShootingShot::is_sheet_valid(resolution, scale) {
                    return Err(invalid_value(field, raw));
                }
                if (resolution, scale) == (shot.resolution, shot.scale) {
                    return Ok(mutations);
                }
                if field == "resolution" {
                    let dpi = resolution.unwrap_or(ShootingShot::DEFAULT_RESOLUTION);
                    let (width, height) = match sheet_pixels(&sheet_of(shot), dpi) {
                        Some(size) => size,
                        None => (pixels(shot.millimetres(shot.width), dpi)?, pixels(shot.millimetres(shot.height), dpi)?),
                    };
                    if width != shot.width {
                        mutations.push(ShootingMutation::ChangeShotWidth(ChangeShotWidth { id: id.clone(), new_width: width }));
                    }
                    if height != shot.height {
                        mutations.push(ShootingMutation::ChangeShotHeight(ChangeShotHeight { id: id.clone(), new_height: height }));
                    }
                }
                mutations.push(ShootingMutation::SetShotSheet(SetShotSheet { id, resolution, scale }));
            }
        }
        Ok(mutations)
    })())
}

/// 📏️ How far above the lowest point of the model a plan is cut unless a height is given, in metres.
pub const SECTION_PLAN_HEIGHT: f64 = 1.0;

/// 📦️ The world box of an asset's local box under its scale, orientation and origin, as minimum then maximum corner.
pub fn asset_world_bounds(local: [f64; 6], asset: &ShootingAsset) -> [f64; 6] {
    let scale = crate::shooting_asset_scale(asset);
    let [x, y, z, w] = asset.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for corner in 0..8_usize {
        let point: [f64; 3] = std::array::from_fn(|axis| local[axis + 3 * ((corner >> axis) & 1)] * scale[axis]);
        let cross = |u: [f64; 3], v: [f64; 3]| [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let twice = cross([x, y, z], point).map(|value| 2.0 * value);
        let turned = cross([x, y, z], twice);
        for axis in 0..3 {
            let world = point[axis] + w * twice[axis] + turned[axis] + asset.origin[axis];
            bounds[axis] = bounds[axis].min(world);
            bounds[axis + 3] = bounds[axis + 3].max(world);
        }
    }
    bounds
}

/// 🧱️ World bounds of every source in one shot, once their hosted bounds are available.
fn shot_model_bounds(snapshot: &crate::ShootingSnapshot, shot: &ShootingShot, models: &[ShootingModelLayers]) -> Option<[f64; 6]> {
    let bounds_for = |ShootingShotModel { asset, .. }: ShootingShotModel<'_>| {
        let token = layers_token(&asset.url);
        let local = models.iter().find(|model| model.token == token)?.bounds?;
        Some(asset_world_bounds(local, asset))
    };
    let mut assets = shooting_shot_assets(snapshot, shot)?.into_iter().filter(|source| source.role != Some("cutter"));
    let first = bounds_for(assets.next()?)?;
    assets.try_fold(first, |bounds, source| {
        let local = bounds_for(source)?;
        Some(std::array::from_fn(|axis| if axis < 3 { bounds[axis].min(local[axis]) } else { bounds[axis].max(local[axis]) }))
    })
}

/// ✂️ The plane of a preset in a model of world box `bounds`: a plan `height` above its lowest point, a vertical cut through its centre.
pub fn section_preset(preset: &str, bounds: [f64; 6], height: f64) -> Option<([f64; 3], [f64; 3])> {
    let normal = section_preset_normal(preset)?;
    let mut origin: [f64; 3] = std::array::from_fn(|axis| (bounds[axis] + bounds[axis + 3]) / 2.0);
    if preset == "horizontal" {
        origin[2] = bounds[2] + height;
    }
    Some((origin, normal))
}

/// ✂️ The edit one section field needs on `shot`; `None` when `field` is not a section field. A shot without a section and an empty number change nothing.
pub fn section_mutations(shot: &ShootingShot, field: &str, raw: &str) -> Option<Result<Vec<ShootingMutation>, Fault>> {
    let part = field.strip_prefix("section").filter(|part| *part != "Width")?;
    let value = raw.trim();
    Some((|| -> Result<Vec<ShootingMutation>, Fault> {
        let Some(mut section) = shot.section.clone() else { return Ok(Vec::new()) };
        match part {
            "Hatch" => section.hatch = value.to_owned(),
            "Fill" => section.fill = (!value.is_empty()).then(|| value.to_owned()),
            "OriginX" | "OriginY" | "OriginZ" | "NormalX" | "NormalY" | "NormalZ" => {
                if value.is_empty() {
                    return Ok(Vec::new());
                }
                let number = value.parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| invalid_value(field, raw))?;
                let axis = match part.as_bytes().last() { Some(b'X') => 0, Some(b'Y') => 1, _ => 2 };
                if part.starts_with("Origin") { section.origin[axis] = number; } else { section.normal[axis] = number; }
            }
            _ => return Err(invalid_value(field, raw)),
        }
        if !section.is_valid() {
            return Err(invalid_value(field, raw));
        }
        if shot.section.as_ref() == Some(&section) {
            return Ok(Vec::new());
        }
        Ok(vec![ShootingMutation::SetShotSection(SetShotSectionMutation { id: shot.id.clone(), section: Some(section) })])
    })())
}

fn selection(shot_ids: Vec<String>) -> ShootingConfigMutation {
    ShootingConfigMutation::SetShotSelection(crate::editor::shooting::config::SetShotSelection { shot_ids })
}

//#region 🔖️SetActiveShot
pub mod set_active_shot {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
    #[dsl(keyword = "active-shot")]
    pub struct SetActiveShot {
        pub shot_id: Option<String>,
    }

    /// 👆️ Makes a shot the one previewed, inspected and exported, and ends a multi-selection, so that edits follow it.
    /// Choosing the active one again records no edit.
    pub fn handle(payload: &SetActiveShot, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let Some(id) = payload.shot_id.as_deref().filter(|id| doc.snapshot.shots.iter().any(|shot| shot.id == *id)) else { return Ok(Emit::default()) };
        let inactive = crate::active_shot(doc.snapshot).is_none_or(|shot| shot.id != id);
        Ok(Emit {
            artifact_mutations: inactive.then(|| ShootingMutation::SetActiveShot(SetActiveShotMutation { shot_id: Some(id.into()) })).into_iter().collect(),
            config_mutations: (!cfg.snapshot.selected_shot_ids.is_empty()).then(|| selection(Vec::new())).into_iter().collect(),
            ..Default::default()
        })
    }
}
//#endregion 🔖️SetActiveShot

//#region 🔖️SetActiveShotLabel
pub mod set_active_shot_label {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "active-shot-label")]
    pub struct SetActiveShotLabel {
        pub value: String,
    }

    pub fn handle(payload: &SetActiveShotLabel, doc: &ArtifactView<'_, crate::ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        match active_shot_id(doc.snapshot) {
            Some(shot_id) => Ok(Emit::mutations(vec![ShootingMutation::RenameShot(RenameShot { id: shot_id, new_label: payload.value.clone() })])),
            None => Ok(Emit::default()),
        }
    }
}
//#endregion 🔖️SetActiveShotLabel

//#region 🔖️SetActiveShotFormat
pub mod set_active_shot_format {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "active-shot-format")]
    pub struct SetActiveShotFormat {
        pub value: String,
    }

    pub fn handle(payload: &SetActiveShotFormat, doc: &ArtifactView<'_, crate::ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        match active_shot_id(doc.snapshot).and_then(|shot_id| shot_mutation_for_field(shot_id, "format", &json!(payload.value))) {
            Some(mutation) => Ok(Emit::mutations(vec![mutation])),
            None => Ok(Emit::default()),
        }
    }
}
//#endregion 🔖️SetActiveShotFormat

//#region 🔖️SetActiveShotShape
pub mod set_active_shot_shape {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "active-shot-shape")]
    pub struct SetActiveShotShape {
        pub value: String,
    }

    pub fn handle(payload: &SetActiveShotShape, doc: &ArtifactView<'_, crate::ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        match active_shot_id(doc.snapshot).and_then(|shot_id| shot_mutation_for_field(shot_id, "shape", &json!(payload.value))) {
            Some(mutation) => Ok(Emit::mutations(vec![mutation])),
            None => Ok(Emit::default()),
        }
    }
}
//#endregion 🔖️SetActiveShotShape

//#region 🔖️PatchShots
pub mod patch_shots {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-shots")]
    pub struct PatchShots {
        pub shot_ids: Vec<String>,
        pub field: String,
        pub value: String,
    }

    fn color(value: &str) -> Option<String> {
        let digits = value.strip_prefix('#')?;
        ((digits.len() == 3 || digits.len() == 6) && digits.bytes().all(|b| b.is_ascii_hexdigit())).then(|| value.to_owned())
    }

    /// 🗂️ Edits one source layer of a shot's mappings; the patch replaces the whole list. `layerMapping:<property>:<source>` adds the mapping
    /// by itself and drops it again once it changes nothing, `removeLayerMapping:<source>` drops it outright. Layers are addressed by name.
    fn edit_layer_mappings(current: &[crate::ShootingLayerMapping], field: &str, value: &str) -> Option<Vec<crate::ShootingLayerMapping>> {
        let mut mappings = current.to_vec();
        if let Some(source) = field.strip_prefix("removeLayerMapping:") {
            mappings.remove(mappings.iter().position(|mapping| mapping.source == source)?);
            return Some(mappings);
        }
        let (property, source) = field.strip_prefix("layerMapping:")?.split_once(':')?;
        let index = mappings.iter().position(|mapping| mapping.source == source);
        let untouched = crate::ShootingLayerMapping::new(source);
        if !untouched.is_valid() {
            return None;
        }
        let mut mapping = index.map_or_else(|| untouched.clone(), |index| mappings[index].clone());
        let optional = (!value.is_empty()).then(|| value.to_owned());
        match property {
            "target" => mapping.target = optional.filter(|target| target != source),
            "color" => mapping.color = optional,
            "fillColor" => mapping.fill_color = optional,
            "width" => mapping.width = match optional { Some(width) => Some(width.trim().parse().ok()?), None => None },
            "opacity" => mapping.opacity = match optional { Some(opacity) => Some(opacity.trim().parse().ok()?), None => None },
            "visible" => mapping.visible = value.parse().ok()?,
            _ => return None,
        }
        match index {
            Some(index) if mapping == untouched => {
                mappings.remove(index);
            }
            Some(index) => mappings[index] = mapping,
            None if mapping != untouched => mappings.push(mapping),
            None => {}
        }
        Some(mappings)
    }

    fn patch_drawing(shot: &ShootingShot, field: &str, raw: &str) -> Option<ShootingMutation> {
        let value = raw.trim();
        let mut patch = crate::ShootingDrawingPatch::default();
        match field {
            "background" => patch.background = Some(value.parse().ok()?),
            "fill" => patch.fill = Some(value.parse().ok()?),
            "fillColor" => patch.fill_color = Some(crate::ShootingAssigned { value: if value.is_empty() { None } else { Some(color(value)?) } }),
            "fillOpacity" => patch.fill_opacity = Some(value.parse::<f64>().ok().filter(|v| (0.0..=1.0).contains(v))?),
            "visibleLines" => patch.visible_lines = Some(value.parse().ok()?),
            "hiddenLines" => patch.hidden_lines = Some(value.parse().ok()?),
            "outlineLines" => patch.outline_lines = Some(value.parse().ok()?),
            "creaseAngle" => patch.crease_angle = Some(value.parse().ok()?),
            "intersectionLines" => patch.intersection_lines = Some(value.parse().ok()?),
            "fillStyle" => patch.fill_style = Some(value.to_owned()),
            "fillTones" => patch.fill_tones = Some(value.parse().ok()?),
            "visibleColor" => patch.visible_color = Some(color(value)?),
            "hiddenColor" => patch.hidden_color = Some(color(value)?),
            "outlineColor" => patch.outline_color = Some(color(value)?),
            "sectionWidth" => {
                let width = if value.is_empty() { None } else { Some(value.parse::<f64>().ok().filter(|v| *v > 0.0 && *v <= 64.0)?) };
                patch.section_width = Some(crate::ShootingAssigned { value: width });
            }
            "visibleWidth" | "hiddenWidth" | "outlineWidth" => {
                let width = value.parse::<f64>().ok().filter(|v| *v > 0.0 && *v <= 64.0)?;
                match field {
                    "visibleWidth" => patch.visible_width = Some(width),
                    "hiddenWidth" => patch.hidden_width = Some(width),
                    _ => patch.outline_width = Some(width),
                }
            }
            "lineEasing" => patch.line_easing = Some(value.parse::<f64>().ok().filter(|v| (0.0..=10.0).contains(v))?),
            _ => patch.layer_mappings = Some(edit_layer_mappings(shot.drawing.as_ref().map_or(&[], |drawing| &drawing.layer_mappings), field, raw)?),
        }
        if patch.apply(shot.drawing.as_ref()).is_some_and(|drawing| !drawing.is_valid()) {
            return None;
        }
        Some(ShootingMutation::SetShotDrawing(crate::mutations::set_shot_drawing::SetShotDrawing { id: shot.id.clone(), patch }))
    }

    /// 🔢️ The camera number `field` names, as stored.
    fn camera_number(camera: &crate::ShootingCamera, field: &str) -> Option<f64> {
        let axis = match field.as_bytes().last() { Some(b'X') => 0, Some(b'Y') => 1, _ => 2 };
        match field {
            "zoom" => Some(camera.zoom),
            "fov" => Some(camera.fov),
            "eyeX" | "eyeY" | "eyeZ" => Some(camera.position[axis]),
            "targetX" | "targetY" | "targetZ" => Some(camera.target[axis]),
            "upX" | "upY" | "upZ" => Some(PatchShotCamera::editable_up(camera)[axis]),
            _ => None,
        }
    }

    fn patch_camera(camera: &mut crate::ShootingCamera, field: &str, value: &str) -> bool {
        match field {
            "projection" if matches!(value, "perspective" | "orthographic") => camera.projection = Some(value.to_owned()),
            "zoom" | "fov" => {
                let Some(number) = value.parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0 && (field == "zoom" || *v < 180.0)) else { return false };
                if field == "zoom" { camera.zoom = number; } else { camera.fov = number; }
            }
            "eyeX" | "eyeY" | "eyeZ" | "targetX" | "targetY" | "targetZ" | "upX" | "upY" | "upZ" => {
                let Some(number) = value.parse::<f64>().ok().filter(|v| v.is_finite()) else { return false };
                let axis = match field.as_bytes().last() { Some(b'X') => 0, Some(b'Y') => 1, _ => 2 };
                let coordinates = if field.starts_with("eye") {
                    &mut camera.position
                } else if field.starts_with("target") {
                    &mut camera.target
                } else {
                    let up = PatchShotCamera::editable_up(camera);
                    camera.up.get_or_insert(up)
                };
                coordinates[axis] = number;
            }
            _ => return false,
        }
        PatchShotCamera::valid_camera(camera)
    }

    fn patch_sources(snapshot: &crate::ShootingSnapshot, shot: &ShootingShot, field: &str, value: &str) -> Result<Option<Vec<crate::ShootingShotSource>>, Fault> {
        let invalid = || invalid_value(field, value);
        let active = || crate::active_asset(snapshot).into_iter().map(|asset| crate::ShootingShotSource { asset_id: asset.id.clone(), opacity: None, role: None }).collect();
        if field == "sourceMode" {
            return match value {
                "active" => Ok(None),
                "selection" => Ok(Some(shot.sources.clone().unwrap_or_else(active))),
                _ => Err(invalid()),
            };
        }
        let (property, asset_id) = field.strip_prefix("source:").and_then(|field| field.split_once(':')).ok_or_else(invalid)?;
        if !snapshot.assets.iter().any(|asset| asset.id == asset_id) {
            return Err(invalid());
        }
        let mut sources = shot.sources.clone().unwrap_or_else(active);
        let index = sources.iter().position(|source| source.asset_id == asset_id);
        match property {
            "enabled" => match (value.parse::<bool>().map_err(|_| invalid())?, index) {
                (true, None) => sources.push(crate::ShootingShotSource { asset_id: asset_id.into(), opacity: None, role: None }),
                (false, Some(index)) => { sources.remove(index); }
                _ => return Ok(shot.sources.clone()),
            },
            "opacity" => {
                let value = value.trim();
                let opacity = if value.is_empty() { None } else { Some(value.parse::<f64>().ok().filter(|number| (0.0..=1.0).contains(number)).ok_or_else(invalid)?) };
                let Some(index) = index else { return Ok(shot.sources.clone()); };
                if sources[index].opacity == opacity {
                    return Ok(shot.sources.clone());
                }
                sources[index].opacity = opacity;
            }
            "order" => {
                let requested = value.trim().parse::<usize>().ok().and_then(|position| position.checked_sub(1)).ok_or_else(invalid)?;
                let Some(index) = index.filter(|_| shot.sources.is_some()) else { return Ok(shot.sources.clone()); };
                if requested >= sources.len() { return Err(invalid()); }
                if requested == index { return Ok(shot.sources.clone()); }
                let source = sources.remove(index);
                sources.insert(requested, source);
            }
            "role" => {
                let role = match value {
                    "subject" => None,
                    "cutter" => Some("cutter".to_owned()),
                    _ => return Err(invalid()),
                };
                let Some(index) = index else { return Ok(shot.sources.clone()); };
                if sources[index].role == role {
                    return Ok(shot.sources.clone());
                }
                sources[index].role = role;
            }
            _ => return Err(invalid()),
        }
        if sources.len() > 256 {
            return Err(invalid());
        }
        Ok(Some(sources))
    }

    pub fn handle(payload: &PatchShots, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let field = payload.field.as_str();
        let value = json!(payload.value);
        let mut result = Emit::default();
        if (payload.value == MIXED_VALUE && field != "label") || (payload.value.is_empty() && field == "label" && payload.shot_ids.len() > 1) {
            return Ok(result);
        }
        fn mappings_of(shot: &ShootingShot) -> &[crate::ShootingLayerMapping] {
            shot.drawing.as_ref().map_or(&[], |drawing| &drawing.layer_mappings)
        }
        let removal = field.starts_with("removeLayerMapping:");
        let removable = |shot: &ShootingShot| edit_layer_mappings(mappings_of(shot), field, &payload.value).is_some();
        if removal && !doc.snapshot.shots.iter().any(|shot| payload.shot_ids.contains(&shot.id) && removable(shot)) {
            return Err(invalid_value(field, &payload.value));
        }
        for id in &payload.shot_ids {
            let Some(shot) = doc.snapshot.shots.iter().find(|shot| &shot.id == id) else { continue };
            if field == "sourceMode" || field.starts_with("source:") {
                let sources = patch_sources(doc.snapshot, shot, field, &payload.value)?;
                if sources != shot.sources {
                    result.artifact_mutations.push(ShootingMutation::SetShotSources(crate::mutations::set_shot_sources::SetShotSources { id: id.clone(), sources }));
                }
                continue;
            }
            let mappings = mappings_of(shot);
            if removal && !removable(shot) {
                continue;
            }
            if let Some(mutations) = sheet_mutations(shot, field, &payload.value).or_else(|| section_mutations(shot, field, &payload.value)) {
                result.artifact_mutations.extend(mutations?);
                continue;
            }
            if edit_layer_mappings(mappings, field, &payload.value).is_some_and(|next| next == mappings) {
                continue;
            }
            if let Some(mutation) = shot_mutation_for_field(id.clone(), field, &value).or_else(|| patch_drawing(shot, field, &payload.value)) {
                result.artifact_mutations.push(mutation);
            } else {
                let fallback = crate::shooting_resolve_shot_camera(doc.snapshot, shot, &cfg.snapshot.camera);
                if camera_number(&fallback, field).is_some_and(|stored| payload.value.parse::<f64>().ok() == Some(stored)) {
                    continue;
                }
                let mut camera = fallback.clone();
                if !patch_camera(&mut camera, field, &payload.value) {
                    return Err(invalid_value(field, &payload.value));
                }
                let manual_framing = field == "zoom" || field.starts_with("eye") || field.starts_with("target");
                result.artifact_mutations.push(ShootingMutation::PatchShotCamera(PatchShotCamera {
                    shot_id: id.clone(),
                    field: field.to_owned(),
                    camera,
                    fallback,
                    release: None,
                }));
                if manual_framing && shot.auto_fit != Some(false) {
                    result.artifact_mutations.push(ShootingMutation::SetShotAutoFit(SetShotAutoFit { id: id.clone(), auto_fit: Some(false) }));
                }
            }
        }
        Ok(result)
    }
}
//#endregion 🔖️PatchShots

//#region 🔖️AddShot
pub mod add_shot {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-shot")]
    pub struct AddShot {
        pub format: String,
        pub shape: String,
        pub sheet: Option<String>,
    }

    pub fn handle(payload: &AddShot, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let operation = doc.operation()?;
        let id = operation.entity_id("shot", "shot")?;
        let camera_id = operation.entity_id("camera", "view")?;
        let (width, height) = match payload.sheet.as_deref().filter(|sheet| !sheet.is_empty() && *sheet != CUSTOM_SHEET) {
            Some(sheet) => sheet_pixels(sheet, ShootingShot::DEFAULT_RESOLUTION).ok_or_else(|| invalid_value("sheet", sheet))?,
            None => NEW_SHOT_SIZE,
        };
        let saved_camera = crate::ShootingSavedCamera { id: camera_id.clone(), label: format!("Shot {}", snapshot.shots.len() + 1), camera: cfg.snapshot.camera.clone() };
        let shot = ShootingShot { id: id.clone(), label: format!("Shot {}", snapshot.shots.len() + 1), width, height, format: payload.format.clone(), shape: payload.shape.clone(), background: None, drawing: None, camera_id: Some(camera_id), auto_fit: Some(true), resolution: None, scale: None, sources: None, section: None };
        Ok(Emit {
            artifact_mutations: vec![ShootingMutation::CreateSavedCamera(CreateSavedCamera { saved_camera, index: Some(snapshot.saved_cameras.len()) }), ShootingMutation::CreateShot(CreateShot { shot, index: Some(snapshot.shots.len()) }), ShootingMutation::SetActiveShot(SetActiveShotMutation { shot_id: Some(id.clone()) })],
            config_mutations: vec![selection(vec![id])],
            ..Default::default()
        })
    }
}
//#endregion 🔖️AddShot

//#region 🔖️DuplicateShots
pub mod duplicate_shots {
    use super::*;

    /// 📑️ Copies the addressed shots, each behind its source with a camera of its own; the copies become the selection.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "duplicate-shots")]
    pub struct DuplicateShots {
        pub shot_ids: Vec<String>,
    }

    pub fn handle(payload: &DuplicateShots, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let sources = target_shots(snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids);
        let mut labels: Vec<String> = snapshot.shots.iter().map(|shot| shot.label.clone()).collect();
        let mut mutations = Vec::new();
        let mut copies: Vec<String> = Vec::new();
        let mut cameras = snapshot.saved_cameras.len();
        for source in sources {
            let Some(position) = snapshot.shots.iter().position(|shot| shot.id == source.id) else { continue };
            let label = (2u32..).map(|count| format!("{} ({count})", source.label)).find(|label| !labels.contains(label)).unwrap_or_else(|| source.label.clone());
            labels.push(label.clone());
            let operation = doc.operation()?;
            let id = operation.entity_id("shot", &source.id)?;
            let mut shot = ShootingShot { id: id.clone(), label: label.clone(), ..source.clone() };
            if let Some(camera) = source.camera_id.as_ref().and_then(|camera_id| snapshot.saved_cameras.iter().find(|entry| &entry.id == camera_id)) {
                let camera_id = operation.entity_id("camera", &source.id)?;
                let saved_camera = crate::ShootingSavedCamera { id: camera_id.clone(), label, camera: camera.camera.clone() };
                mutations.push(ShootingMutation::CreateSavedCamera(CreateSavedCamera { saved_camera, index: Some(cameras) }));
                cameras += 1;
                shot.camera_id = Some(camera_id);
            }
            mutations.push(ShootingMutation::CreateShot(CreateShot { shot, index: Some(position + 1 + copies.len()) }));
            copies.push(id);
        }
        let Some(active) = copies.first().cloned() else { return Ok(Emit::default()) };
        mutations.push(ShootingMutation::SetActiveShot(SetActiveShotMutation { shot_id: Some(active) }));
        Ok(Emit { artifact_mutations: mutations, config_mutations: vec![selection(copies)], ..Default::default() })
    }
}
//#endregion 🔖️DuplicateShots

//#region 🔖️DeleteShots
pub mod delete_shots {
    use super::*;

    /// 🚮️ Deletes the addressed shots; when the active one goes, its next surviving neighbour takes over.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-shots")]
    pub struct DeleteShots {
        pub shot_ids: Vec<String>,
    }

    pub fn handle(payload: &DeleteShots, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let doomed: Vec<String> = target_shots(snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids).iter().map(|shot| shot.id.clone()).collect();
        if doomed.is_empty() {
            return Ok(Emit::default());
        }
        let survives = |shot: &&ShootingShot| !doomed.contains(&shot.id);
        let active = active_shot_id(snapshot).and_then(|id| {
            let position = snapshot.shots.iter().position(|shot| shot.id == id)?;
            snapshot.shots[position..].iter().find(survives).or_else(|| snapshot.shots[..position].iter().rev().find(survives)).map(|shot| shot.id.clone())
        });
        let mut mutations = Vec::new();
        if active.as_deref().unwrap_or_default() != snapshot.active_shot_id {
            mutations.push(ShootingMutation::SetActiveShot(SetActiveShotMutation { shot_id: active.clone() }));
        }
        for id in &doomed {
            mutations.push(ShootingMutation::DeleteShot(DeleteShot { id: id.clone() }));
            let slot = format!("shot-camera:{id}");
            if snapshot.saved_cameras.iter().any(|entry| entry.id == slot) && snapshot.shots.iter().filter(survives).all(|shot| shot.camera_id.as_ref() != Some(&slot)) {
                mutations.push(ShootingMutation::DeleteSavedCamera(DeleteSavedCamera { id: slot }));
            }
        }
        Ok(Emit { artifact_mutations: mutations, config_mutations: vec![selection(active.into_iter().collect())], ..Default::default() })
    }
}
//#endregion 🔖️DeleteShots

//#region 🔖️MoveShots
pub mod move_shots {
    use super::*;

    /// 🔃️ Moves the addressed shots one place `up` or `down` the shot list, keeping their order.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-shots")]
    pub struct MoveShots {
        pub shot_ids: Vec<String>,
        pub direction: String,
    }

    pub fn handle(payload: &MoveShots, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let down = match payload.direction.as_str() {
            "up" => false,
            "down" => true,
            other => return Err(invalid_value("direction", other)),
        };
        let targets: Vec<&str> = target_shots(doc.snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids).iter().map(|shot| shot.id.as_str()).collect();
        let mut order: Vec<&str> = doc.snapshot.shots.iter().map(|shot| shot.id.as_str()).collect();
        let mut mutations = Vec::new();
        for step in 0..order.len() {
            let index = if down { order.len() - 1 - step } else { step };
            let neighbour = if down { index + 1 } else { index.wrapping_sub(1) };
            if targets.contains(&order[index]) && order.get(neighbour).is_some_and(|other| !targets.contains(other)) {
                mutations.push(ShootingMutation::ReorderShots(ReorderShots { id: order[index].to_owned(), to_index: neighbour }));
                order.swap(index, neighbour);
            }
        }
        Ok(Emit::mutations(mutations))
    }
}
//#endregion 🔖️MoveShots

//#region 🔖️DropShots
pub mod drop_shots {
    use super::*;

    /// 🧲️ Puts a dragged shot, or the whole selection it belongs to, before or after the row it is dropped on.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "drop-shots")]
    pub struct DropShots {
        pub shot_ids: Vec<String>,
        pub target_id: String,
        pub drop_position: String,
    }

    /// 🔃️ The moves that put `moved`, in list order, beside `target`.
    pub fn drop_moves(order: &[&str], moved: &[&str], target: &str, after: bool) -> Vec<(String, usize)> {
        if moved.contains(&target) || !order.contains(&target) {
            return Vec::new();
        }
        let block: Vec<&str> = order.iter().copied().filter(|id| moved.contains(id)).collect();
        let mut wanted: Vec<&str> = order.iter().copied().filter(|id| !moved.contains(id)).collect();
        let at = wanted.iter().position(|id| *id == target).map_or(wanted.len(), |index| index + usize::from(after));
        wanted.splice(at..at, block);
        let mut current: Vec<&str> = order.to_vec();
        let mut moves = Vec::new();
        for (index, id) in wanted.iter().enumerate() {
            if current[index] != *id {
                let from = current.iter().position(|other| other == id).unwrap_or(index);
                let row = current.remove(from);
                current.insert(index, row);
                moves.push(((*id).to_owned(), index));
            }
        }
        moves
    }

    pub fn handle(payload: &DropShots, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let after = match payload.drop_position.as_str() {
            "before" => false,
            "after" => true,
            other => return Err(invalid_value("dropPosition", other)),
        };
        let selected = &cfg.snapshot.selected_shot_ids;
        let dragged = if payload.shot_ids.iter().any(|id| selected.contains(id)) { selected } else { &payload.shot_ids };
        let order: Vec<&str> = doc.snapshot.shots.iter().map(|shot| shot.id.as_str()).collect();
        let moved: Vec<&str> = dragged.iter().map(String::as_str).collect();
        let target = payload.target_id.strip_prefix(SHOT_ROW_PREFIX).unwrap_or(&payload.target_id);
        Ok(Emit::mutations(drop_moves(&order, &moved, target, after).into_iter().map(|(id, to_index)| ShootingMutation::ReorderShots(ReorderShots { id, to_index })).collect()))
    }
}
//#endregion 🔖️DropShots

//#region 🔖️ToggleShotSelection
pub mod toggle_shot_selection {
    use super::*;

    /// ☑️ Adds shots to the selection or removes them, starting from the active shot while nothing is selected.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "toggle-shot-selection")]
    pub struct ToggleShotSelection {
        pub shot_ids: Vec<String>,
    }

    pub fn handle(payload: &ToggleShotSelection, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let mut chosen: Vec<String> = target_shots(doc.snapshot, &[], &cfg.snapshot.selected_shot_ids).iter().map(|shot| shot.id.clone()).collect();
        for shot_id in payload.shot_ids.iter().filter(|shot_id| doc.snapshot.shots.iter().any(|shot| &shot.id == *shot_id)) {
            match chosen.iter().position(|id| id == shot_id) {
                Some(index) => {
                    chosen.remove(index);
                }
                None => chosen.push(shot_id.clone()),
            }
        }
        Ok(Emit::config(vec![selection(chosen)]))
    }
}
//#endregion 🔖️ToggleShotSelection

//#region 🔖️Section
pub mod set_shot_section {
    use super::*;

    /// ✂️ Cuts the addressed shots with a preset plane through the active model, keeping their hatch and fill. `height` places a plan above the lowest point of the model.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-shot-section")]
    pub struct SetShotSection {
        pub shot_ids: Vec<String>,
        pub preset: String,
        #[value(default)]
        pub height: Option<f64>,
    }

    pub fn handle(payload: &SetShotSection, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if payload.preset == MIXED_VALUE || payload.preset == "custom" {
            return Ok(Emit::default());
        }
        if section_preset_normal(&payload.preset).is_none() {
            return Err(invalid_value("preset", &payload.preset));
        }
        let height = payload.height.unwrap_or(SECTION_PLAN_HEIGHT);
        if !height.is_finite() {
            return Err(invalid_value("height", &height.to_string()));
        }
        let snapshot = doc.snapshot;
        let unread = || Fault::new(FaultOrigin::App, FaultCode::new("shooting.section.model-unread"), "the model has not been read yet; open the scene once, then cut it");
        let mut mutations = Vec::new();
        for shot in target_shots(snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids) {
            let bounds = shot_model_bounds(snapshot, shot, &ctx.models).ok_or_else(unread)?;
            let (origin, normal) = section_preset(&payload.preset, bounds, height).ok_or_else(unread)?;
            let (hatch, fill) = shot.section.as_ref().map_or_else(|| ("solid".to_owned(), None), |section| (section.hatch.clone(), section.fill.clone()));
            let section = Some(ShootingSection { origin, normal, hatch, fill });
            if shot.section != section {
                mutations.push(ShootingMutation::SetShotSection(SetShotSectionMutation { id: shot.id.clone(), section }));
            }
        }
        Ok(Emit::mutations(mutations))
    }
}

pub mod clear_shot_section {
    use super::*;

    /// 🧹️ Draws the addressed shots uncut again.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "clear-shot-section")]
    pub struct ClearShotSection {
        pub shot_ids: Vec<String>,
    }

    pub fn handle(payload: &ClearShotSection, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let mutations = target_shots(doc.snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids)
            .into_iter()
            .filter(|shot| shot.section.is_some())
            .map(|shot| ShootingMutation::SetShotSection(SetShotSectionMutation { id: shot.id.clone(), section: None }))
            .collect();
        Ok(Emit::mutations(mutations))
    }
}
//#endregion 🔖️Section

//#region 🔖️Styles
/// 🖌️ One drawing assignment per shot whose settings `patch` changes.
fn restyle(shots: &[&ShootingShot], patch: &crate::ShootingDrawingPatch) -> Vec<ShootingMutation> {
    shots.iter().filter(|shot| patch.apply(shot.drawing.as_ref()).unwrap_or_default() != shot.drawing.clone().unwrap_or_default()).map(|shot| ShootingMutation::SetShotDrawing(SetShotDrawing { id: shot.id.clone(), patch: patch.clone() })).collect()
}

pub mod apply_shot_style {
    use super::*;

    /// 🎨️ Applies a style preset to the addressed shots.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "apply-shot-style")]
    pub struct ApplyShotStyle {
        pub shot_ids: Vec<String>,
        pub preset: String,
    }

    pub fn handle(payload: &ApplyShotStyle, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if payload.preset == MIXED_VALUE || payload.preset == "custom" {
            return Ok(Emit::default());
        }
        let patch = style_preset(&payload.preset).ok_or_else(|| invalid_value("preset", &payload.preset))?;
        Ok(Emit::mutations(restyle(&target_shots(doc.snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids), &patch)))
    }
}

pub mod copy_shot_style {
    use super::*;

    /// 🖨️ Gives the addressed shots the whole drawing settings of the source shot (the active one when unnamed).
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "copy-shot-style")]
    pub struct CopyShotStyle {
        pub from_shot_id: String,
        pub shot_ids: Vec<String>,
    }

    pub fn handle(payload: &CopyShotStyle, doc: &ArtifactView<'_, crate::ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let source = if payload.from_shot_id.is_empty() { crate::active_shot(snapshot) } else { snapshot.shots.iter().find(|shot| shot.id == payload.from_shot_id) };
        let Some(source) = source else { return Ok(Emit::default()) };
        let drawing = source.drawing.clone().unwrap_or_default();
        let patch = crate::ShootingDrawingPatch {
            background: Some(drawing.background),
            fill: Some(drawing.fill),
            fill_color: Some(crate::ShootingAssigned { value: drawing.fill_color }),
            fill_opacity: Some(drawing.fill_opacity),
            visible_lines: Some(drawing.visible_lines),
            hidden_lines: Some(drawing.hidden_lines),
            outline_lines: Some(drawing.outline_lines),
            visible_color: Some(drawing.visible_color),
            hidden_color: Some(drawing.hidden_color),
            outline_color: Some(drawing.outline_color),
            visible_width: Some(drawing.visible_width),
            hidden_width: Some(drawing.hidden_width),
            outline_width: Some(drawing.outline_width),
            section_width: Some(crate::ShootingAssigned { value: drawing.section_width }),
            line_easing: Some(drawing.line_easing),
            crease_angle: Some(drawing.crease_angle),
            intersection_lines: Some(drawing.intersection_lines),
            fill_style: Some(drawing.fill_style),
            fill_tones: Some(drawing.fill_tones),
            layer_mappings: Some(drawing.layer_mappings),
            restore_absent: true,
        };
        let targets: Vec<&ShootingShot> = target_shots(snapshot, &payload.shot_ids, &cfg.snapshot.selected_shot_ids).into_iter().filter(|shot| shot.id != source.id).collect();
        Ok(Emit::mutations(restyle(&targets, &patch)))
    }
}
//#endregion 🔖️Styles

//#region 🧪️Tests

//#endregion 🧪️Tests


