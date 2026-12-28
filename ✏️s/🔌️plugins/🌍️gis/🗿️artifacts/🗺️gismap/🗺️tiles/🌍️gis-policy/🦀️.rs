//! 🌍️ GIS map policy: the OpenStreetMap / OpenMapTiles level-of-detail bands, tile pyramid and cartography, the layer toggles, the positions/routes/regions overlay layers and the vector style presets this plugin's maps render by, as one framework [`MapPolicyDescriptor`].
//!
//! Moved from the framework tiled map (`🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🌍️gis-policy`), which now only interprets a neutral policy. The editor's map host installs [`gis_map_extension`]; the editor and viewer map windows ship [`gis_map_scene_descriptor_json`], so the wgpu engine surface and the browser session render by the same policy.

use crate::{GisMapSnapshot, MapFeature};
use semio_framework_surface::tiled_map::{
    map_layer_weight_slider_ids_json, map_lod_scale_json, map_policy_descriptor_json, CanvasExtension, DescribedMapPolicy, MapExtension, MapLayerRole, MapLayerTarget, MapLayerToggle, MapLodBand, MapOverlayGeometry, MapOverlayLayer, MapOverlayStyleFill, MapPaintTechnique, MapPaletteSlot, MapPolicy, MapPolicyDescriptor, MapStylePreset,
};
use semio_framework_surface::tiled_map::projection::lonlat_to_world;
use semio_framework_value::{DslValue, ToValue};
use std::sync::{Arc, OnceLock};

#[path = "🎨️vector-style/🦀️.rs"]
mod vector_style;
#[path = "🗂️class-legend/🦀️.rs"]
mod class_legend;
pub use class_legend::{gis_map_attribute_names, gis_map_class_legend};

// #region 🔖️GisMapPolicy
// #region 🔖️MapLod
/// 🆔️ Id of the GIS map policy and of its map extension.
pub const GIS_MAP_POLICY_ID: &str = "gis.map/openmaptiles";

/// 🗂️ The GIS bands, coarse to fine: id, English and German name, description and upper camera zoom (none for the finest).
const GIS_MAP_LODS: [(&str, &str, &str, &str, Option<f64>); 8] = [
    ("world", "World", "Welt", "Entire planet; coarsest OSM tiles.", Some(360.0)),
    ("continent", "Continent", "Kontinent", "Multi-country overview.", Some(680.0)),
    ("country", "Country", "Land", "National extent.", Some(1_280.0)),
    ("region", "Region", "Region", "Regional detail.", Some(2_400.0)),
    ("city", "City", "Stadt", "Metropolitan area.", Some(4_400.0)),
    ("district", "District", "Stadtbezirk", "Neighbourhood streets.", Some(6_400.0)),
    ("street", "Street", "Straße", "Block-level detail.", Some(7_200.0)),
    ("building", "Building", "Gebäude", "Maximum map fidelity.", None),
];

/// 🔭️ Raster tile z per band, one entry per [`GIS_MAP_LODS`] band. It once carried a ninth, unreachable `18`, which is what led the oracle fixture to record a nonexistent band index 8 for `spanDeg = 0`.
const GIS_MAP_LOD_TILE_Z: [u32; 8] = [0, 1, 2, 3, 4, 5, 7, 10];

/// 🌐️ Upper visible longitude span (degrees) per band; a coarser band when the span exceeds it.
const GIS_MAP_LOD_MAX_SPAN_DEG: [f64; 8] = [100.0, 35.0, 12.0, 4.0, 1.2, 0.35, 0.1, 0.0];

/// 🎯️ Representative viewport longitude span (degrees) of a pinned band.
const GIS_MAP_LOD_REPRESENTATIVE_SPAN_DEG: [f64; 8] = [180.0, 50.0, 20.0, 8.0, 2.0, 0.6, 0.2, 0.05];

/// 🧱️ OSM raster pyramid ceiling for automatic viewport picking.
const GIS_MAP_RASTER_TILE_Z_MAX: u32 = 19;

/// 🧊️ OpenFreeMap planet vector tiles (OpenMapTiles schema, OSM) — max generated zoom.
const GIS_MAP_VECTOR_TILE_Z_MAX: u32 = 14;

/// 🧷️ World and continent: automatic raster tiles stay at the band's fixed coarse z, vector tiles follow the span cap alone.
const GIS_MAP_COARSE_BAND_COUNT: usize = 2;

