//! 📏️ Grades elevation samples covered by one authored GIS region.

use crate::editor::gis3d::commands::edit_elevation;
use crate::editor::gis3d::refusals::Refusal;
use crate::mutations::{GisTerrainMutation, ReplaceElevationSource};
use crate::schema::snapshot::ElevationSource;
use semio_s_artifact_gis_gisterrain_inferences::elevation_edit::{metres_to_millimetres, ElevationEdit, ElevationEditMode, LAST_SAMPLE};
use crate::schema::terrain_descriptor::{TerrainOverlays, TerrainRegionData};
use crate::GisTerrainSnapshot;
use semio_framework_geometry_primitives::{Point, geom_sel::{polygon_covers_point, world_box_from_points}};
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ActionArgDef, ArgSchema, ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_ui_locale::LocalizedLabel;

const MAX_REGION_VERTICES: usize = 512;
const BOUNDARY_REACH: f64 = 1e-9;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "grade-terrain-region")]
pub struct GradeTerrainRegion {
    pub id: String,
    pub height_millimetres: i32,
    /// 👆️ Clicked grid column; with `row` it replaces `id` and the target height.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub row: Option<u32>,
    /// 🖱️ Dragged grid samples from the pressed one on; every region they cross takes the pressed height.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<Vec<[u32; 2]>>,
}

/// 🚶️ Walks a drag sample by sample, as the level brush of radius zero does.
fn walk(column: u32, row: u32) -> ElevationEdit {
    ElevationEdit { mode: ElevationEditMode::Level, column, row, radius: 0, value: 0 }
}

impl GradeTerrainRegion {
    pub fn from_action(args: &DslValue) -> Result<Self, Fault> {
        if args.get("column").is_some() || args.get("row").is_some() {
            let index = |key: &str| args.get(key).and_then(DslValue::as_f64)
                .filter(|value| value.fract() == 0.0 && (0.0..=f64::from(LAST_SAMPLE)).contains(value))
                .map(|value| value as u32).ok_or_else(|| Refusal::GradingPoint.fault());
            return Ok(Self { id: String::new(), height_millimetres: 0, column: Some(index("column")?), row: Some(index("row")?), stroke: edit_elevation::stroke_samples(args)? });
        }
        let id = args.get("id").and_then(DslValue::as_str).filter(|id| !id.trim().is_empty() && id.len() <= 128)
            .ok_or_else(|| Refusal::GradingRegionRequired.fault())?;
        let height_millimetres = args.get("height").and_then(DslValue::as_f64).and_then(metres_to_millimetres)
            .ok_or_else(|| Refusal::GradingHeight.fault())?;
        Ok(Self { id: id.into(), height_millimetres, column: None, row: None, stroke: None })
    }

    /// 🎟️ Admits exactly one of the named-region and clicked-sample forms.
    pub fn is_valid(&self) -> bool {
        match (self.column, self.row) {
            (None, None) => self.stroke.is_none() && !self.id.trim().is_empty() && self.id.len() <= 128,
            (Some(column), Some(row)) => self.id.is_empty() && column <= LAST_SAMPLE && row <= LAST_SAMPLE
                && self.stroke.as_deref().is_none_or(|stroke| walk(column, row).validate_stroke(stroke).is_ok()),
            _ => false,
        }
    }
}

/// 🎛️ Stages the GIS feature ID and the target height; the clicked and dragged samples stay hidden.
pub fn action_arguments() -> Vec<ActionArgDef> {
    let clicked = |id, en, de| {
        let mut argument = ActionArgDef::with_schema(id, LocalizedLabel::native(en, de), ArgSchema::number(Some(0.0), Some(f64::from(LAST_SAMPLE)), None, true));
        argument.presentation = Some(semio_plugin::ArgPresentation::Hidden);
        argument
    };
    let stroke = edit_elevation::action_arguments().into_iter().filter(|argument| argument.id == "stroke");
    let mut arguments = vec![
        clicked("column", "Column from West", "Spalte ab Westen"),
        clicked("row", "Row from South", "Zeile ab Süden"),
        ActionArgDef::text("id", LocalizedLabel::native("Region ID", "Regions-ID")).required(),
        ActionArgDef::with_schema("height", LocalizedLabel::native("Target Height in Meters", "Zielhöhe in Metern"), ArgSchema::number(Some(f64::from(i32::MIN) / 1000.0), Some(f64::from(i32::MAX) / 1000.0), Some(0.001), false)).default_value(&100.0_f64),
    ];
    arguments.extend(stroke);
    arguments
}

