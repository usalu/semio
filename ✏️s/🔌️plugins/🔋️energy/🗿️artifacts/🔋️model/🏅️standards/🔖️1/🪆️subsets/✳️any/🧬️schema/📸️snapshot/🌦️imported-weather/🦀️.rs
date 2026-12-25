//! 🌦️ The weather a model carries itself: the identity and station of the imported file and one deflated byte field per
//! column a run reads. The layout and scales of the columns are those of the EPW extension's embedded block.

/// 🏷️ The wire name of every column, in the order of the block.
pub const COLUMNS: [&str; 15] = ["year", "month", "day", "hour", "minute", "dryBulbC", "dewPointC", "relativeHumidityPercent", "pressurePa", "horizontalInfraredWM2", "directNormalWM2", "diffuseHorizontalWM2", "windDirectionDeg", "windSpeedMS", "liquidPrecipitationMm"];

/// 🗜️ One raw DEFLATE stream per column.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ImportedWeatherColumns {
    #[value(rename = "year")]
    pub year: Vec<u8>,
    #[value(rename = "month")]
    pub month: Vec<u8>,
    #[value(rename = "day")]
    pub day: Vec<u8>,
    #[value(rename = "hour")]
    pub hour: Vec<u8>,
    #[value(rename = "minute")]
    pub minute: Vec<u8>,
    #[value(rename = "dryBulbC")]
    pub dry_bulb_c: Vec<u8>,
    #[value(rename = "dewPointC")]
    pub dew_point_c: Vec<u8>,
    #[value(rename = "relativeHumidityPercent")]
    pub relative_humidity_percent: Vec<u8>,
    #[value(rename = "pressurePa")]
    pub pressure_pa: Vec<u8>,
    #[value(rename = "horizontalInfraredWM2")]
    pub horizontal_infrared_w_m2: Vec<u8>,
    #[value(rename = "directNormalWM2")]
    pub direct_normal_w_m2: Vec<u8>,
    #[value(rename = "diffuseHorizontalWM2")]
    pub diffuse_horizontal_w_m2: Vec<u8>,
    #[value(rename = "windDirectionDeg")]
    pub wind_direction_deg: Vec<u8>,
    #[value(rename = "windSpeedMS")]
    pub wind_speed_m_s: Vec<u8>,
    #[value(rename = "liquidPrecipitationMm")]
    pub liquid_precipitation_mm: Vec<u8>,
}

impl ImportedWeatherColumns {
    /// 🔎️ The field of a wire name.
    pub fn column_mut(&mut self, name: &str) -> Option<&mut Vec<u8>> {
        match name {
            "year" => Some(&mut self.year),
            "month" => Some(&mut self.month),
            "day" => Some(&mut self.day),
            "hour" => Some(&mut self.hour),
            "minute" => Some(&mut self.minute),
            "dryBulbC" => Some(&mut self.dry_bulb_c),
            "dewPointC" => Some(&mut self.dew_point_c),
            "relativeHumidityPercent" => Some(&mut self.relative_humidity_percent),
            "pressurePa" => Some(&mut self.pressure_pa),
            "horizontalInfraredWM2" => Some(&mut self.horizontal_infrared_w_m2),
            "directNormalWM2" => Some(&mut self.direct_normal_w_m2),
            "diffuseHorizontalWM2" => Some(&mut self.diffuse_horizontal_w_m2),
            "windDirectionDeg" => Some(&mut self.wind_direction_deg),
            "windSpeedMS" => Some(&mut self.wind_speed_m_s),
            "liquidPrecipitationMm" => Some(&mut self.liquid_precipitation_mm),
            _ => None,
        }
    }

    /// 📋️ Every column in block order.
    pub fn in_order(&self) -> [&Vec<u8>; 15] {
        [&self.year, &self.month, &self.day, &self.hour, &self.minute, &self.dry_bulb_c, &self.dew_point_c, &self.relative_humidity_percent, &self.pressure_pa, &self.horizontal_infrared_w_m2, &self.direct_normal_w_m2, &self.diffuse_horizontal_w_m2, &self.wind_direction_deg, &self.wind_speed_m_s, &self.liquid_precipitation_mm]
    }
}

/// 📇️ Which file it is and where it was measured; station values are the lexemes of the file.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ImportedWeatherSource {
    pub source_name: String,
    pub source_sha256: String,
    pub city: String,
    pub latitude: String,
    pub longitude: String,
    pub elevation: String,
    pub time_zone: String,
    pub actual_dates: bool,
    pub hours: u32,
    pub columns_sha256: String,
}

/// 🌦️ The model's `importedWeather`.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ImportedWeather {
    pub source: ImportedWeatherSource,
    pub columns: ImportedWeatherColumns,
}