/// 🏛️ Lowest administrative level a boundary paints at.
const GIS_MAP_BOUNDARY_ADMIN_MIN: u64 = 2;
// #endregion 🔖️MapLod

// #region 🔖️Layers
/// 🎚️ The GIS layer toggle keys in chrome order; the editor's layer stack (`GIS_MAP_LAYER_IDS`) names and decorates exactly these.
pub const GIS_MAP_LAYER_KEYS: [&str; 11] = ["raster", "water", "land", "roads", "buildings", "borders", "labels", "positions", "positionLabels", "routes", "regions"];

/// 📍️ Overlay layer id of the document's positions.
pub const GIS_MAP_OVERLAY_POSITIONS: &str = "positions";

/// 🛤️ Overlay layer id of the document's routes.
pub const GIS_MAP_OVERLAY_ROUTES: &str = "routes";

/// 🗾️ Overlay layer id of the document's regions.
pub const GIS_MAP_OVERLAY_REGIONS: &str = "regions";

/// 🪜️ Pick and selection granularity of a position.
pub const GIS_MAP_POSITION_GRANULARITY: &str = "position";

/// 🪜️ Pick and selection granularity of a route.
pub const GIS_MAP_ROUTE_GRANULARITY: &str = "route";

/// 🪜️ Pick and selection granularity of a region.
pub const GIS_MAP_REGION_GRANULARITY: &str = "region";

/// 🖊️ Default route width (screen px at weight 1.0) and region outline width.
const GIS_MAP_ROUTE_WIDTH: f64 = 2.0;

/// ⭕️ Position marker radius (screen px at weight 1.0).
const GIS_MAP_POSITION_RADIUS: f64 = 8.0;

/// 🔘️ Position marker outline width (screen px at weight 1.0).
const GIS_MAP_POSITION_STROKE: f64 = 2.0;

/// 🏷️ Gap between a position marker and its caption (screen px).
const GIS_MAP_POSITION_LABEL_OFFSET: f64 = 6.0;

/// 🎯️ Position pick radius (screen px).
const GIS_MAP_POSITION_HIT_RADIUS: f64 = 14.0;

/// 🧭️ Every GIS layer toggle with the paint targets it switches and weights.
fn gis_map_layer_toggles() -> Vec<MapLayerToggle> {
    let roles = |roles: &[MapLayerRole]| -> Vec<MapLayerTarget> { roles.iter().map(|role| MapLayerTarget::Role(*role)).collect() };
    let targets: [Vec<MapLayerTarget>; 11] = [
        vec![MapLayerTarget::Raster],
        roles(&[MapLayerRole::WaterArea, MapLayerRole::Waterway, MapLayerRole::Coastline]),
        roles(&[MapLayerRole::LandCover, MapLayerRole::GreenArea, MapLayerRole::AdminArea]),
        roles(&[MapLayerRole::Road]),
        roles(&[MapLayerRole::Building]),
        roles(&[MapLayerRole::Boundary]),
        roles(&[MapLayerRole::RoadLabel, MapLayerRole::PointLabel, MapLayerRole::PlaceLabel]),
        vec![MapLayerTarget::Overlay(GIS_MAP_OVERLAY_POSITIONS.into())],
        vec![MapLayerTarget::OverlayLabels(GIS_MAP_OVERLAY_POSITIONS.into())],
        vec![MapLayerTarget::Overlay(GIS_MAP_OVERLAY_ROUTES.into())],
        vec![MapLayerTarget::Overlay(GIS_MAP_OVERLAY_REGIONS.into())],
    ];
    GIS_MAP_LAYER_KEYS.iter().zip(targets).map(|(key, targets)| MapLayerToggle { key: (*key).into(), targets }).collect()
}

