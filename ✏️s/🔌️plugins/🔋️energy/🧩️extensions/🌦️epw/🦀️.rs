//! 🌦️ EPW-specific conversion into format-independent simulation weather.

extern crate semio_s_plugin_energy_engine_bestest as bestest;
extern crate semio_s_plugin_energy_engine_error as error;
extern crate semio_s_plugin_energy_engine_results as results;
extern crate semio_s_plugin_energy_engine_site as site;
#[cfg(test)]
extern crate semio_s_plugin_energy_engine_sim as sim;

use crate::error::{Diagnostics, Error};
use crate::site::{WeatherData, WeatherRecord};
use semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::schema::snapshot::EpwRecord;
use semio_s_artifact_stdio_epw::EpwSnapshot;

/// 🔢️ Parses one EPW wire field (always a `String` in stdio's lossless `EpwRecord`) into a
/// numeric type. A hard error on malformed content — no `unwrap_or` silent defaulting.
fn parse_epw_field<T: std::str::FromStr>(value: &str, field: &str) -> Result<T, Error> {
    value.trim().parse::<T>().map_err(|_| Error::fatal(format!("EPW: invalid numeric value for {field}: {value:?}")))
}

/// 🔁️ Derives energy's own per-timestep view from one of stdio's fully-labeled, 35-column
/// `EpwRecord`s (https://bigladdersoftware.com/epx/docs/9-6/auxiliary-programs/energyplus-weather-file-epw-data-dictionary.html#field-list-locations-of-the-data-in-the-epw-file).
/// EPW's `hour` column is 1..24 (hour-ending); converted here to a 0..23 index.
pub fn weather_record(r: &EpwRecord) -> Result<WeatherRecord, Error> {
    weather_record_fields(r.fields())
}

/// 🌦️ Projects the standard EPW columns without allocating an owned intermediate record.
pub fn weather_record_fields(r: [&str; 35]) -> Result<WeatherRecord, Error> {
    let hour_1_24: u8 = parse_epw_field(r[3], "hour")?;
    if !(1..=24).contains(&hour_1_24) { return Err(Error::fatal("EPW: hour-ending source hour must be in1..24.")); }
    let relative_humidity: f64 = parse_epw_field::<f64>(r[8], "relativeHumidity")? / 100.0;
    Ok(WeatherRecord {
        year: parse_epw_field(r[0], "year")?,
        month: parse_epw_field(r[1], "month")?,
        day: parse_epw_field(r[2], "day")?,
        hour: hour_1_24 - 1,
        minute: parse_epw_field(r[4], "minute")?,
        dry_bulb_c: parse_epw_field(r[6], "dryBulbTemp")?,
        dew_point_c: parse_epw_field(r[7], "dewPointTemp")?,
        relative_humidity,
        atmospheric_pressure_pa: parse_epw_field(r[9], "atmosphericPressure")?,
        wind_speed_m_s: parse_epw_field(r[21], "windSpeed")?,
        wind_direction_deg: parse_epw_field(r[20], "windDirection")?,
        direct_normal_irradiance_w_m2: parse_epw_field(r[14], "directNormalRadiation")?,
        diffuse_horizontal_irradiance_w_m2: parse_epw_field(r[15], "diffuseHorizontalRadiation")?,
        horizontal_infrared_w_m2: parse_epw_field(r[12], "horizontalInfraredRadiation")?,
        precipitation_mm: parse_epw_field(r[33], "liquidPrecipDepth")?,
        snow_depth_mm: parse_epw_field::<f64>(r[30], "snowDepth")? * 10.0,
    })
}

/// 📥️ Parse EPW text content (EnergyPlus Weather format) via stdio's real, lossless
/// `stdio.epw` codec (all 8 header lines + all 35 record columns, hard errors on malformed
/// input — no silent per-field defaulting), then derive energy's own `WeatherRecord` view.
pub fn parse(content: &str) -> Result<WeatherData, Error> {
    let snapshot = semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::decode_epw(content).map_err(Error::fatal)?;
    from_snapshot(&snapshot)
}

/// 🔁️ Builds energy's derived weather view from stdio's already-decoded, lossless
/// `EpwSnapshot` (e.g. when the snapshot was obtained via `io_dispatch`/`io_compose_via`
/// rather than from raw text).
pub fn from_snapshot(snapshot: &EpwSnapshot) -> Result<WeatherData, Error> {
    if snapshot.records.is_empty() { return Err(Error::fatal("EPW: no data records")); }
    let metadata = weather_metadata(snapshot)?;
    let records = snapshot.records.iter().map(weather_record).collect::<Result<Vec<_>, Error>>()?;
    Ok(WeatherData { calendar: metadata.calendar, location: metadata.location.to_owned(), latitude_deg: metadata.latitude_deg, longitude_deg: metadata.longitude_deg, elevation_m: metadata.elevation_m, time_zone_hours: metadata.time_zone_hours, records })
}

/// 🧭️ Borrows declared EPW location and calendar independently of per-record numerical projection.
pub struct WeatherMetadata<'a> {
    pub calendar: crate::site::WeatherCalendar,
    pub location: &'a str,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub elevation_m: f64,
    pub time_zone_hours: f64,
}