/// 🧵️ Marks the ascending longitudes of one row that a ring covers, boundary included: even-odd spans between edge
/// crossings, with the inclusive polygon test only for the few columns within reach of an edge.
/// @see ../../../../🧬️schema/💡️inferences/📐️elevation-edit/🦀️.rs
fn mark_covered(ring: &[Point], latitude: f64, longitudes: &[f64], covered: &mut [bool], crossings: &mut Vec<f64>) {
    covered.fill(false);
    if ring.len() < 3 {
        return;
    }
    crossings.clear();
    for (index, &a) in ring.iter().enumerate() {
        let b = ring[(index + ring.len() - 1) % ring.len()];
        if (a.y > latitude) != (b.y > latitude) {
            let crossing = (b.x - a.x) * (latitude - a.y) / (b.y - a.y) + a.x;
            if !crossing.is_nan() {
                crossings.push(crossing);
            }
        }
    }
    crossings.sort_unstable_by(f64::total_cmp);
    let mut passed = 0;
    for (inside, &longitude) in covered.iter_mut().zip(longitudes) {
        while crossings.get(passed).is_some_and(|&crossing| crossing <= longitude) {
            passed += 1;
        }
        *inside = (crossings.len() - passed) % 2 == 1;
    }
    for (index, &start) in ring.iter().enumerate() {
        let end = ring[(index + 1) % ring.len()];
        if latitude < start.y.min(end.y) - BOUNDARY_REACH || latitude > start.y.max(end.y) + BOUNDARY_REACH {
            continue;
        }
        let mut low = start.x.min(end.x) - BOUNDARY_REACH;
        let mut high = start.x.max(end.x) + BOUNDARY_REACH;
        let rise = end.y - start.y;
        if rise != 0.0 {
            let center = start.x + (end.x - start.x) * (latitude - start.y) / rise;
            let reach = 2.0 * BOUNDARY_REACH / rise.abs();
            low = low.max(center - reach);
            high = high.min(center + reach);
        }
        let first = longitudes.partition_point(|&longitude| longitude < low).saturating_sub(1);
        let last = (longitudes.partition_point(|&longitude| longitude <= high) + 1).min(longitudes.len());
        for column in first..last {
            covered[column] = covered[column] || polygon_covers_point(ring, Point::new(longitudes[column], latitude));
        }
    }
}

