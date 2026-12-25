//! 📜️ GIS terrain artifact — textual document grammar surface + laws (constitutional: dsl).

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::GisTerrainSnapshot;

/// 🏔️ The bundled "reuse terrain" example document, handcrafted in the `.gisterrain` DSL.
pub const REUSE_TERRAIN_EXAMPLE_TEXT: &str = include_str!("../../../🖼️assets/🎬️demo/🗣️.dsl.semio");

/// 🔍️ Parses `.gisterrain` DSL text into a `GisTerrainSnapshot`.
pub fn parse_dsl(text: &str) -> Result<GisTerrainSnapshot, semio_framework_diagnostic::TextError> {
    <GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)
}

/// 🖨️ Prints a `GisTerrainSnapshot` back to `.gisterrain` DSL text.
pub fn print_dsl(document: &GisTerrainSnapshot) -> String {
    pack::snapshot::ArtifactDsl::print_dsl(document)
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse`/`print` speak, named as the schema names the export.
pub type GisTerrainSnapshotText = String;
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod pack_codec {
use crate::standards::v1::subsets::any::schema::snapshot::GisTerrainSnapshot;
use crate::standards::v1::subsets::any::io::binary::snapshot::owned_pack::*;
impl pack::snapshot::ArtifactDsl for GisTerrainSnapshot{
 const EXTENSION:&'static str="gisterrain";
 fn envelope_id()->&'static str{"gis.gisterrain"}
 fn print_dsl(&self)->String{let body=semio_framework_dsl_record::print(&Terrain::from_snapshot(self).__dsl_to_record(),&Terrain::__dsl_spec(),semio_framework_dsl_record::JoinMode::Document);let envelope=store::semio_format::SemioEnvelope::from_envelope_id(Self::envelope_id(),store::semio_format::Component::Dsl,1).expect("terrain envelope");store::semio_format::wrap_text(&envelope,&body)}
 fn parse_dsl(text:&str)->Result<Self,semio_framework_diagnostic::TextError>{let(envelope,body)=store::semio_format::split_text_preamble(text).map_err(|e|semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))?;if !envelope.matches_identity(Self::envelope_id(),store::semio_format::Component::Dsl,1){return Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "terrain native text identity differs", semio_framework_diagnostic::TextSpan::at(1, 1)))}let record=semio_framework_dsl_record::parse_exact(body,&Terrain::__dsl_spec(),&semio_framework_dsl_record::ParseOptions{limits:semio_framework_diagnostic::Limits::default(),mode:semio_framework_dsl_record::SourceMode::Document})?;let snapshot=Terrain::__dsl_from_record(&record)?.into_snapshot().map_err(|error|semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))?;if let Some(map)=&snapshot.imported_map{map.validate().map_err(|message| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message, semio_framework_diagnostic::TextSpan::at(1, 1)))?;}Ok(snapshot)}
}
}

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::snapshot::*;
use crate::{gis_terrain_mesh_child_handle, gis_terrain_mesh_content_key};
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_s_artifact_stdio_semio_base::io::text::codec::split_top_level;
use semio_s_artifact_stdio_semio_base::io::text::codec::strip_brackets;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;










}
#[cfg(test)] pub use snapshot_codec::*;

#[allow(unused_imports)]
mod snapshot_wire_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::snapshot::*;
use crate::{gis_terrain_mesh_child_handle, gis_terrain_mesh_content_key};
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_s_artifact_stdio_semio_base::io::text::codec::split_top_level;
use semio_s_artifact_stdio_semio_base::io::text::codec::strip_brackets;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

pub fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) {
        return Err(format!("odd hex length: {s:?}"));
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string())).collect()
}

pub fn enc_str(s: &str) -> String {
    hex_encode(s.as_bytes())
}

pub fn dec_str(s: &str) -> Result<String, String> {
    String::from_utf8(hex_decode(s)?).map_err(|e| e.to_string())
}

pub fn enc_ref(r: &semio_framework_artifact_reference::ArtifactRef) -> String {
use semio_framework_artifact_reference::io::text::artifact_reference::{ArtifactReferenceText as _};

    enc_str(&r.to_uri())
}

pub fn dec_ref(s: &str) -> Result<semio_framework_artifact_reference::ArtifactRef, String> {
use semio_framework_artifact_reference::io::text::artifact_reference::{ArtifactReferenceText as _};

    semio_framework_artifact_reference::ArtifactRef::parse_uri(&dec_str(s)?)
}

/// 🪪️ `[<hex child_id>,<hex target-uri>]` — the two-string handle, real and complete, never content.
pub fn enc_child<S>(c: &store::os_store::artifact_child::ArtifactChild<S>) -> String {
    format!("[{},{}]", enc_str(&c.child_id), enc_ref(&c.target))
}

pub fn dec_child<S>(s: &str) -> Result<store::os_store::artifact_child::ArtifactChild<S>, String> {
    let parts = split_top_level(strip_brackets(s)?, ',');
    let [child_id, target] = parts.as_slice() else { return Err(format!("child handle: expected 2 fields, got {}", parts.len())) };
    Ok(store::os_store::artifact_child::ArtifactChild::new(dec_str(child_id)?, dec_ref(target)?))
}

pub fn enc_child_opt<S>(c: &Option<store::os_store::artifact_child::ArtifactChild<S>>) -> String {
    match c {
        Some(c) => enc_child(c),
        None => "[]".to_string(),
    }
}

pub fn dec_child_opt<S>(s: &str) -> Result<Option<store::os_store::artifact_child::ArtifactChild<S>>, String> {
    if s == "[]" {
        return Ok(None);
    }
    Ok(Some(dec_child(s)?))
}

/// 🔁️ One JSON report of carrying `dsl_text` through this subset's own codecs, for a
/// language-neutral test adapter. Same reachability wall as `gis_terrain_mutation_report_json`:
/// `pack::snapshot::ArtifactDsl`/`pack::snapshot::ArtifactPack` and their error types are unnameable outside this
/// crate, so the identity law's evidence has to be produced here and handed over as text.
///
/// `canonicalText` is `print_dsl` of the parsed document and `canonicalTextAgain` is `print_dsl` of
/// re-parsing that — [`pack::snapshot::ArtifactDsl`]'s own documented LAW is that canonical output is a
/// `parse_dsl` fixpoint (hand-written text may normalize on the way in), so the two must be
/// byte-identical while neither is required to equal the committed file. `packDecoded` comes back
/// through a SEPARATE binary codec, so agreeing on one snapshot cannot be achieved by carrying text
/// bytes across.
pub fn gis_terrain_identity_report_json(dsl_text: &str) -> Result<String, String> {
    let parsed = <GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(dsl_text).map_err(|error| error.to_string())?;
    let canonical = <GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&parsed);
    let reparsed = <GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&canonical).map_err(|error| error.to_string())?;
    let canonical_again = <GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&reparsed);
    let packed = <GisTerrainSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&reparsed);
    let unpacked = <GisTerrainSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&packed).map_err(|error| error.to_string())?;
    let report = semio_framework_pack_json::object([
        ("parsed".to_string(), semio_framework_pack_json::from_dsl_value(&parsed.to_value())),
        ("reparsed".to_string(), semio_framework_pack_json::from_dsl_value(&reparsed.to_value())),
        ("packDecoded".to_string(), semio_framework_pack_json::from_dsl_value(&unpacked.to_value())),
        ("canonicalText".to_string(), semio_framework_pack_json::Value::from(canonical.as_str())),
        ("canonicalTextAgain".to_string(), semio_framework_pack_json::Value::from(canonical_again.as_str())),
    ]);
    Ok(semio_framework_pack_json::to_string(&report))
}
}
pub use snapshot_wire_codec::*;

#[allow(unused_imports)]
mod snapshot_wire2_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::imported_map;
use crate::standards::v1::subsets::any::io::text::snapshot::REUSE_TERRAIN_EXAMPLE_TEXT;
use crate::GisTerrainSnapshot;
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_surface::terrain::projection;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use imported_map::{ImportedMap,ImportedProperty};

/// 🧭️ Relocated from the artifact's `⚙️engine` (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): pure document helpers over
/// `GisTerrainSnapshot`, no app-state dependency — an artifact must never depend on an app.
pub fn empty_gis_terrain_snapshot() -> GisTerrainSnapshot {
    GisTerrainSnapshot { exaggeration: 1.0, ..GisTerrainSnapshot::default() }
}

/// 🗺️ Creates the example document from the shared Liège elevation and overlay assets.
pub fn default_terrain_document() -> GisTerrainSnapshot {
    let mut document = <GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(REUSE_TERRAIN_EXAMPLE_TEXT)
        .expect("bundled terrain document settings");
    let grid = crate::schema::imported_map::bundled_terrain_grid();
    document.elevation_source = Some(crate::schema::snapshot::ElevationSource { bounds: grid.bounds, rows_millimetres: grid.rows_millimetres.clone(), missing_samples: grid.missing_samples.clone() });
    document.imported_map = Some(super::bundled_terrain_scenery().clone());
    document
}

/// ⛰️ Assembles an authored example from its DSL settings, elevation grid and overlay assets.
pub fn authored_terrain_document(settings: &str, elevation: &str, scenery: &str) -> Result<GisTerrainSnapshot, String> {
    let mut document = <GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(settings).map_err(|error| format!("{error:?}"))?;
    let grid: semio_framework_surface::terrain::TerrainElevationGrid = semio_framework_pack_json::from_json_str(elevation, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    document.elevation_source = Some(crate::schema::snapshot::ElevationSource { bounds: grid.bounds, rows_millimetres: grid.rows_millimetres, missing_samples: grid.missing_samples });
    document.imported_map = Some(ImportedMap::from_json(scenery)?);
    Ok(document)
}

/// 🏗️ Builds the terrain source and feature payload shared by the editor and viewer.
pub fn build_terrain_scene_json(document: &GisTerrainSnapshot, descriptor: &TerrainDescriptorJson, display: &crate::schema::terrain_descriptor::display::TerrainDisplaySettings) -> Option<String> {
    let grid = crate::schema::imported_map::gis_terrain_elevation_grid(document).ok()?;
    let bundled = crate::schema::imported_map::is_bundled_terrain_grid(&grid);
    Some(crate::schema::terrain_descriptor::scene::terrain_scene_json(descriptor, &grid, bundled, display))
}

#[derive(ToValue)]
#[value(rename_all = "camelCase")]
struct TerrainCameraJson {
    position: [f64; 3],
    target: [f64; 3],
    up: [f64; 3],
    fov: f64,
    terrain_frame: [f64; 3],
}

/// 📐️ Identifies the geographic center and horizontal radius of a terrain camera's frame.
pub fn terrain_camera_frame(descriptor: &TerrainDescriptorJson) -> [f64; 3] {
    let origin = &descriptor.project_origin;
    let radius = descriptor.overlays.coordinates().map(|[lon, lat]| {
        let (x, y) = projection::lonlat_to_local_meters(lon, lat, origin.lon, origin.lat);
        x.hypot(y)
    }).fold(0.0, f64::max);
    [origin.lon, origin.lat, radius]
}

/// 🎥️ Builds a world camera around the source's geographic extent.
pub fn build_terrain_camera_json(descriptor: &TerrainDescriptorJson) -> String {
    let terrain_frame = terrain_camera_frame(descriptor);
    let elevation = descriptor.overlays.positions.iter().filter_map(|position| position.elevation)
        .fold(200.0, f64::max) * descriptor.exaggeration;
    terrain_camera_json(terrain_frame, (terrain_frame[2] * FRAMING_DISTANCE_PER_RADIUS).max(1_000.0), elevation)
}

/// 📍️ Identifies the live artifact frame by its source extent when one is authored.
pub fn artifact_terrain_camera_frame(document: &GisTerrainSnapshot, descriptor: &TerrainDescriptorJson) -> [f64; 3] {
    let Some(source) = document.elevation_source.as_ref().filter(|source| source.is_valid()) else {
        return terrain_camera_frame(descriptor);
    };
    let [west, south, _, _] = source.bounds;
    let origin = &descriptor.project_origin;
    let (x, y) = projection::lonlat_to_local_meters(west, south, origin.lon, origin.lat);
    [origin.lon, origin.lat, x.hypot(y)]
}

/// 🛰️ Frames an authored grid at its real extent and approximate center elevation.
pub fn build_artifact_terrain_camera_json(document: &GisTerrainSnapshot, descriptor: &TerrainDescriptorJson) -> String {
    let Some(source) = document.elevation_source.as_ref().filter(|source| source.is_valid()) else {
        return build_terrain_camera_json(descriptor);
    };
    let frame = artifact_terrain_camera_frame(document, descriptor);
    let rows = &source.rows_millimetres;
    let width = rows[0].len();
    let height = rows.len();
    let west = (width - 1) / 2;
    let east = width / 2;
    let south = (height - 1) / 2;
    let north = height / 2;
    let centre_millimetres = if let Some(mask) = source.missing_samples.as_deref() {
        use semio_framework_surface::terrain::TerrainGridTopology;
        let topology = TerrainGridTopology::new([width as u32, height as u32], Some(mask));
        let center = [(width - 1) as f64 / 2.0, (height - 1) as f64 / 2.0];
        let sample_height = |vertex| {
            let [column, row] = topology.sample(vertex);
            f64::from(rows[row as usize][column as usize])
        };
        if let Some(face) = topology.face_at(center) {
            face.vertices.into_iter().zip(face.weights(center)).map(|(vertex, weight)| sample_height(vertex) * weight).sum()
        } else {
            let distance = |vertex: u32| {
                (f64::from(vertex % width as u32) - center[0]).powi(2)
                    + (f64::from(vertex / width as u32) - center[1]).powi(2)
            };
            topology.faces().flat_map(|face| face.vertices)
                .min_by(|&a, &b| distance(a).total_cmp(&distance(b)).then_with(|| a.cmp(&b)))
                .map_or_else(|| {
                    1000.0 * descriptor.overlays.positions.iter().filter_map(|position| position.elevation).fold(200.0, f64::max)
                }, sample_height)
        }
    } else {
        [rows[south][west], rows[south][east], rows[north][west], rows[north][east]].into_iter().map(f64::from).sum::<f64>() / 4.0
    };
    let center_elevation = centre_millimetres / 1000.0 * descriptor.exaggeration;
    terrain_camera_json(frame, (frame[2] * FRAMING_DISTANCE_PER_RADIUS).max(10.0), center_elevation)
}

/// 🔁️ The fit request a saved camera carries; each one makes the next framed camera differ from the last.
fn terrain_camera_fit(camera_json: &str) -> Option<u64> {
    semio_framework_pack_json::parse(camera_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?.get("fit")?.as_u64()
}

/// 🔭️ The saved camera that asks for a fresh framing in place of `saved`.
pub fn refit_terrain_camera_json(saved: &str) -> String {
    format!("{{\"fit\":{}}}", terrain_camera_fit(saved).map_or(1, |fit| fit.wrapping_add(1)))
}

fn framed_for_fit(framed: String, fit: Option<u64>) -> String {
    let Some(fit) = fit else { return framed };
    let Ok(mut camera) = semio_framework_pack_json::parse(&framed, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return framed };
    let Some(fields) = camera.as_object_mut() else { return framed };
    fields.insert("fit", semio_framework_pack_json::json!(fit));
    camera.to_string()
}

/// 🧭️ Restores a window's saved camera while it still belongs to the current terrain, else frames the terrain.
pub fn restored_terrain_camera_json(saved: &str, document: &GisTerrainSnapshot, descriptor: &TerrainDescriptorJson) -> String {
    let fit = terrain_camera_fit(saved);
    let georeferenced = document.imported_map.is_some() || document.elevation_source.is_some();
    if let Ok(mut camera) = semio_framework_pack_json::parse(saved, semio_framework_pack_json::JsonMemberPolicy::Reject) {
        if let Some(fields) = camera.as_object_mut().filter(|fields| fit.is_none() || fields.contains_key("position")) {
            let frame = fields.remove("terrainFrame");
            if !georeferenced && frame.is_none() {
                return saved.to_owned();
            }
            let same_frame = frame.and_then(|value| <[f64; 3] as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&value)).ok())
                .is_some_and(|frame| frame.into_iter().zip(artifact_terrain_camera_frame(document, descriptor))
                    .all(|(actual, expected)| (actual - expected).abs() <= expected.abs().max(1.0) * 1e-12));
            if georeferenced && same_frame {
                return camera.to_string();
            }
        }
    }
    framed_for_fit(build_artifact_terrain_camera_json(document, descriptor), fit)
}

/// 🎥️ Tags a captured camera with the geographic frame it was taken in and the fit request of the camera it replaces; `None` for a camera that is not a JSON object.
pub fn framed_terrain_camera_json(camera_json: &str, document: &GisTerrainSnapshot, saved: &str) -> Option<String> {
    let fit = terrain_camera_fit(saved);
    let georeferenced = document.imported_map.is_some() || document.elevation_source.is_some();
    if !georeferenced && fit.is_none() {
        return Some(camera_json.to_owned());
    }
    let mut camera = semio_framework_pack_json::parse(camera_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let fields = camera.as_object_mut()?;
    if georeferenced {
        let frame = semio_framework_value::ToValue::to_value(&artifact_terrain_camera_frame(document, &fixture_descriptor(document)));
        fields.insert("terrainFrame", semio_framework_pack_json::from_dsl_value(&frame));
    }
    Some(framed_for_fit(camera.to_string(), fit))
}

/// 📏️ Camera height above the target per terrain radius: the terrain fills most of a 16:10 window at a 45° field of view.
const FRAMING_DISTANCE_PER_RADIUS: f64 = 1.7;
/// 🎯️ Ground shift of the target towards the camera per distance, which centres the foreshortened terrain vertically.
const FRAMING_TARGET_SHIFT: f64 = 0.0625;

fn terrain_camera_json(terrain_frame: [f64; 3], distance: f64, elevation: f64) -> String {
    let shift = distance * FRAMING_TARGET_SHIFT;
    semio_framework_pack_json::to_json_string(&TerrainCameraJson {
        position: [shift + distance * 0.65, -shift - distance * 0.65, elevation + distance],
        target: [shift, -shift, elevation],
        up: [0.0, 0.0, 1.0],
        fov: 45.0,
        terrain_frame,
    })
}
}
pub use snapshot_wire2_codec::*;

mod imported_map_json {
use crate::schema::imported_map::{ImportedMap, ImportedProperty};
use semio_framework_value::{DslValue,Number};
impl ImportedMap {
 /// 📥️ JSON boundary normalizes missing collections to empty and rejects explicit null.
 pub fn from_json(text:&str)->Result<Self,String>{let value=semio_framework_pack_json::parse(text,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e|e.to_string())?;let root=semio_framework_pack_json::to_dsl_value(&value);let DslValue::Object(members)=root else{return Err("map JSON object required".into())};let mut map=Self::default();for(name,value)in members{match name.as_str(){"positions"|"routes"|"regions"=>{let DslValue::Array(records)=value else{return Err("map collection array required".into())};match name.as_str(){"positions"=>map.positions=records,"routes"=>map.routes=records,_=>map.regions=records}},_=>map.properties.push(ImportedProperty{name,value})}}map.validate()?;Ok(map)}
 /// 📤️ Media refuses intrinsic values whose variant or exact word would be lost in JSON.
 pub fn to_json(&self)->Result<String,String>{self.validate()?;let mut pending:Vec<&DslValue>=self.positions.iter().chain(&self.routes).chain(&self.regions).chain(self.properties.iter().map(|m|&m.value)).collect();while let Some(value)=pending.pop(){match value{DslValue::Bytes(_)=>return Err("map JSON cannot represent octets".into()),DslValue::Number(Number::Float(v))if !v.is_finite()=>return Err("map JSON cannot represent nonfinite IEEE words".into()),DslValue::Number(Number::Int(v))if *v>=0=>return Err("map JSON cannot represent signed positive integer tagging".into()),DslValue::Array(items)=>pending.extend(items),DslValue::Object(members)=>{let mut names=std::collections::HashSet::new();for(name,value)in members{if !names.insert(name){return Err("map JSON cannot represent duplicate object members".into())}pending.push(value)}},_=>()}}let mut members=vec![("positions".into(),DslValue::Array(self.positions.clone())),("routes".into(),DslValue::Array(self.routes.clone())),("regions".into(),DslValue::Array(self.regions.clone()))];let mut names=std::collections::HashSet::new();for property in &self.properties{if !names.insert(&property.name){return Err("map JSON cannot represent duplicate root properties".into())}members.push((property.name.clone(),property.value.clone()));}Ok(semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&DslValue::Object(members))))}
}
}

use crate::schema::imported_map::ImportedMap;
use crate::schema::terrain_descriptor::{TerrainDescriptorJson, TerrainOverlays, TerrainProjectOrigin, overlays::map_point};

fn bundled_terrain_scenery() -> &'static ImportedMap {
    static SCENERY: std::sync::LazyLock<ImportedMap> = std::sync::LazyLock::new(|| {
        ImportedMap::from_json(include_str!("../../../🖼️assets/🎬️demo/🌍️scenery.json")).expect("handcrafted terrain scenery map")
    });
    &SCENERY
}

/// 🚪️ Projects the live document using the bundled terrain preview as its initial scenery.
pub fn fixture_descriptor(document: &GisTerrainSnapshot) -> TerrainDescriptorJson {
    parse_descriptor(document, bundled_terrain_scenery())
}

fn tiled_map_overlays(map: &ImportedMap) -> TerrainOverlays {
    TerrainOverlays::from_tiled_map_features(&map.positions, &map.routes, &map.regions)
}

/// 🗺️ Supplies the imported map and its own terrain extent when there is renderable geometry.
pub fn parse_descriptor(document: &GisTerrainSnapshot, scenery: &ImportedMap) -> TerrainDescriptorJson {
    if let Some(source) = document.elevation_source.as_ref().filter(|source| source.is_valid()) {
        let project_origin = crate::schema::imported_map::terrain_grid_origin(source.bounds);
        let overlays = document.imported_map.as_ref().map(|map| TerrainOverlays::from_map_features(&map.positions, &map.routes, &map.regions)).unwrap_or_default();
        return TerrainDescriptorJson { schema: crate::GIS_3D_TERRAIN_SCHEMA.into(), project_origin, overlays, exaggeration: document.exaggeration };
    }
    let scenery_overlays = tiled_map_overlays(scenery);
    let scenery_origin = scenery.properties.iter().find(|member| member.name == "projectOrigin")
        .and_then(|member| map_point(&member.value))
        .map(|[lon, lat]| TerrainProjectOrigin { lon, lat })
        .or_else(|| scenery_overlays.center())
        .unwrap_or(TerrainProjectOrigin { lon: 0.0, lat: 0.0 });
    let (overlays, project_origin) = document.imported_map.as_ref().map_or((scenery_overlays, scenery_origin.clone()), |map| {
        let overlays = tiled_map_overlays(map);
        let origin = overlays.center().unwrap_or(scenery_origin);
        (overlays, origin)
    });
    TerrainDescriptorJson { schema: crate::GIS_3D_TERRAIN_SCHEMA.into(), project_origin, overlays, exaggeration: document.exaggeration }
}
