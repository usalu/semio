//! 🧰️ UI node builders and ports of the shooting editor: the action constructors, the scene value helpers, the tree item builder and the photo io ports. See [`super`].

use crate::editor::shooting::config::{ShootingConfig, ShootingConfigMutation};
use crate::{ShootingSnapshot, SHOOTING_DOCUMENT_SCHEMA};
use semio_plugin::tree_item_with_action;
use semio_plugin::AppIo;
use semio_plugin::DslValue;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_ui_locale::Label;

//#region 🔖️Constants
pub const SHOOTING_PLAY_APP_ID: &str = "s.shooting.shooting@1/*#editor";
pub const SHOOTING_PLAY_CONTROLLER_ID: &str = SHOOTING_PLAY_APP_ID;
/// 🕹️ The framework-owned interaction domain (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM)?
/// covering asset pick/marquee selection and pointer hover in the 3d scene window — granularity `"asset"`
/// only, `HierarchyProvider::Flat`. Shot selection is NOT part of this domain — see
/// `ShootingConfig::selected_shot_ids`'s doc comment.
pub const SHOOTING_INTERACTION_DOMAIN: &str = "assets";
/// 📦️ The one granularity of [`SHOOTING_INTERACTION_DOMAIN`]: a whole asset.
pub const SHOOTING_ASSET_GRANULARITY: &str = "asset";
//#endregion 🔖️Constants

//#region 🔖️Commands
/// 🕹️ Per-dispatch app-struct state that is neither document nor config: a read-only snapshot of the
/// `"assets"` interaction domain's current selection ids (see [`SHOOTING_INTERACTION_DOMAIN`]). The
/// `semio_plugin::app_commands!`-generated `dispatch` has no way to thread `InteractionView`
/// itself (see that macro's own doc comment on `ctx`), so `ArtifactApp::handle` reads it once and hands
/// it down through this app-owned context instead — used by the retained `translate/rotate/scale-
/// Selection` gumball verbs (`🎮️commands/🧭️gumball`) as their fallback-to-current-selection source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShootingDispatchCtx {
    pub selected_asset_ids: Vec<String>,
    pub models: Vec<crate::editor::shooting::transient::ShootingModelLayers>,
    /// 🔲️ The scene viewport a host last reported, empty while none has.
    pub viewport: Vec<f64>,
    /// 🗣️ The presentation a command words its notices in; a headless batch has none.
    pub view: Option<std::sync::Arc<semio_plugin::ViewModel>>,
}
//#endregion 🔖️Commands

//#region 🔖️ResetDocument
/// 🌱️ Builds a `Effect::LoadDocument` that swaps the live document to `scene` OUTSIDE undo
/// history — the sanctioned non-mutation path for a whole-document replace (file import,
/// load-example, dev document load). Per `📓️taxonomy.md`, whole-document replace is banned outright with NO
/// replacement mutation: whole-document replace is not expressible as an in-history `Mutation` at
/// all. Every former "replace the whole document" gesture in this package (`import_media`'s
/// `"artifact:in"` above, `commands::document::{import_snapshot_json,set_active_example,reset_snapshot}`)
/// builds this effect instead of an `Emit::mutations([...])`. The spr is a fresh, edit-free op-log
/// for `scene` — `store::os_store::text_format::empty_document_spr`, never a minted `create_document_envelope` (an envelope
/// dropped without its bounded retirement authority traps the guest on Drop).
pub fn reset_document_effect(scene: &ShootingSnapshot) -> semio_plugin::Effect {
    let pack = <ShootingSnapshot as pack::snapshot::ArtifactPack>::encode_pack(scene);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("shooting", SHOOTING_DOCUMENT_SCHEMA));
    semio_plugin::Effect::LoadDocument { pack, spr }
}
//#endregion 🔖️ResetDocument