/// 🗺️ The document's feature collections as overlay layers, drawn regions, routes, positions (topmost); every layer is pickable, a `donor` position fills with the route colour.
fn gis_map_overlay_layers() -> Vec<MapOverlayLayer> {
    let layer = |id: &str, geometry: MapOverlayGeometry, granularity: Option<&str>, fill: MapPaletteSlot, stroke: MapPaletteSlot| MapOverlayLayer {
        id: id.into(),
        geometry,
        granularity: granularity.map(str::to_string),
        hit_radius_px: GIS_MAP_POSITION_HIT_RADIUS,
        line_width: GIS_MAP_ROUTE_WIDTH,
        point_radius: GIS_MAP_POSITION_RADIUS,
        point_stroke: GIS_MAP_POSITION_STROKE,
        label_offset_px: GIS_MAP_POSITION_LABEL_OFFSET,
        fill,
        stroke,
        style_fills: Vec::new(),
        cluster: true,
    };
    let regions = layer(GIS_MAP_OVERLAY_REGIONS, MapOverlayGeometry::Area, Some(GIS_MAP_REGION_GRANULARITY), MapPaletteSlot::RegionFill, MapPaletteSlot::RegionStroke);
    let routes = MapOverlayLayer { hit_radius_px: GIS_MAP_ROUTE_WIDTH * 4.0 + 6.0, ..layer(GIS_MAP_OVERLAY_ROUTES, MapOverlayGeometry::Line, Some(GIS_MAP_ROUTE_GRANULARITY), MapPaletteSlot::RouteStroke, MapPaletteSlot::RouteStroke) };
    let positions = MapOverlayLayer {
        style_fills: vec![MapOverlayStyleFill { style: "donor".into(), fill: MapPaletteSlot::RouteStroke }],
        ..layer(GIS_MAP_OVERLAY_POSITIONS, MapOverlayGeometry::Point, Some(GIS_MAP_POSITION_GRANULARITY), MapPaletteSlot::PositionFill, MapPaletteSlot::PositionStroke)
    };
    vec![regions, routes, positions]
}

/// 🌈️ The window's vector styles: `colored` (default), `figureGround` and its inverse.
fn gis_map_style_presets() -> Vec<MapStylePreset> {
    let preset = |id: &str, technique: MapPaintTechnique, ink: MapPaletteSlot, paper: MapPaletteSlot, label_fill: MapPaletteSlot, label_halo: MapPaletteSlot| MapStylePreset { id: id.into(), technique, ink, paper, label_fill, label_halo };
    vec![
        preset("colored", MapPaintTechnique::Colored, MapPaletteSlot::LabelFill, MapPaletteSlot::SurfaceClear, MapPaletteSlot::LabelFill, MapPaletteSlot::LabelHalo),
        preset("figureGround", MapPaintTechnique::FigureGround, MapPaletteSlot::LabelFill, MapPaletteSlot::SurfaceClear, MapPaletteSlot::LabelFill, MapPaletteSlot::SurfaceClear),
        preset("invertedFigure", MapPaintTechnique::FigureGround, MapPaletteSlot::SurfaceClear, MapPaletteSlot::LabelFill, MapPaletteSlot::SurfaceClear, MapPaletteSlot::LabelFill),
    ]
}
// #endregion 🔖️Layers

// #region 🔖️Descriptor
/// 📋️ The complete GIS policy descriptor: bands, tile pyramid and the OpenMapTiles cartography of [`vector_style`].
pub fn gis_map_policy_descriptor() -> MapPolicyDescriptor {
    MapPolicyDescriptor {
        id: GIS_MAP_POLICY_ID.into(),
        bands: (0..GIS_MAP_LODS.len()).map(gis_map_band).collect(),
        coarse_band_count: GIS_MAP_COARSE_BAND_COUNT,
        raster_tile_z_max: GIS_MAP_RASTER_TILE_Z_MAX,
        vector_tile_z_max: GIS_MAP_VECTOR_TILE_Z_MAX,
        vector_zoom_steps: vector_style::gis_map_vector_zoom_steps(),
        boundary_admin_min: GIS_MAP_BOUNDARY_ADMIN_MIN,
        layers: vector_style::gis_map_source_layers(),
        default_draw_rank: vector_style::GIS_MAP_DEFAULT_DRAW_RANK,
        feature_keys: vector_style::gis_map_feature_keys(),
        ice_classes: vec!["ice".into()],
        road_spans: vector_style::gis_map_road_spans(),
        road_widths: vector_style::gis_map_road_widths(),
        boundary_widths: vector_style::gis_map_boundary_widths(),
        coastline_width: vector_style::gis_map_coastline_width(),
        line_scale: vector_style::gis_map_line_scale(),
        labels: vector_style::gis_map_label_rules(),
        layer_toggles: gis_map_layer_toggles(),
        overlays: gis_map_overlay_layers(),
        style_presets: gis_map_style_presets(),
    }
}