fn apply(source: &ElevationSource, region: &TerrainRegionData, height_millimetres: i32) -> Result<ElevationSource, Fault> {
    source.validate().map_err(|error| Refusal::ElevationRejected.fault().with_param("detail", error.to_string()))?;
    if region.rings.iter().map(Vec::len).sum::<usize>() > MAX_REGION_VERTICES {
        return Err(Refusal::GradingRegionSize.fault());
    }
    let mut rings = region.rings.iter().map(|ring| ring.iter().map(|&[x, y]| Point::new(x, y)).collect::<Vec<_>>());
    let outer = rings.next().ok_or_else(|| Refusal::GradingRegionInvalid.fault())?;
    let bounds = world_box_from_points(&outer).ok_or_else(|| Refusal::GradingRegionInvalid.fault())?;
    let holes = rings.collect::<Vec<_>>();
    let [west, south, east, north] = source.bounds;
    let width = source.rows_millimetres[0].len();
    let mask = source.missing_samples.as_deref();
    let x_segments = (width - 1) as f64;
    let y_segments = (source.rows_millimetres.len() - 1) as f64;
    let longitudes = (0..width).map(|column| west + (east - west) * (column as f64 / x_segments)).collect::<Vec<_>>();
    let first = longitudes.partition_point(|&longitude| longitude < bounds.min_x);
    let last = longitudes.partition_point(|&longitude| longitude <= bounds.max_x).max(first);
    let longitudes = &longitudes[first..last];
    let mut graded = vec![false; longitudes.len()];
    let mut excluded = vec![false; longitudes.len()];
    let mut crossings = Vec::new();
    let mut result = source.clone();
    for (row_index, row) in result.rows_millimetres.iter_mut().enumerate() {
        let latitude = south + (north - south) * (row_index as f64 / y_segments);
        if !(bounds.min_y..=bounds.max_y).contains(&latitude) {
            continue;
        }
        mark_covered(&outer, latitude, longitudes, &mut graded, &mut crossings);
        for hole in &holes {
            mark_covered(hole, latitude, longitudes, &mut excluded, &mut crossings);
            for (graded, &excluded) in graded.iter_mut().zip(&excluded) {
                *graded &= !excluded;
            }
        }
        for (offset, (sample, &graded)) in row[first..last].iter_mut().zip(&graded).enumerate() {
            if graded && !semio_framework_surface::terrain::missing_samples::is_missing(mask, row_index * width + first + offset) {
                *sample = height_millimetres;
            }
        }
    }
    Ok(result)
}

/// 👆️ Resolves a click or drag to the last drawn region covering each walked sample, each region once, and the height
/// stored at the pressed sample.
fn pick<'a>(source: &ElevationSource, regions: &'a [TerrainRegionData], column: u32, row: u32, stroke: Option<&[[u32; 2]]>) -> Result<(Vec<&'a TerrainRegionData>, i32), Fault> {
    source.validate().map_err(|error| Refusal::ElevationRejected.fault().with_param("detail", error.to_string()))?;
    let width = source.rows_millimetres[0].len();
    let rows = source.rows_millimetres.len();
    let height = *source.rows_millimetres.get(row as usize).and_then(|heights| heights.get(column as usize)).ok_or_else(|| Refusal::GradingPoint.fault())?;
    if semio_framework_surface::terrain::missing_samples::is_missing(source.missing_samples.as_deref(), row as usize * width + column as usize) {
        return Err(Refusal::GradingPoint.fault());
    }
    let samples = match stroke {
        Some(stroke) => walk(column, row).stroke_stamps(stroke).map_err(Refusal::elevation)?,
        None => vec![[column, row]],
    };
    let [west, south, east, north] = source.bounds;
    let covers = |ring: &Vec<[f64; 2]>, point: Point| ring.len() >= 3 && polygon_covers_point(&ring.iter().map(|&[x, y]| Point::new(x, y)).collect::<Vec<_>>(), point);
    let mut crossed: Vec<&TerrainRegionData> = Vec::new();
    for [column, row] in samples {
        if column as usize >= width || row as usize >= rows {
            return Err(Refusal::GradingPoint.fault());
        }
        let point = Point::new(
            west + (east - west) * (f64::from(column) / (width - 1) as f64),
            south + (north - south) * (f64::from(row) / (rows - 1) as f64),
        );
        let covering = regions.iter().rev()
            .find(|region| region.rings.split_first().is_some_and(|(outer, holes)| covers(outer, point) && !holes.iter().any(|hole| covers(hole, point))));
        if let Some(region) = covering.filter(|region| !crossed.iter().any(|known| std::ptr::eq(*known, *region))) {
            crossed.push(region);
        }
    }
    if crossed.is_empty() {
        return Err(Refusal::GradingPoint.fault());
    }
    Ok((crossed, height))
}