//#region 🔖️Utilities
/// 🎯️ An `ActionDescriptor` addressed at this app — the single factory every taxonomy node's chrome
/// (`☑️options/*`, `📌️panels/*`) builds its `on_change`/item actions with.
pub fn shooting_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(SHOOTING_PLAY_CONTROLLER_ID).action(action, args)
}

/// 🎯️ The shots a command or panel addresses: `shot_ids`, else the selected shots, else the active one.
pub fn target_shots<'a>(snapshot: &'a crate::ShootingSnapshot, shot_ids: &[String], selected: &[String]) -> Vec<&'a crate::ShootingShot> {
    let wanted = if shot_ids.is_empty() { selected } else { shot_ids };
    let chosen: Vec<_> = snapshot.shots.iter().filter(|shot| wanted.contains(&shot.id)).collect();
    if chosen.is_empty() && shot_ids.is_empty() { crate::active_shot(snapshot).into_iter().collect() } else { chosen }
}

/// 📄️ The paper sizes of a sheet in portrait millimetres: ISO 216 A0 to A4 and the North American Letter and Tabloid.
pub const PAPER_SIZES: [(&str, f64, f64); 7] = [("a0", 841.0, 1189.0), ("a1", 594.0, 841.0), ("a2", 420.0, 594.0), ("a3", 297.0, 420.0), ("a4", 210.0, 297.0), ("letter", 215.9, 279.4), ("tabloid", 279.4, 431.8)];

/// 🧭️ The two ways a sheet lies.
pub const SHEET_ORIENTATIONS: [&str; 2] = ["portrait", "landscape"];

/// 🫥️ The sheet choice of a size that is no paper size.
pub const CUSTOM_SHEET: &str = "custom";

/// 📄️ The `<paper>-<orientation>` ids of every sheet, in menu order.
pub fn sheet_ids() -> impl Iterator<Item = String> {
    PAPER_SIZES.into_iter().flat_map(|(paper, _, _)| SHEET_ORIENTATIONS.map(|orientation| format!("{paper}-{orientation}")))
}

/// 🏷️ The paper name of the sheet `id`, the same in every language.
pub fn paper_name(id: &str) -> String {
    match id.split_once('-').map_or(id, |(paper, _)| paper) {
        "letter" => "Letter".into(),
        "tabloid" => "Tabloid".into(),
        size => size.to_uppercase(),
    }
}

/// 📏️ Width and height of the sheet `id` in millimetres.
pub fn sheet_millimetres(id: &str) -> Option<(f64, f64)> {
    let (paper, orientation) = id.split_once('-')?;
    let (_, short, long) = PAPER_SIZES.into_iter().find(|(name, _, _)| *name == paper)?;
    match orientation {
        "portrait" => Some((short, long)),
        "landscape" => Some((long, short)),
        _ => None,
    }
}

/// 🖼️ Width and height of the sheet `id` in pixels at `resolution`; `None` for an unknown sheet or one above the pixel limit.
pub fn sheet_pixels(id: &str, resolution: f64) -> Option<(u32, u32)> {
    let (width, height) = sheet_millimetres(id)?;
    Some((crate::ShootingShot::pixels_from_millimetres(width, resolution)?, crate::ShootingShot::pixels_from_millimetres(height, resolution)?))
}

/// 🔎️ The sheet `shot` already measures at its resolution, to within one rounded pixel per side; else [`CUSTOM_SHEET`].
pub fn sheet_of(shot: &crate::ShootingShot) -> String {
    let deviation = |id: &str| sheet_pixels(id, shot.dpi()).map(|(width, height)| (width.abs_diff(shot.width), height.abs_diff(shot.height)));
    sheet_ids()
        .filter_map(|id| deviation(&id).filter(|(width, height)| *width <= 1 && *height <= 1).map(|(width, height)| (width + height, id)))
        .min_by_key(|(total, _)| *total)
        .map_or_else(|| CUSTOM_SHEET.to_owned(), |(_, id)| id)
}

/// 🔢️ A number as the inspector shows it: at most three decimals, without the noise of binary fractions.
pub fn rounded_text(value: f64) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 { "0".into() } else { rounded.to_string() }
}

