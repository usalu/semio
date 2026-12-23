//! 🖥️ Per-window terrain display settings shared by the editor and viewer terrain windows.

use semio_framework_surface::terrain::display::{catalog, TerrainDisplayMode, TerrainSun};
use semio_framework_value::{FromValue, ToValue, ValueError, ValueRefusalKind};

/// 🎨️ Display mode and colour ramp identifiers from the surface terrain display catalog, and the hillshade sun in whole degrees.
#[derive(Clone, Debug, PartialEq, Eq, FromValue, ToValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TerrainDisplaySettings {
    pub mode: String,
    pub ramp: String,
    pub sun_azimuth_degrees: u32,
    pub sun_altitude_degrees: u32,
}

impl Default for TerrainDisplaySettings {
    fn default() -> Self {
        let sun = TerrainSun::default();
        Self { mode: TerrainDisplayMode::default().id().into(), ramp: catalog().ramps[0].id.clone(), sun_azimuth_degrees: sun.azimuth_degrees, sun_altitude_degrees: sun.altitude_degrees }
    }
}

impl TerrainDisplaySettings {
    pub fn sun(&self) -> TerrainSun {
        TerrainSun { azimuth_degrees: self.sun_azimuth_degrees, altitude_degrees: self.sun_altitude_degrees }
    }

    /// 🎟️ Admits only catalogued modes and ramps and a sun above the horizon.
    pub fn validate(self) -> Result<Self, ValueError> {
        if TerrainDisplayMode::from_id(&self.mode).is_none() || catalog().ramp(&self.ramp).is_none() {
            return Err(ValueError::new(ValueRefusalKind::InvalidValue, "terrain display mode or colour ramp is unknown"));
        }
        if !self.sun().is_valid() {
            return Err(ValueError::new(ValueRefusalKind::InvalidValue, "terrain sun azimuth or altitude is out of range"));
        }
        Ok(self)
    }
}