fn gis_map_band(index: usize) -> MapLodBand {
    let (id, name, _, description, max_zoom) = GIS_MAP_LODS[index];
    let (buildings_max_span_deg, buildings_min_tile_z) = vector_style::gis_map_band_buildings(index);
    MapLodBand {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        max_zoom,
        max_span_deg: GIS_MAP_LOD_MAX_SPAN_DEG[index],
        raster_tile_z: GIS_MAP_LOD_TILE_Z[index],
        representative_span_deg: GIS_MAP_LOD_REPRESENTATIVE_SPAN_DEG[index],
        label_px: vector_style::gis_map_band_label_px(index),
        gates: vector_style::gis_map_band_gates(index),
        buildings_max_span_deg,
        buildings_min_tile_z,
        road_spans: vector_style::gis_map_band_road_spans(index),
        road_stroke_scale: vector_style::gis_map_band_road_stroke_scale(index),
        water_area_classes: vector_style::gis_map_band_water_area_classes(index),
        waterways: vector_style::gis_map_band_waterways(index),
        admin_area_holes: vector_style::gis_map_band_admin_area_holes(index),
        land_wash: vector_style::gis_map_band_land_wash(index),
        land_cover_over_admin_areas: vector_style::gis_map_band_land_cover_over_admin_areas(index),
    }
}
// #endregion 🔖️Descriptor

// #region 🔖️Extension
/// 🌍️ The GIS policy, built once.
pub fn gis_map_policy() -> &'static DescribedMapPolicy {
    static POLICY: OnceLock<DescribedMapPolicy> = OnceLock::new();
    POLICY.get_or_init(|| DescribedMapPolicy::new(gis_map_policy_descriptor()))
}

/// 🧩️ Web Mercator map extension rendering by [`gis_map_policy`].
#[derive(Clone, Copy, Debug, Default)]
pub struct GisMapExtension;

impl CanvasExtension for GisMapExtension {
    fn extension_id(&self) -> &str {
        GIS_MAP_POLICY_ID
    }
}

impl MapExtension for GisMapExtension {
    fn map_crs(&self) -> &str {
        "EPSG:3857"
    }

    fn policy(&self) -> &dyn MapPolicy {
        gis_map_policy()
    }
}

/// 🔌️ The extension a GIS `MapHost` is built with.
pub fn gis_map_extension() -> Arc<dyn MapExtension> {
    Arc::new(GisMapExtension)
}
// #endregion 🔖️Extension

