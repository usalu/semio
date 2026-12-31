//! 🗺️ GIS map viewer — the Map window: a read-only tiled-map render of the document's
//! positions/routes/regions plus the GIS map policy. This file imports nothing from the sibling editor surface
//! (`policyViewerPurityBreaches` forbids it outright).
//!
//! 🧭️ Everything a viewer may change is how ONE window looks: camera, hidden layers, render mode, vector style and level of detail,
//! all retained in that window's config, never in the artifact lane. Selection and hover are the framework-owned `"features"`
//! interaction domain.

#[path = "🎚️config/🦀️.rs"]
pub mod config;

use crate::tile_coordinates::gis_policy::{gis_map_extension, gis_map_lod_names, gis_map_overlays_value, gis_map_camera_box, gis_map_scene_descriptor_json, GIS_MAP_FRAMED_ZOOM_MAX, GIS_MAP_LAYER_KEYS, GIS_MAP_OVERLAY_POSITIONS, GIS_MAP_OVERLAY_REGIONS, GIS_MAP_OVERLAY_ROUTES};
use crate::GisMapSnapshot;
use semio_framework_surface::tiled_map::{projection::WORLD_HALF, MapHost, MAP_LOD_MODE_AUTOMATIC};
use semio_framework_value::DslValue;
use semio_plugin::surface_name;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDescriptor;
use semio_plugin::MeasureSelectItem;
use semio_plugin::WindowMeasure;
use semio_plugin::plugin_app_close_prelude::SurfaceKind as ContractSurfaceKind;
use semio_plugin::scene_surface;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::TiledMapScene;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "gis2d-view-map";
pub const BODY_KEY: &str = "gis2d.view.map";
const SURFACE_ID: &str = "gis2d.view.composite";
/// 👁️ The host's default camera, published while a window has never been panned: the `TiledMapHost`
/// fits the world exactly when the scene carries this string.
pub const GIS_MAP_VIEW_DEFAULT_CAMERA_JSON: &str = r#"{"x":0,"y":0,"zoom":1}"#;
/// 🧭️ The camera verb the react `TiledMapHost` dispatches after every pan/zoom. It is NOT
/// framework-reserved: undeclared, it lands as `dropped action "setCamera" … no window kind declares it`.
pub const SET_CAMERA_ACTION_ID: &str = "setCamera";
pub const FIT_WORLD_ACTION_ID: &str = "fitWorld";
pub const FOCUS_FEATURE_ACTION_ID: &str = "focusFeature";
pub const TOGGLE_LAYER_VISIBILITY_ACTION_ID: &str = "toggleLayerVisibility";
pub const SET_RENDER_MODE_ACTION_ID: &str = "setRenderMode";
pub const SET_VECTOR_STYLE_ACTION_ID: &str = "setVectorStyle";
pub const SET_LOD_MODE_ACTION_ID: &str = "setLodMode";
pub const MOVE_LAYER_ACTION_ID: &str = "moveLayer";
/// 🕹️ The framework-owned interaction domain the `TiledMapHost` picks and hovers features in.
pub const FEATURE_DOMAIN: &str = "features";
/// 🪪️ The controller the viewer's chrome dispatches to.
pub const CONTROLLER_ID: &str = "s.gis.gismap@1/*#viewer";
/// 🗂️ The layer toggles as `(icon, English, German)`, in the order of [`GIS_MAP_LAYER_KEYS`].
pub const LAYERS: [(&str, &str, &str); 11] = [
    ("layers", "Raster", "Raster"),
    ("cloud", "Water", "Wasser"),
    ("trees", "Land", "Land"),
    ("compass", "Roads", "Straßen"),
    ("building", "Buildings", "Gebäude"),
    ("square-dashed", "Borders", "Grenzen"),
    ("type", "Labels", "Beschriftungen"),
    ("crosshair", "Positions", "Positionen"),
    ("tags", "Position Labels", "Positionsbeschriftungen"),
    ("git-branch", "Routes", "Routen"),
    ("layers", "Regions", "Regionen"),
];
/// 🖼️ The render modes as `(value, English, German)`.
pub const RENDER_MODES: [(&str, &str, &str); 3] = [("image", "Image", "Bild"), ("vector", "Vector", "Vektor"), ("combined", "Combined", "Kombiniert")];
/// 🎨️ The vector styles as `(value, English, German)`.
pub const VECTOR_STYLES: [(&str, &str, &str); 3] = [("colored", "Colored", "Farbig"), ("figureGround", "Figure Ground", "Figur-Grund"), ("invertedFigure", "Inverted Figure", "Invertierte Figur")];
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧭️ The one verb a read-only map window owns. `ActionKind::View` and a window-config publication: a
/// camera is never document data, so it publishes no document mutation — which is exactly why a
/// VIEWER may own it. It declares its `camera` argument so the host's `{surfaceId, camera:{x,y,zoom}}`
/// survives `effective_action_args`, which keeps ONLY declared arg ids once an action declares any.
pub fn set_camera_action() -> ActionDefinition {
    let mut action = ActionDefinition::new(SET_CAMERA_ACTION_ID, LocalizedLabel::native("Set camera", "Kamera setzen"), ActionKind::View, "camera")
        .describe(LocalizedLabel::native("Sets the map window camera position and zoom.", "Legt Position und Zoom der Kamera im Kartenfenster fest."))
        .with_args(vec![ActionArgDef::text("camera", LocalizedLabel::native("Map camera", "Kartenkamera")).required()]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

fn view_action(id: &str, icon: &str, label: LocalizedLabel, description: LocalizedLabel, args: Vec<ActionArgDef>) -> ActionDefinition {
    let mut action = ActionDefinition::new(id, label, ActionKind::View, icon).describe(description).with_args(args);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

fn options(rows: &[(&str, &str, &str)]) -> Vec<ActionArgOption> {
    rows.iter().map(|(value, english, german)| ActionArgOption::new(*value, LocalizedLabel::native(*english, *german))).collect()
}

/// 🔭️ The automatic level of detail plus every band of the GIS policy, as `(value, name)` rows; band names are map vocabulary.
pub fn lod_modes(locale: semio_plugin::Locale) -> Vec<(String, String)> {
    std::iter::once((MAP_LOD_MODE_AUTOMATIC.to_string(), surface_name(locale, "Automatic", "Automatisch").to_string()))
        .chain(gis_map_lod_names().into_iter().map(|(id, english, german)| (id.to_string(), surface_name(locale, english, german).to_string())))
        .collect()
}

/// 🧱️ Every read-only verb of the map window.
pub fn actions() -> Vec<ActionDefinition> {
    let layers = GIS_MAP_LAYER_KEYS.iter().zip(LAYERS).map(|(key, (_, english, german))| ActionArgOption::new(*key, LocalizedLabel::native(english, german))).collect();
    let lods = lod_modes(semio_plugin::Locale::En).into_iter().zip(lod_modes(semio_plugin::Locale::De)).map(|((value, english), (_, german))| ActionArgOption::new(value, LocalizedLabel::native(&english, &german))).collect();
    vec![
        set_camera_action(),
        view_action(FIT_WORLD_ACTION_ID, "maximize-2", LocalizedLabel::native("Fit world", "Welt einpassen"), LocalizedLabel::native("Shows the whole world in the map window.", "Zeigt die ganze Welt im Kartenfenster."), Vec::new()),
        view_action(
            FOCUS_FEATURE_ACTION_ID,
            "target",
            LocalizedLabel::native("Focus feature", "Objekt fokussieren"),
            LocalizedLabel::native("Centres the map window on a position or route; without an id on the selected one.", "Zentriert das Kartenfenster auf eine Position oder Route; ohne Id auf die ausgewählte."),
            vec![ActionArgDef::text("featureId", LocalizedLabel::native("Feature", "Objekt")).default_value(&"")],
        ),
        view_action(
            TOGGLE_LAYER_VISIBILITY_ACTION_ID,
            "layers",
            LocalizedLabel::native("Toggle layer visibility", "Ebenensichtbarkeit umschalten"),
            LocalizedLabel::native("Shows or hides one layer in this map window.", "Blendet eine Ebene in diesem Kartenfenster ein oder aus."),
            vec![ActionArgDef::select("layerId", LocalizedLabel::native("Layer", "Ebene"), layers).required()],
        ),
        view_action(
            MOVE_LAYER_ACTION_ID,
            "layers",
            LocalizedLabel::native("Move layer", "Ebene verschieben"),
            LocalizedLabel::native("Draws the positions, routes or regions layer above or below its neighbour in this map window.", "Zeichnet die Ebene der Orte, Routen oder Gebiete in diesem Kartenfenster über oder unter ihre Nachbarebene."),
            vec![
                ActionArgDef::select("layerId", LocalizedLabel::native("Layer", "Ebene"), vec![ActionArgOption::new("positions", LocalizedLabel::native("Positions", "Orte")), ActionArgOption::new("routes", LocalizedLabel::native("Routes", "Routen")), ActionArgOption::new("regions", LocalizedLabel::native("Regions", "Gebiete"))]).required(),
                ActionArgDef::select("direction", LocalizedLabel::native("Direction", "Richtung"), vec![ActionArgOption::new("up", LocalizedLabel::native("Up", "Nach oben")), ActionArgOption::new("down", LocalizedLabel::native("Down", "Nach unten"))]).required(),
            ],
        ),
        view_action(SET_RENDER_MODE_ACTION_ID, "image", LocalizedLabel::native("Set render mode", "Darstellungsmodus festlegen"), LocalizedLabel::native("Draws image tiles, vector tiles or both.", "Zeichnet Bildkacheln, Vektorkacheln oder beide."), vec![ActionArgDef::select("value", LocalizedLabel::native("Render mode", "Darstellungsmodus"), options(&RENDER_MODES)).required()]),
        view_action(SET_VECTOR_STYLE_ACTION_ID, "palette", LocalizedLabel::native("Set vector style", "Vektorstil festlegen"), LocalizedLabel::native("Paints the vector tiles colored or as figure-ground.", "Malt die Vektorkacheln farbig oder als Figur-Grund."), vec![ActionArgDef::select("value", LocalizedLabel::native("Vector style", "Vektorstil"), options(&VECTOR_STYLES)).required()]),
        view_action(SET_LOD_MODE_ACTION_ID, "layers", LocalizedLabel::native("Set level of detail", "Detailstufe festlegen"), LocalizedLabel::native("Pins a level of detail or follows the zoom.", "Fixiert eine Detailstufe oder folgt dem Zoom."), vec![ActionArgDef::select("value", LocalizedLabel::native("Level of detail", "Detailstufe"), lods).required()]),
    ]
}

/// 🧱️ Stitched into the viewer manifest by `crate::viewer::gismap::create_gismap_viewer`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Map", "Karte"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::TiledMap,
        icon_id: "globe".into(),
        options: WindowOptions::default(),
        actions: actions(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

fn descriptor(action: &str, args: Option<DslValue>) -> ActionDescriptor {
    ActionDescriptor { controller_id: CONTROLLER_ID.into(), action: action.into(), args }
}

fn select(id: &str, label: &str, value: &str, rows: Vec<(String, String)>, action: &str) -> WindowMeasure {
    WindowMeasure::Select { id: id.into(), label: Some(label.into()), value: value.into(), items: rows.into_iter().map(|(value, label)| MeasureSelectItem { id: value.clone(), value, label }).collect(), on_change: descriptor(action, None) }
}

/// 🎚️ The window chrome: render mode, vector style, level of detail and the layer toggles of one window.
pub fn measures(window: Option<&config::GisMapViewerWindowConfig>, locale: semio_plugin::Locale) -> Vec<WindowMeasure> {
    let window = window.cloned().unwrap_or_default();
    let rows = |table: &[(&str, &str, &str)]| table.iter().map(|(value, english, german)| ((*value).to_string(), surface_name(locale, english, german).to_string())).collect();
    let layers = GIS_MAP_LAYER_KEYS
        .iter()
        .zip(LAYERS)
        .map(|(key, (icon, english, german))| WindowMeasure::Toggle {
            id: format!("gis2d-view-window.layer.{key}"),
            icon_id: icon.into(),
            label: Some(surface_name(locale, english, german).into()),
            pressed: !window.hidden_layers.iter().any(|hidden| hidden == key),
            text: None,
            on_change: descriptor(TOGGLE_LAYER_VISIBILITY_ACTION_ID, Some(DslValue::object([("layerId".to_string(), DslValue::String((*key).to_string()))]))),
        })
        .collect();
    vec![
        select("gis2d-view-window.render-mode", surface_name(locale, "Render mode", "Darstellungsmodus"), &window.render_mode, rows(&RENDER_MODES), SET_RENDER_MODE_ACTION_ID),
        select("gis2d-view-window.vector-style", surface_name(locale, "Vector style", "Vektorstil"), &window.vector_style, rows(&VECTOR_STYLES), SET_VECTOR_STYLE_ACTION_ID),
        select("gis2d-view-window.lod-mode", surface_name(locale, "Level of detail", "Detailstufe"), &window.lod_mode, lod_modes(locale), SET_LOD_MODE_ACTION_ID),
        WindowMeasure::Group {
            id: "gis2d-view-window.layers".into(),
            label: surface_name(locale, "Layers", "Ebenen").into(),
            default_open: Some(true),
            active_utility_id: None,
            value: None,
            min: None,
            max: None,
            step: None,
            ready: None,
            loading: None,
            waiting: None,
            on_change: None,
            children: layers,
        },
    ]
}
//#endregion 🔖️Definition

//#region 🔖️Camera
/// 🗂️ `"position"`, `"route"` or `"region"` by membership in the document, `None` for an id it does not carry.
pub fn feature_kind(document: &GisMapSnapshot, id: &str) -> Option<&'static str> {
    [("position", &document.positions), ("route", &document.routes), ("region", &document.regions)].into_iter().find(|(_, features)| features.iter().any(|feature| feature.id == id)).map(|(kind, _)| kind)
}

fn framed([x, y]: [f64; 2], [span_x, span_y]: [f64; 2], focus: bool) -> config::GisMapViewerCamera {
    config::GisMapViewerCamera { x, y, zoom: GIS_MAP_FRAMED_ZOOM_MAX, span_x, span_y, framed: true, focus }
}

/// 🌍️ The camera framing the whole world.
pub fn world_camera() -> config::GisMapViewerCamera {
    framed([0.0; 2], [2.0 * WORLD_HALF; 2], false)
}

/// 🔍️ The camera focusing the document's feature `id`; `None` when the map draws no such feature.
pub fn focus_camera(document: &GisMapSnapshot, id: &str) -> Option<config::GisMapViewerCamera> {
    let layer = match feature_kind(document, id)? {
        "position" => GIS_MAP_OVERLAY_POSITIONS,
        "route" => GIS_MAP_OVERLAY_ROUTES,
        _ => GIS_MAP_OVERLAY_REGIONS,
    };
    let mut host = MapHost::with_extension(gis_map_extension());
    host.sync_map_json(&semio_framework_pack_json::to_json_string(&DslValue::object([("overlays".to_string(), gis_map_overlays_value(document))]))).ok()?;
    let (centre, span) = gis_map_camera_box(&host.overlay_feature(layer, id)?.coordinates)?;
    Some(framed(centre, span, true))
}

/// 🖼️ The camera framing every feature of the document; `None` for an empty map.
pub fn content_camera(document: &GisMapSnapshot) -> Option<config::GisMapViewerCamera> {
    fn vertices(value: &DslValue, points: &mut Vec<[f64; 2]>) {
        let DslValue::Array(entries) = value else { return };
        match entries.as_slice() {
            [lon, lat, ..] if lon.as_f64().is_some() && lat.as_f64().is_some() => points.push([lon.as_f64().unwrap_or_default(), lat.as_f64().unwrap_or_default()]),
            nested => nested.iter().for_each(|entry| vertices(entry, points)),
        }
    }
    let DslValue::Object(layers) = gis_map_overlays_value(document) else { return None };
    let mut points = Vec::new();
    for (_, features) in &layers {
        if let DslValue::Array(features) = features {
            features.iter().filter_map(|feature| feature.get("coordinates")).for_each(|coordinates| vertices(coordinates, &mut points));
        }
    }
    let (centre, span) = gis_map_camera_box(&points)?;
    Some(framed(centre, span, false))
}
//#endregion 🔖️Camera

//#region 🔖️Render
/// 🕹️ The live selection and hover of the [`FEATURE_DOMAIN`] domain.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    pub selected: Vec<String>,
    pub hovered: Vec<String>,
}

impl Marks {
    /// 🗺️ The `{positions, routes, regions}` shape the `TiledMapHost` highlights.
    pub fn selection_json(&self, document: &GisMapSnapshot) -> String {
        let mut kinds = std::collections::HashMap::new();
        for (kind, features) in [("position", &document.positions), ("route", &document.routes), ("region", &document.regions)] {
            for feature in features { kinds.entry(feature.id.as_str()).or_insert(kind); }
        }
        let bag = |kind: &str| self.selected.iter().filter(|id| kinds.get(id.as_str()) == Some(&kind)).collect::<Vec<_>>();
        serde_json::json!({ "positions": bag("position"), "routes": bag("route"), "regions": bag("region") }).to_string()
    }

    /// 🐁️ The `{kind, id}` hover shape of the `TiledMapHost`, `"null"` when no document feature is hovered.
    pub fn hover_json(&self, document: &GisMapSnapshot) -> String {
        self.hovered
            .first()
            .and_then(|id| feature_kind(document, id).map(|kind| serde_json::json!({ "kind": kind, "id": id }).to_string()))
            .unwrap_or_else(|| "null".to_string())
    }
}

/// 👁️ Pure `(document, retained view, marks) -> UiNode` read. A window without a camera of its own frames the document's
/// features; an empty map publishes the default camera string the host fits to the world.
pub fn render(document: &GisMapSnapshot, window: Option<&config::GisMapViewerWindowConfig>, marks: &Marks, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let window = window.cloned().unwrap_or_default();
    let camera = if window.camera == config::GisMapViewerCamera::default() { content_camera(document) } else { Some(window.camera) };
    let camera_json = camera.map_or_else(|| GIS_MAP_VIEW_DEFAULT_CAMERA_JSON.to_string(), |camera| camera.scene_camera_json());
    let mut scene = TiledMapScene::base(gis_map_scene_descriptor_json(document, &window.layer_order), camera_json);
    let visibility: std::collections::BTreeMap<&str, bool> = GIS_MAP_LAYER_KEYS.iter().map(|key| (*key, !window.hidden_layers.iter().any(|hidden| hidden == key))).collect();
    scene.layer_visibility_json = serde_json::to_string(&visibility).unwrap_or_else(|_| "{}".into());
    scene.render_mode = window.render_mode;
    scene.vector_style = window.vector_style;
    scene.lod_mode = window.lod_mode;
    scene.selection_json = marks.selection_json(document);
    scene.hover_json = marks.hover_json(document);
    scene_surface(SURFACE_ID, ContractSurfaceKind::TiledMap, &scene, surface_name(locale, "Map", "Karte"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
