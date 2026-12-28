//! ➕️ Authors a flat elevation grid at a user-specified WGS84 extent.

use crate::editor::gis3d::refusals::Refusal;
use crate::mutations::{GisTerrainMutation, ReplaceElevationSource};
use crate::schema::snapshot::{ELEVATION_MAX_SIDE, ELEVATION_MIN_SIDE, ElevationSource};
use semio_s_artifact_gis_gisterrain_inferences::elevation_edit::metres_to_millimetres;
use crate::GisTerrainSnapshot;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ActionArgDef, ArgSchema, ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_ui_locale::LocalizedLabel;

const DEFAULT_GRID_SIZE: u32 = 33;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "create-elevation-grid")]
pub struct CreateElevationGrid {
    pub west: f64,
    pub south: f64,
    pub east: f64,
    pub north: f64,
    pub columns: u32,
    pub rows: u32,
    pub height_millimetres: i32,
}

impl CreateElevationGrid {
    pub fn from_action(args: &DslValue) -> Result<Self, Fault> {
        let number = |key| args.get(key).and_then(DslValue::as_f64).filter(|value| value.is_finite())
            .ok_or_else(|| Refusal::GridInput.fault());
        let dimension = |key| {
            let value = number(key)?;
            if value.fract() != 0.0 || !(ELEVATION_MIN_SIDE as f64..=ELEVATION_MAX_SIDE as f64).contains(&value) {
                return Err(Refusal::GridInput.fault());
            }
            Ok(value as u32)
        };
        let height_millimetres = metres_to_millimetres(number("height")?).ok_or_else(|| Refusal::GridInput.fault())?;
        let command = Self {
            west: number("west")?, south: number("south")?, east: number("east")?, north: number("north")?,
            columns: dimension("columns")?, rows: dimension("rows")?, height_millimetres,
        };
        command.is_valid().then_some(command).ok_or_else(|| Refusal::GridBounds.fault())
    }

    pub fn is_valid(&self) -> bool {
        (-180.0..self.east).contains(&self.west) && self.east <= 180.0
            && (-90.0..self.north).contains(&self.south) && self.north <= 90.0
            && (ELEVATION_MIN_SIDE..=ELEVATION_MAX_SIDE).contains(&(self.columns as usize))
            && (ELEVATION_MIN_SIDE..=ELEVATION_MAX_SIDE).contains(&(self.rows as usize))
    }

    fn source(&self) -> Result<ElevationSource, Fault> {
        if !self.is_valid() {
            return Err(Refusal::GridBounds.fault());
        }
        Ok(ElevationSource {
            missing_samples: None,
            bounds: [self.west, self.south, self.east, self.north],
            rows_millimetres: vec![vec![self.height_millimetres; self.columns as usize]; self.rows as usize],
        })
    }
}

/// 🧭️ Stages geographic bounds, rectangular dimensions and the initial height.
pub fn action_arguments() -> Vec<ActionArgDef> {
    let bound = |id, en, de, maximum: f64, default: f64| {
        ActionArgDef::with_schema(id, LocalizedLabel::native(en, de), ArgSchema::number(Some(-maximum), Some(maximum), None, false)).default_value(&default)
    };
    let dimension = |id, en, de| ActionArgDef::with_schema(id, LocalizedLabel::native(en, de), ArgSchema::number(Some(ELEVATION_MIN_SIDE as f64), Some(ELEVATION_MAX_SIDE as f64), Some(1.0), true)).default_value(&DEFAULT_GRID_SIZE);
    vec![
        bound("west", "West Longitude", "Westlicher Längengrad", 180.0, 5.55),
        bound("south", "South Latitude", "Südlicher Breitengrad", 90.0, 50.58),
        bound("east", "East Longitude", "Östlicher Längengrad", 180.0, 5.61),
        bound("north", "North Latitude", "Nördlicher Breitengrad", 90.0, 50.64),
        dimension("columns", "Columns", "Spalten"),
        dimension("rows", "Rows", "Zeilen"),
        ActionArgDef::with_schema("height", LocalizedLabel::native("Initial Height in Meters", "Starthöhe in Metern"), ArgSchema::number(Some(f64::from(i32::MIN) / 1000.0), Some(f64::from(i32::MAX) / 1000.0), Some(0.001), false)).default_value(&100.0_f64),
    ]
}

/// 📦️ Records the generated samples as one reversible source replacement.
pub fn handle(payload: &CreateElevationGrid, doc: &ArtifactView<'_, GisTerrainSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    let source = payload.source()?;
    if doc.snapshot.elevation_source.as_ref() == Some(&source) {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![GisTerrainMutation::ReplaceElevationSource(ReplaceElevationSource { new_elevation_source: Some(source) })]))
}