/// 🗓️ Validates the shared weather header without cloning or traversing its hourly records.
pub fn weather_metadata(snapshot: &EpwSnapshot) -> Result<WeatherMetadata<'_>, Error> {
    if snapshot.data_periods.records_per_hour != 1 { return Err(Error::fatal("EPW: simulation weather requires one hourly source record.")); }
    let mut dated = None;
    for period in &snapshot.data_periods.periods {
        let start=period.start_date.split('/').count()==3;let end=period.end_date.split('/').count()==3;
        if start!=end||dated.is_some_and(|dated|dated!=start){return Err(Error::fatal("EPW: DATA PERIODS mixes actual-date and typical-year bounds."));}
        dated=Some(start);
    }
    let calendar=match dated{Some(true)=>crate::site::WeatherCalendar::ActualDates,Some(false)=>crate::site::WeatherCalendar::TypicalYear,None=>return Err(Error::fatal("EPW: DATA PERIODS has no authored calendar bounds."))};
    Ok(WeatherMetadata {
        calendar,
        location: &snapshot.location.city,
        latitude_deg: parse_epw_field(&snapshot.location.latitude, "LOCATION.latitude")?,
        longitude_deg: parse_epw_field(&snapshot.location.longitude, "LOCATION.longitude")?,
        elevation_m: parse_epw_field(&snapshot.location.elevation, "LOCATION.elevation")?,
        time_zone_hours: parse_epw_field(&snapshot.location.time_zone, "LOCATION.timeZone")?,
    })
}

/// 🫴️ Parsing faults retain their diagnostic while admitted weather failures retain the complete original owner.
#[derive(Debug)]
pub enum BestestJobFailure{Parse(Diagnostics),Admission(crate::bestest::BestestJobFailure)}

/// 🏛️ Prepares a caller-owned BESTEST job from its authored EPW input.
pub fn bestest_job(operation:crate::bestest::Operation,case: &str, epw_text: &str, warmup_days: u32) -> Result<crate::bestest::EnergyJob, BestestJobFailure> {
    let weather = parse(epw_text).map_err(|error| {
        let mut diagnostics = Diagnostics::default();
        diagnostics.push(error);
        BestestJobFailure::Parse(diagnostics)
    })?;
    crate::bestest::simulation_job(operation,case,weather,warmup_days).map_err(BestestJobFailure::Admission)
}

/// 📊 Projects already completed results; simulation remains with its original caller.
pub fn results_report_json(case:&str,results:&crate::results::Results,epw_file:&str,epw_sha256:&str)->String{crate::bestest::results_report_json(case,results,epw_file,epw_sha256)}

/// 📈️ What a preview states about one set of simulation weather: place, date coverage, temperature and beam and diffuse sun.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherSummary {
    pub location: String,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub elevation_m: f64,
    pub time_zone_hours: f64,
    pub hours: usize,
    pub first_month_day: (u8, u8),
    pub last_month_day: (u8, u8),
    pub mean_dry_bulb_c: f64,
    pub minimum_dry_bulb_c: f64,
    pub maximum_dry_bulb_c: f64,
    pub monthly_mean_dry_bulb_c: [Option<f64>; 12],
    pub direct_normal_kwh_m2: f64,
    pub diffuse_horizontal_kwh_m2: f64,
}

/// 🧮️ Summarizes hourly records in one pass; an empty file has no summary.
pub fn summarize(weather: &WeatherData) -> Option<WeatherSummary> {
    let (first, last) = (weather.records.first()?, weather.records.last()?);
    let mut months = [(0.0_f64, 0_u32); 12];
    let (mut sum, mut minimum, mut maximum, mut direct, mut diffuse) = (0.0, f64::INFINITY, f64::NEG_INFINITY, 0.0, 0.0);
    for record in &weather.records {
        sum += record.dry_bulb_c;
        minimum = f64::min(minimum, record.dry_bulb_c);
        maximum = f64::max(maximum, record.dry_bulb_c);
        direct += record.direct_normal_irradiance_w_m2;
        diffuse += record.diffuse_horizontal_irradiance_w_m2;
        if let Some(month) = months.get_mut(usize::from(record.month).wrapping_sub(1)) {
            month.0 += record.dry_bulb_c;
            month.1 += 1;
        }
    }
    Some(WeatherSummary {
        location: weather.location.clone(),
        latitude_deg: weather.latitude_deg,
        longitude_deg: weather.longitude_deg,
        elevation_m: weather.elevation_m,
        time_zone_hours: weather.time_zone_hours,
        hours: weather.records.len(),
        first_month_day: (first.month, first.day),
        last_month_day: (last.month, last.day),
        mean_dry_bulb_c: sum / weather.records.len() as f64,
        minimum_dry_bulb_c: minimum,
        maximum_dry_bulb_c: maximum,
        monthly_mean_dry_bulb_c: months.map(|(total, count)| (count > 0).then(|| total / f64::from(count))),
        direct_normal_kwh_m2: direct / 1000.0,
        diffuse_horizontal_kwh_m2: diffuse / 1000.0,
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