// #region 🔖️JsonSurfaces
/// 🏷️ Id, English and German name of every band, coarse to fine.
pub fn gis_map_lod_names() -> [(&'static str, &'static str, &'static str); 8] {
    GIS_MAP_LODS.map(|(id, english, german, _, _)| (id, english, german))
}

/// 📊️ JSON rows of the GIS bands for the LOD select and the palette arg schema.
pub fn gis_map_lod_scale_json() -> String {
    map_lod_scale_json(gis_map_policy())
}

/// 🎚️ JSON array of the layer ids with weight sliders at a GIS band and tile render mode.
pub fn gis_map_layer_weight_slider_ids_json(lod_id: &str, render_mode: &str) -> String {
    map_layer_weight_slider_ids_json(gis_map_policy(), lod_id, render_mode)
}

/// 🎨️ Whether `text` is a feature colour: `#rrggbb`.
pub fn gis_map_is_style_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

/// 🏷️ The optional caption and drawing style of a payload: `label` (`label` when not blank, else `name`, trimmed), `color`
/// (`#rrggbb`), `width` (from `stroke_width`, above 0) and `opacity` (0 to 1). Values outside these forms are left out.
fn gis_map_style_entries(payload: &DslValue) -> Vec<(String, DslValue)> {
    let text = |key: &str| payload.get(key).and_then(DslValue::as_str);
    let number = |key: &str| payload.get(key).and_then(DslValue::as_f64).filter(|number| number.is_finite());
    let entries = [
        ("label", ["label", "name"].into_iter().filter_map(text).map(str::trim).find(|caption| !caption.is_empty()).map(|caption| caption.to_value())),
        ("color", text("color").filter(|color| gis_map_is_style_color(color)).map(|color| color.to_value())),
        ("width", number("stroke_width").filter(|width| *width > 0.0).map(|width| width.to_value())),
        ("opacity", number("opacity").filter(|opacity| (0.0..=1.0).contains(opacity)).map(|opacity| opacity.to_value())),
    ];
    entries.into_iter().filter_map(|(key, value)| Some((key.to_owned(), value?))).collect()
}

/// 📍️ One position payload (`id`, `lon`, `lat`, `name`/`label`, `kind`, `icon`, `source_url`, style keys) as a point overlay feature; `kind` becomes the style key.
fn gis_map_position_feature(payload: &DslValue) -> Option<DslValue> {
    let text = |key: &str| payload.get(key).and_then(DslValue::as_str);
    let mut feature = vec![("id".to_owned(), text("id")?.to_value()), ("coordinates".to_owned(), DslValue::Array(vec![DslValue::Array(vec![payload.get("lon")?.as_f64()?.to_value(), payload.get("lat")?.as_f64()?.to_value()])]))];
    let optional = [("style", text("kind")), ("icon", text("icon")), ("link", text("source_url").or(text("sourceUrl")))];
    feature.extend(gis_map_style_entries(payload));
    feature.extend(optional.into_iter().filter_map(|(key, value)| Some((key.to_owned(), value?.to_value()))));
    Some(DslValue::Object(feature))
}

/// 🧮️ A `[[lon, lat], …]` payload array as overlay coordinates, or `None` when any entry is not a number pair.
fn gis_map_coordinates(value: Option<&DslValue>) -> Option<DslValue> {
    let rows: Option<Vec<DslValue>> = value?.as_array()?.iter().map(|row| {
        let pair = row.as_array()?;
        Some(DslValue::Array(vec![pair.first()?.as_f64()?.to_value(), pair.get(1)?.as_f64()?.to_value()]))
    }).collect();
    rows.map(DslValue::Array)
}

/// 🛤️ One route payload (`id`, `points`, style keys) as a line overlay feature.
fn gis_map_route_feature(payload: &DslValue) -> Option<DslValue> {
    let mut feature = vec![("id".to_owned(), payload.get("id")?.as_str()?.to_value()), ("coordinates".to_owned(), gis_map_coordinates(payload.get("points"))?)];
    feature.extend(gis_map_style_entries(payload));
    Some(DslValue::Object(feature))
}

/// ⭕️ A stored ring as overlay coordinates without a repeated closing vertex; `None` when any entry is not a number pair.
fn gis_map_ring(value: Option<&DslValue>) -> Option<Vec<DslValue>> {
    let DslValue::Array(mut rows) = gis_map_coordinates(value)? else { return None };
    if rows.len() > 1 && rows.first() == rows.last() {
        rows.pop();
    }
    Some(rows)
}

/// 🗾️ One region payload (`id`, `ring` or `points`, `holes`, style keys) as an area overlay feature whose rings are open. Every
/// stored hole keeps its place in `holes`, an unreadable one as an empty ring, so that `editVertex` can address it.
fn gis_map_region_feature(payload: &DslValue) -> Option<DslValue> {
    let coordinates = gis_map_ring(payload.get("ring").or_else(|| payload.get("points")))?;
    let mut feature = vec![("id".to_owned(), payload.get("id")?.as_str()?.to_value()), ("coordinates".to_owned(), DslValue::Array(coordinates))];
    if let Some(holes) = payload.get("holes").and_then(DslValue::as_array).filter(|holes| !holes.is_empty()) {
        feature.push(("holes".to_owned(), DslValue::Array(holes.iter().map(|hole| DslValue::Array(gis_map_ring(Some(hole)).unwrap_or_default())).collect())));
    }
    feature.extend(gis_map_style_entries(payload));
    Some(DslValue::Object(feature))
}

/// 🗺️ The document's positions, routes and regions as the `overlays` member of a map descriptor; a malformed payload is skipped.
pub fn gis_map_overlays_value(document: &GisMapSnapshot) -> DslValue {
    let features = |collection: &[MapFeature], convert: fn(&DslValue) -> Option<DslValue>| DslValue::Array(collection.iter().filter_map(|feature| convert(&feature.data)).collect());
    DslValue::Object(vec![
        (GIS_MAP_OVERLAY_POSITIONS.to_owned(), features(&document.positions, gis_map_position_feature)),
        (GIS_MAP_OVERLAY_ROUTES.to_owned(), features(&document.routes, gis_map_route_feature)),
        (GIS_MAP_OVERLAY_REGIONS.to_owned(), features(&document.regions, gis_map_region_feature)),
    ])
}

/// 🔭️ The closest zoom a framing uses, about 0.07° of longitude (5 km at 50° north) across 800 px.
pub const GIS_MAP_FRAMED_ZOOM_MAX: f64 = 2_000_000.0;

/// 📦️ The centre and span (camera space: `y = -world.y`) of the box around every `[lon, lat]`, `None` without points.
pub fn gis_map_camera_box(points: &[[f64; 2]]) -> Option<([f64; 2], [f64; 2])> {
    let mut world = points.iter().map(|[lon, lat]| lonlat_to_world(*lon, *lat)).map(|point| [point.x, -point.y]);
    let first = world.next()?;
    let (min, max) = world.fold((first, first), |(min, max), [x, y]| ([min[0].min(x), min[1].min(y)], [max[0].max(x), max[1].max(y)]));
    Some(([(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5], [max[0] - min[0], max[1] - min[1]]))
}

/// ↕️ Every overlay layer id bottom to top: the known ids of `order` first, then the rest in the policy's declared order.
pub fn gis_map_layer_order(order: &[String]) -> Vec<String> {
    let declared: Vec<&str> = gis_map_policy().descriptor().overlays.iter().map(|layer| layer.id.as_str()).collect();
    let mut result: Vec<String> = Vec::with_capacity(declared.len());
    for id in order.iter().map(String::as_str).filter(|id| declared.contains(id)).chain(declared.iter().copied()) {
        if !result.iter().any(|known| known == id) {
            result.push(id.to_owned());
        }
    }
    result
}

/// 🔀️ The stored order after moving `layer_id` one `"up"` (towards the top) or `"down"` past the nearest layer `shown` admits;
/// the declared order is stored as empty. `None` when nothing moves.
pub fn gis_map_moved_layer_order(order: &[String], layer_id: &str, direction: &str, shown: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let mut next = gis_map_layer_order(order);
    let from = next.iter().position(|id| id == layer_id)?;
    let to = match direction {
        "up" => (from + 1..next.len()).find(|index| shown(&next[*index]))?,
        "down" => (0..from).rev().find(|index| shown(&next[*index]))?,
        _ => return None,
    };
    let moved = next.remove(from);
    next.insert(to, moved);
    Some(if next == gis_map_layer_order(&[]) { Vec::new() } else { next })
}

/// 📨️ The scene map descriptor: the document's overlays plus the GIS policy under `policy`, which every tiled-map host installs on sync.
/// The policy lists the overlay layers in `order` ([`gis_map_layer_order`]), and `reorderLayers` offers the host's legend the `moveLayer` command.
/// `classes` explains the features' own colours where [`gis_map_class_legend`] can.
pub fn gis_map_scene_descriptor_json(document: &GisMapSnapshot, order: &[String]) -> String {
    static POLICY: OnceLock<String> = OnceLock::new();
    let declared = POLICY.get_or_init(|| map_policy_descriptor_json(gis_map_policy()));
    let ordered = (!order.is_empty()).then(|| {
        let order = gis_map_layer_order(order);
        let mut descriptor = gis_map_policy_descriptor();
        descriptor.overlays.sort_by_key(|layer| order.iter().position(|id| *id == layer.id));
        map_policy_descriptor_json(&DescribedMapPolicy::new(descriptor))
    });
    let policy = ordered.as_deref().unwrap_or(declared);
    let classes = gis_map_class_legend(document).map_or_else(String::new, |legend| format!(",\"classes\":{}", semio_framework_pack_json::to_json_string(&legend)));
    format!("{{\"overlays\":{},\"policy\":{policy},\"reorderLayers\":true{classes}}}", semio_framework_pack_json::to_json_string(&gis_map_overlays_value(document)))
}

/// ✏️ [`gis_map_scene_descriptor_json`] of an editing map: the same descriptor plus the `editing` member naming the active map tool and whether vertices snap.
pub fn gis_map_editing_descriptor_json(document: &GisMapSnapshot, tool: &str, order: &[String], snap: bool) -> String {
    let mut descriptor = gis_map_scene_descriptor_json(document, order);
    descriptor.pop();
    let editing = DslValue::Object(vec![("tool".to_owned(), tool.to_value()), ("snap".to_owned(), DslValue::Bool(snap))]);
    format!("{descriptor},\"editing\":{}}}", semio_framework_pack_json::to_json_string(&editing))
}

// #endregion 🔖️JsonSurfaces
// #endregion 🔖️GisMapPolicy

// #region 🔖️Tests
// #endregion 🔖️Tests