/// 🎚️ The top bit of `ShootingConfig::fit_revision`: the user has posed the scene camera since it was last framed.
pub const CAMERA_POSED: u32 = 1 << 31;

/// 🖼️ Whether the scene window shows the fit of the active model rather than the stored camera.
pub fn scene_is_framed(config: &ShootingConfig) -> bool {
    config.center_model && config.fit_revision & CAMERA_POSED == 0
}

/// 🔁️ The `fit_revision` that asks the scene window to frame anew.
pub fn next_fit_revision(fit_revision: u32) -> u32 {
    (fit_revision & !CAMERA_POSED).wrapping_add(1)
}

/// 🎯️ The config edits that frame the active model after it was chosen, imported or replaced.
pub fn frame_active_model(config: &ShootingConfig) -> Vec<ShootingConfigMutation> {
    let revision = ShootingConfigMutation::SetFitRevision(crate::editor::shooting::config::SetFitRevision { value: next_fit_revision(config.fit_revision) });
    let center = (!config.center_model).then(|| ShootingConfigMutation::SetCenterModel(crate::editor::shooting::config::SetCenterModel { value: true }));
    center.into_iter().chain([revision]).collect()
}

/// 🫳️ Drops the picked assets through the framework interaction lane, so that an asset chosen by activating it is the
/// only one the scene shows and no transform handles stay behind.
pub fn drop_asset_picks() -> semio_plugin::Effect {
    let text = |value: &str| DslValue::String(value.into());
    let args = DslValue::object([("domainId".to_string(), text(SHOOTING_INTERACTION_DOMAIN)), ("targets".to_string(), text("[]")), ("merge".to_string(), text("replace")), ("method".to_string(), text("pick"))]);
    semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(), args: Some(args), delay_ms: 0 }
}

/// 🔄️ `point` turned by the unit quaternion `[x, y, z, w]`.
pub fn rotated([x, y, z, w]: [f64; 4], point: [f64; 3]) -> [f64; 3] {
    let cross = |u: [f64; 3], v: [f64; 3]| [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let twice = cross([x, y, z], point).map(|value| 2.0 * value);
    let turned = cross([x, y, z], twice);
    std::array::from_fn(|axis| point[axis] + w * twice[axis] + turned[axis])
}

/// 🎯️ Where the model of `asset` is seen: the centre of the box a scene host reported for it, placed like the asset;
/// its origin while no host has read the model.
pub fn model_center(asset: &crate::ShootingAsset, models: &[crate::editor::shooting::transient::ShootingModelLayers]) -> [f64; 3] {
    let token = crate::editor::shooting::transient::layers_token(&asset.url);
    let Some(local) = models.iter().find(|model| model.token == token).and_then(|model| model.bounds) else { return asset.origin };
    let scale = crate::shooting_asset_scale(asset);
    let centre = rotated(asset.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), std::array::from_fn(|axis| (local[axis] + local[axis + 3]) / 2.0 * scale[axis]));
    std::array::from_fn(|axis| centre[axis] + asset.origin[axis])
}

/// 🕹️ Where the transform handles of the picked assets sit and what they turn and scale about: the mean of the centres
/// of their models.
pub fn gumball_pivot(snapshot: &ShootingSnapshot, selected: &[String], models: &[crate::editor::shooting::transient::ShootingModelLayers]) -> Option<[f64; 3]> {
    let centres: Vec<[f64; 3]> = snapshot.assets.iter().filter(|asset| selected.contains(&asset.id)).map(|asset| model_center(asset, models)).collect();
    let count = centres.len() as f64;
    (!centres.is_empty()).then(|| std::array::from_fn(|axis| centres.iter().map(|centre| centre[axis]).sum::<f64>() / count))
}

/// 🏷️ What the document tree puts before a shot's id to key its row.
pub const SHOT_ROW_PREFIX: &str = "shooting-shot:";