/// 🧾️ Produces one reversible edit preserving feature geometry and holes.
pub fn handle(payload: &GradeTerrainRegion, doc: &ArtifactView<'_, GisTerrainSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    let source = doc.snapshot.elevation_source.as_ref().ok_or_else(|| Refusal::ElevationSourceRequired.fault())?;
    let features = doc.snapshot.imported_map.as_ref().map_or(&[][..], |map| &map.regions[..]);
    let next = match (payload.column, payload.row) {
        (Some(column), Some(row)) => {
            let overlays = TerrainOverlays::from_map_features(&[], &[], features);
            let (regions, height_millimetres) = pick(source, &overlays.regions, column, row, payload.stroke.as_deref())?;
            regions.into_iter().try_fold(source.clone(), |graded, region| apply(&graded, region, height_millimetres))?
        }
        _ => {
            let region = features.iter().find(|feature| feature.get("id").and_then(DslValue::as_str) == Some(payload.id.as_str()))
                .ok_or_else(|| Refusal::GradingRegionMissing.fault())?;
            let overlays = TerrainOverlays::from_map_features(&[], &[], std::slice::from_ref(region));
            let region = overlays.regions.first().ok_or_else(|| Refusal::GradingRegionInvalid.fault())?;
            apply(source, region, payload.height_millimetres)?
        }
    };
    if next == *source {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![GisTerrainMutation::ReplaceElevationSource(ReplaceElevationSource { new_elevation_source: Some(next) })]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn grades_the_region_without_altering_its_hole_or_outside_samples() {
        let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/📏️grade-region/🧪️tests/🔣️.json")).unwrap();
        let initial_height = fixture["initialHeightMillimetres"].as_i64().unwrap() as i32;
        let source = ElevationSource {
            missing_samples: None,
            bounds: serde_json::from_value(fixture["bounds"].clone()).unwrap(),
            rows_millimetres: vec![vec![initial_height; fixture["columns"].as_u64().unwrap() as usize]; fixture["rows"].as_u64().unwrap() as usize],
        };
        let decode = |value: &Value| {
            let args = semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            GradeTerrainRegion::from_action(&semio_framework_pack_json::to_dsl_value(&args))
        };
        let command = decode(&fixture["command"]).unwrap();
        for case in fixture["heightLimits"].as_array().unwrap() {
            assert_eq!(i64::from(decode(&case["command"]).unwrap().height_millimetres), case["heightMillimetres"].as_i64().unwrap());
        }
        for invalid in fixture["invalidActions"].as_array().unwrap() {
            assert!(decode(invalid).is_err(), "{invalid}");
        }
        let region = TerrainRegionData {
            id: command.id,
            name: "Construction site".into(),
            rings: serde_json::from_value(fixture["rings"].clone()).unwrap(),
        };
        let result = apply(&source, &region, command.height_millimetres).unwrap();
        assert_eq!(result.rows_millimetres.iter().flatten().filter(|sample| **sample != initial_height).count(), fixture["graded"].as_u64().unwrap() as usize);
        for sample in fixture["samples"].as_array().unwrap() {
            let [column, row, expected] = serde_json::from_value::<[i32; 3]>(sample.clone()).unwrap();
            assert_eq!(result.rows_millimetres[row as usize][column as usize], expected);
        }
        assert_eq!(source.rows_millimetres[2][4], initial_height);
    }

    #[test]
    fn scanline_grading_keeps_every_pinned_sample() {
        let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/📏️grade-region/🧪️tests/🧫️fixtures/📏️scanline/🔣️.json")).unwrap();
        let source = ElevationSource {
            missing_samples: fixture["source"]["missingSamples"].as_str().map(str::to_owned),
            bounds: serde_json::from_value(fixture["source"]["bounds"].clone()).unwrap(),
            rows_millimetres: serde_json::from_value(fixture["source"]["rowsMillimetres"].clone()).unwrap(),
        };
        let height = fixture["heightMillimetres"].as_i64().unwrap() as i32;
        for case in fixture["cases"].as_array().unwrap() {
            let region = TerrainRegionData { id: "pinned".into(), name: "Pinned".into(), rings: serde_json::from_value(case["rings"].clone()).unwrap() };
            let result = apply(&source, &region, height).unwrap();
            let graded = result.rows_millimetres.iter().map(|row| row.iter().map(|&sample| if sample == height { '#' } else { '.' }).collect()).collect::<Vec<String>>();
            assert_eq!(graded, serde_json::from_value::<Vec<String>>(case["graded"].clone()).unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn a_clicked_sample_picks_the_covering_region_and_its_height() {
        let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/📏️grade-region/🧪️tests/🔣️.json")).unwrap();
        let clicks = &fixture["clicks"];
        let source = ElevationSource {
            missing_samples: None,
            bounds: serde_json::from_value(clicks["bounds"].clone()).unwrap(),
            rows_millimetres: serde_json::from_value(clicks["rowsMillimetres"].clone()).unwrap(),
        };
        let regions = clicks["regions"].as_array().unwrap().iter().map(|region| TerrainRegionData {
            id: region["id"].as_str().unwrap().into(),
            name: String::new(),
            rings: serde_json::from_value(region["rings"].clone()).unwrap(),
        }).collect::<Vec<_>>();
        for case in clicks["cases"].as_array().unwrap() {
            let [column, row] = serde_json::from_value::<[u32; 2]>(case["sample"].clone()).unwrap();
            let picked = pick(&source, &regions, column, row, None).ok().map(|(picked, height)| (picked[0].id.clone(), i64::from(height)));
            let expected = case["region"].as_str().map(|id| (id.to_owned(), case["heightMillimetres"].as_i64().unwrap()));
            assert_eq!(picked, expected, "{case}");
        }
    }

    #[test]
    fn a_drag_levels_every_crossed_region_to_the_pressed_height() {
        let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🎮️commands/📏️grade-region/🧪️tests/🔣️.json")).unwrap();
        let clicks = &fixture["clicks"];
        let source = ElevationSource {
            missing_samples: None,
            bounds: serde_json::from_value(clicks["bounds"].clone()).unwrap(),
            rows_millimetres: serde_json::from_value(clicks["rowsMillimetres"].clone()).unwrap(),
        };
        let regions = clicks["regions"].as_array().unwrap().iter().map(|region| TerrainRegionData {
            id: region["id"].as_str().unwrap().into(),
            name: String::new(),
            rings: serde_json::from_value(region["rings"].clone()).unwrap(),
        }).collect::<Vec<_>>();
        for case in fixture["strokes"].as_array().unwrap() {
            let stroke = serde_json::from_value::<Vec<[u32; 2]>>(case["stroke"].clone()).unwrap();
            let [column, row] = stroke[0];
            let picked = pick(&source, &regions, column, row, Some(&stroke)).ok();
            let ids = picked.iter().flat_map(|(picked, _)| picked).map(|region| region.id.as_str()).collect::<Vec<_>>();
            assert_eq!(ids, serde_json::from_value::<Vec<String>>(case["regions"].clone()).unwrap(), "{}", case["name"]);
            if let Some((picked, height)) = picked {
                let graded = picked.into_iter().fold(source.clone(), |graded, region| apply(&graded, region, height).unwrap());
                assert_eq!(graded.rows_millimetres, serde_json::from_value::<Vec<Vec<i32>>>(case["rowsMillimetres"].clone()).unwrap(), "{}", case["name"]);
            }
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn grading_the_demo_region_keeps_the_map_and_is_undoable() {
        use crate::editor::gis3d::{Gis3dCommand, unit_tests::context};

        let mut app = context::app().await;
        let before = app.snapshot().unwrap();
        let command = Gis3dCommand::GradeTerrainRegion(GradeTerrainRegion { id: "g_sart_tilman".into(), height_millimetres: 300_000, column: None, row: None, stroke: None });
        let receipt = context::dispatch(&mut app, command).await;
        assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
        let after = app.snapshot().unwrap();
        assert_ne!(after.elevation_source, before.elevation_source);
        assert_eq!(after.imported_map, before.imported_map);
        context::history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().unwrap(), before);
        context::close(&mut app);
    }
}