/// 🧭️ The arguments that turn the scene camera to one standard view.
pub fn standard_view_args(view: &str) -> DslValue {
    DslValue::object([("view".to_string(), DslValue::String(view.into()))])
}

/// 🎛️ Addresses host window chrome with its native action descriptor.
pub fn shooting_window_action(action: &str, args: Option<DslValue>) -> semio_plugin::ActionDescriptor {
    semio_plugin::ActionDescriptor { controller_id: SHOOTING_PLAY_CONTROLLER_ID.into(), action: action.into(), args }
}

/// 🫥️ The value a choice shows while the edited shots disagree; writing it changes nothing.
pub const MIXED_VALUE: &str = "mixed";

/// 🎨️ The drawing style presets, in menu order.
pub const STYLE_PRESETS: [&str; 5] = ["lineDrawing", "dashedHidden", "hiddenLine", "tones", "shaded"];

/// 🎨️ The controls a style preset sets; line colours, widths and layer styles stay.
pub fn style_preset(preset: &str) -> Option<crate::ShootingDrawingPatch> {
    let (fill, style, color) = match preset {
        "lineDrawing" | "dashedHidden" => (false, None, None),
        "hiddenLine" => (true, Some("flat"), Some("#ffffff")),
        "tones" => (true, Some("tones"), None),
        "shaded" => (true, Some("shaded"), None),
        _ => return None,
    };
    Some(crate::ShootingDrawingPatch {
        fill: Some(fill),
        fill_style: style.map(str::to_owned),
        fill_color: fill.then(|| crate::ShootingAssigned { value: color.map(str::to_owned) }),
        fill_opacity: fill.then_some(1.0),
        visible_lines: Some(true),
        hidden_lines: Some(preset == "dashedHidden"),
        ..Default::default()
    })
}

/// ✂️ The section presets, in menu order.
pub const SECTION_PRESETS: [&str; 3] = ["horizontal", "verticalX", "verticalY"];

/// 🧭️ The removed direction of a preset: a plan looks down, a cut along X is seen from the front, a cut along Y from the right.
pub fn section_preset_normal(preset: &str) -> Option<[f64; 3]> {
    match preset {
        "horizontal" => Some([0.0, 0.0, 1.0]),
        "verticalX" => Some([0.0, -1.0, 0.0]),
        "verticalY" => Some([1.0, 0.0, 0.0]),
        _ => None,
    }
}

/// 🏷️ Admits localized text into the semantic UI contract.
pub fn ui_label(value: &str) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    value.try_into().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.label.capacity", "fixed UI label admission failed"))
}

/// 📝️ Admits a fixed shooting UI string.
pub fn ui_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::UiText> {
    semio_ui_contract::UiText::try_from_str(value.as_ref()).ok_or_else(ui_capacity_error)
}

/// 🧱️ Finalizes a shooting UI node with explicit identity.
pub fn ui_node<B: semio_ui_contract::HasBase + semio_ui_contract::Buildable>(builder: B, id: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    builder.try_id(id).map_err(|_| ui_capacity_error())?.try_build().map_err(|_| ui_capacity_error())
}

/// 👶️ Admits a complete collection of shooting UI children.
pub fn ui_children<B: semio_ui_contract::HasChildren>(builder: B, children: impl IntoIterator<Item = semio_plugin::BuiltNode>) -> semio_plugin::UiAssemblyResult<B> {
    builder.try_children(children).map_err(|_| ui_capacity_error())
}

/// 🚧️ Reports fixed-capacity UI admission failure.
pub fn ui_capacity_error() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("shooting.ui.capacity", "shooting UI admission failed")
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(semio_plugin::UiValue::Text).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}

/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}

/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}

/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

/// 🌳️ Layers an `icon_id` onto the SDK's `tree_item_with_action` skeleton — the SDK primitive's third
/// parameter is `description`, not an icon, so the shooting-specific icon assignment stays local. Shared
/// by the document and catalogue panels (two consumers)?.
pub fn tree_item_with_icon(
    id: impl AsRef<str>,
    label: impl TryInto<Label>,
    icon_id: &str,
    action: semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let label: Label = label.try_into().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.tree-item.label", "tree-item label conversion failed"))?;
    let mut node = tree_item_with_action(id, label.as_str(), None, action?)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(semio_plugin::UiText::try_from_str(icon_id).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.tree-item.icon", "fixed tree-item icon admission failed"))?);
    }
    Ok(node)
}
//#endregion 🔖️Utilities

//#region 🔖️Io
/// 🔌️ This app's typed media I/O surface (`AppDefinition.io`) — mirrors the `ArtifactKindSpec` literal
/// `crate::artifact_kind` already declares (schema/media type/presentation fields
/// copied verbatim); the sole app-specific port is `photos:out` (see `shooting_photos_out_port` below)
/// — the implicit document in/out ports cover the rest.
///
/// ⚠️ `export_formats`/`import_formats` stay empty: `AppIo` (unlike `ArtifactKindSpec`) carries no
/// `export_stdio_kinds`/`import_stdio_kinds` string peer to hold the real `["s.stdio.svg",
/// "s.stdio.png"]` list, and its field type (a `Vec` of the framework's closed media-format enum) is
/// framework-owned (`🧰️framework/🔨️modules/🛂️manifest`), out of this plugin's write scope. Confirmed
/// dead as of this migration —
/// `app.io.export_formats`/`import_formats` have no framework reader (`app.io.all_ports()`/
/// `document_schema`/`artifact.component_kind` are the only fields anything consumes) — so emptying
/// them drops no live behavior. `crate::artifact_kind()`'s `export_stdio_kinds`/
/// `import_stdio_kinds` remain the live source of truth for this artifact's real format list.
pub fn shooting_io() -> AppIo {
    AppIo {
        artifact_schema: SHOOTING_DOCUMENT_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        ports: vec![shooting_photos_out_port()],
        export_formats: vec![],
        import_formats: vec![],
        artifact: semio_plugin::ArtifactPresentation { id: "2d.shooting".into(), name: "2D Shooting".into(), dimension: "2d".into(), component_kind: "shooting".into() },
    }
}

/// 🔌️ `photos:out` — the shooting document's captured photo(s), as `2d.image` raster media (workflow
/// port surface; WORKFLOWS-END-TO-END-TYPED-PORTS-REAL-SCHEMA-FLOW-CONFIG-ON-NODE Wave 2 port recipe).
/// `Many`/optional: a shooting document may carry several shots, and downstream consumers (e.g.
/// remodel's `photos:in`) may connect before any shot exists.
pub fn shooting_photos_out_port() -> semio_plugin::MediaPortSpec {
    semio_plugin::MediaPortSpec {
        id: "photos:out".into(),
        label: semio_plugin::LocalizedLabel::native("Photos", "Fotos"),
        direction: semio_plugin::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        kind_id: Some("2d.image".into()),
        required: false,
        multiplicity: semio_framework::PortMultiplicity::Many,
    }
}

/// 🖼️ Exports the active shot's rendered scene as a `2d.image` `Media` payload for the `photos:out`
/// port — reuses the same SVG-then-rasterize pipeline (`crate::standards::v1::subsets::any::io::text::snapshot::shooting_scene_svg` +
/// `rasterize_svg_to_png_base64`) as the `exportActiveShot`/PNG shell action, so there is exactly one
/// photo renderer.
pub fn shooting_photo_media(snapshot: &ShootingSnapshot) -> Result<Media, MediaError> {
    let (svg, width, height) = crate::standards::v1::subsets::any::io::text::snapshot::shooting_scene_svg(snapshot).map_err(|error| MediaError::Payload("photos:out".into(), error))?;
    let png_base64 = semio_os::rasterize_svg_to_png_base64(&svg, width, height).map_err(|error| MediaError::Payload("photos:out".into(), error))?;
    Ok(Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: png_base64 } })
}
//#endregion 🔖️Io
