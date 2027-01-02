//! 🌧️ Bounded projection of a captured EPW source into numerical weather.

use super::*;

#[path = "🌧️station-scan.rs"]
mod station_scan;
pub use station_scan::StationScan;
use semio_framework_value::retained_clone::allocation::backing::{allocate_exact_string, allocate_exact_vector, exact_vector_bytes};
use semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::{parse_location_fields, parse_record_fields};
use semio_s_plugin_energy_engine_site::{WeatherCalendar, chronology::admit_row};

const LINE: usize = 4096;
const HOURS: usize = 8784;
const HEADER: [&str; 7] = ["LOCATION", "DESIGN CONDITIONS", "TYPICAL/EXTREME PERIODS", "GROUND TEMPERATURES", "HOLIDAYS/DAYLIGHT SAVINGS", "COMMENTS 1", "COMMENTS 2"];

fn number<T: std::str::FromStr>(field: &str) -> Result<T, ValueError> {
    field.trim().parse().map_err(|_| invalid("captured EPW contains an invalid numeric field"))
}

fn location_fields(line: &str) -> Option<[&str; 10]> {
    parse_location_fields(line.strip_prefix('\u{feff}').unwrap_or(line))
}

/// 🛰️ Reads the station name from the bounded first EPW line, including split UTF-8 pages.
pub fn portable_station_name(source:&crate::snapshot::portable_weather::PortableWeather)->Option<String>{
    let mut line=[0u8;LINE];let mut len=0;let mut ended=false;
    for byte in source.source.bytes().take(LINE){if byte==b'\n'{ended=true;break}line[len]=byte;len+=1;}
    if !ended && len==LINE && source.source.len()>LINE{return None}
    let text=std::str::from_utf8(&line[..len]).ok()?.trim_end_matches('\r');
    let fields=location_fields(text)?;for field in &fields[6..10]{number::<f64>(field).ok()?;}let name=fields[1];if name.trim().is_empty(){return None}Some(name.to_owned())
}

fn record(line: &str) -> Result<WeatherRecord, ValueError> {
    let fields = parse_record_fields(line).ok_or_else(|| invalid("captured EPW row must have 35 columns"))?;
    let weather = semio_s_plugin_energy_epw::weather_record_fields(fields)
        .map_err(|_| invalid("captured EPW contains an invalid hourly weather record"))?;
    if [weather.dry_bulb_c, weather.dew_point_c, weather.relative_humidity, weather.atmospheric_pressure_pa,
        weather.horizontal_infrared_w_m2, weather.direct_normal_irradiance_w_m2, weather.diffuse_horizontal_irradiance_w_m2,
        weather.wind_direction_deg, weather.wind_speed_m_s, weather.snow_depth_mm, weather.precipitation_mm]
        .into_iter().any(|value| !value.is_finite())
    {
        return Err(invalid("captured EPW has a non-finite weather measurement"));
    }
    Ok(weather)
}

fn calendar(line: &str) -> Result<WeatherCalendar, ValueError> {
    let mut fields=line.split(',');
    if fields.next()!=Some("DATA PERIODS") { return Err(invalid("captured EPW data periods are missing")); }
    let count:usize=number(fields.next().ok_or_else(||invalid("captured EPW period count is missing"))?)?;
    let rate:u32=number(fields.next().ok_or_else(||invalid("captured EPW period rate is missing"))?)?;
    if count==0 || count>366 || rate!=1 { return Err(invalid("captured EPW requires hourly data periods")); }
    let mut dated=None;
    for _ in 0..count {
        fields.next().ok_or_else(||invalid("captured EPW period is incomplete"))?;
        fields.next().ok_or_else(||invalid("captured EPW period is incomplete"))?;
        let start=fields.next().ok_or_else(||invalid("captured EPW period is incomplete"))?.split('/').count()==3;
        let end=fields.next().ok_or_else(||invalid("captured EPW period is incomplete"))?.split('/').count()==3;
        if start!=end || dated.is_some_and(|previous|previous!=start) { return Err(invalid("captured EPW mixes calendar types")); }
        dated=Some(start);
    }
    if fields.next().is_some(){return Err(invalid("captured EPW period count differs"));}
    Ok(if dated==Some(true){WeatherCalendar::ActualDates}else{WeatherCalendar::TypicalYear})
}

fn birth<T>(cx: &mut StepContext<'_>, demand: RetirementDemand, create: impl FnOnce() -> Result<T, ValueError>, receive: impl FnOnce(T)) -> Result<bool, OriginalTurnFailure> {
    cx.admit_supply(demand)?;
    let grant = cx.retained_grant();
    let Some((owner, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<T>, ValueError> {
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
        if effect.actual().is_some() { return Err(ValueError::invariant("captured weather allocation recipient is occupied")); }
        *effect.actual() = Some(0);
        let value = create()?;
        *effect.actual() = Some(demand.capacity_bytes);
        Ok(Some(value))
    })? else { return Ok(false); };
    cx.consume_work(work);
    let Some(owner) = owner? else { return Ok(false); };
    receive(owner);
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })?;
    Ok(true)
}

/// 📋️ Checks a picked source with the annual decoder's header and weather record semantics.
pub struct PortableEpwAdmission {
    line: [u8; LINE],
    length: usize,
    row: usize,
    records: usize,
    calendar: WeatherCalendar,
    first: Option<WeatherRecord>,
    previous: Option<WeatherRecord>,
}

impl Default for PortableEpwAdmission {
    fn default() -> Self {
        Self { line: [0; LINE], length: 0, row: 0, records: 0, calendar: WeatherCalendar::TypicalYear, first: None, previous: None }
    }
}

impl PortableEpwAdmission {
    /// 📏️ Bounds changes to the carried line and chronology state for a page.
    pub fn copy_bytes(text_bytes: usize) -> usize {
        text_bytes + 3 * size_of::<usize>() + size_of::<WeatherCalendar>() + 2 * size_of::<Option<WeatherRecord>>()
    }

    /// 📄️ Admits one bounded UTF-8 staging page and the final record when the input ends.
    pub fn push(&mut self, text: &str, eof: bool) -> Result<(), ValueError> {
        if text.len() > LINE { return Err(invalid("captured EPW staging page exceeds its bound")); }
        for part in text.split_inclusive('\n') {
            let end = self.length.checked_add(part.len()).filter(|end| *end <= LINE).ok_or_else(|| invalid("captured EPW line exceeds its bound"))?;
            self.line[self.length..end].copy_from_slice(part.as_bytes());
            self.length = end;
            if part.ends_with('\n') { self.finish_line()?; }
        }
        if eof {
            if self.length != 0 { self.finish_line()?; }
            if self.row < 8 || self.records == 0 { return Err(invalid("captured EPW has no weather records")); }
        }
        Ok(())
    }

    fn finish_line(&mut self) -> Result<(), ValueError> {
        let line = std::str::from_utf8(&self.line[..self.length]).map_err(|_| invalid("captured EPW line is not UTF-8"))?.trim_end_matches(['\r', '\n']);
        match self.row {
            0 => {
                let fields = location_fields(line).ok_or_else(|| invalid("captured EPW location is malformed"))?;
                for field in &fields[6..] { if !number::<f64>(field)?.is_finite() { return Err(invalid("captured EPW location is malformed")); } }
            }
            1..=6 if !line.starts_with(HEADER[self.row]) => return Err(invalid("captured EPW header is malformed")),
            7 => self.calendar = calendar(line)?,
            _ if self.row >= 8 && !line.trim().is_empty() => {
                if self.records == HOURS { return Err(invalid("captured EPW exceeds one year")); }
                let weather = record(line)?;
                let first = *self.first.get_or_insert(weather);
                if !admit_row(self.calendar, first, self.previous, weather) {
                    return Err(invalid("captured EPW has missing or unordered hourly records"));
                }
                self.previous = Some(weather);
                self.records += 1;
            }
            _ => {}
        }
        self.row += 1;
        self.length = 0;
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn portable_epw_admission_matches_weather_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🌧️admission.json")).unwrap();
    let source = include_str!("../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");
    for case in vectors.as_array().unwrap() {
        let mut lines: Vec<String> = source.lines().take(10).map(str::to_owned).collect();
        if let (Some(line), Some(column), Some(value)) = (case["line"].as_u64(), case["column"].as_u64(), case["value"].as_str()) {
            let line = &mut lines[line as usize];
            let mut fields: Vec<&str> = line.split(',').collect();
            fields[column as usize] = value;
            *line = fields.join(",");
        }
        if let (Some(line), Some(columns)) = (case["line"].as_u64(), case["columns"].as_u64()) {
            let line = &mut lines[line as usize];
            let mut fields: Vec<&str> = line.split(',').collect();
            fields.resize(columns as usize, "0");
            *line = fields.join(",");
        }
        let source = lines.join("\r\n");
        let mut reader = PortableEpwAdmission::default();
        let mut pages = source.as_bytes().chunks(173).peekable();
        let mut accepted = true;
        while let Some(page) = pages.next() {
            if reader.push(std::str::from_utf8(page).unwrap(), pages.peek().is_none()).is_err() {
                accepted = false;
                break;
            }
        }
        assert_eq!(accepted, case["accept"].as_bool().unwrap(), "{}", case["name"]);
    }
}

pub(crate) struct PortableWeather {
    chunk:usize, offset:usize, consumed:usize, line:[u8;LINE], length:usize, row:usize, records:usize, ready:bool,
    weather:Option<WeatherData>, closing:Option<ControlledRetirement<WeatherData>>, closed:bool,
}

impl PortableWeather {
    pub(crate) fn new()->Self { Self{chunk:0,offset:0,consumed:0,line:[0;LINE],length:0,row:0,records:0,ready:false,weather:None,closing:None,closed:false} }
    pub(crate) fn progress(&self)->(u64,u64){(self.consumed as u64,self.records as u64)}

    pub(crate) fn step(&mut self,cx:&mut StepContext<'_>,source:&crate::snapshot::portable_weather::PortableWeather,output:&mut Option<WeatherData>)->Result<bool,OriginalTurnFailure>{
        if cx.should_yield() || cx.retained_grant().maximum_items==0 || cx.retained_grant().maximum_depth==0 {return Ok(false)}
        let text=&source.source;
        if !self.ready && self.chunk<text.chunks.len() {
            let lookup=text.chunks.get_source_step(self.chunk,cx.fuel_remaining());cx.consume_work(lookup.work);
            let Some(page)=lookup.result.map_err(|_|invalid("captured EPW page is missing"))? else{return Ok(false)};
            let bytes=page.as_bytes();
            let available=&bytes[self.offset..];
            let count=available.iter().position(|b|*b==b'\n').map_or(available.len(),|i|i+1).min(cx.retained_grant().maximum_copy_bytes).min(LINE-self.length);
            if count==0 {if self.length==LINE{return Err(invalid("captured EPW line exceeds its bound").into())}return Ok(false)}
            self.line[self.length..self.length+count].copy_from_slice(&available[..count]);self.length+=count;self.offset+=count;self.consumed+=count;
            if self.offset==bytes.len(){self.chunk+=1;self.offset=0;}
            paid(cx,count,0)?;
            if self.line[self.length-1]!=b'\n' && self.chunk<text.chunks.len(){return Ok(false)}
            self.ready=true;
            return Ok(false)
        } else if !self.ready && self.length==0 {
            if self.row<8 || self.weather.as_ref().is_none_or(|weather|weather.records.is_empty()){return Err(invalid("captured EPW has no weather records").into())}
            let demand=metadata::<Option<WeatherData>>();if !funds(cx.retained_grant(),demand){return Ok(false)}
            if output.is_some(){return Err(invalid("captured weather recipient is occupied").into())}
            *output=self.weather.take();paid(cx,demand.copy_bytes,0)?;return Ok(true)
        }
        let line=std::str::from_utf8(&self.line[..self.length]).map_err(|_|invalid("captured EPW line is not UTF-8"))?.trim_end_matches(['\r','\n']);
        let line=if self.row==0{line.strip_prefix('\u{feff}').unwrap_or(line)}else{line};
        if self.row==0 {
            let f=location_fields(line).ok_or_else(||invalid("captured EPW location is malformed"))?;let latitude_deg=number(f[6])?;let longitude_deg=number(f[7])?;let time_zone_hours=number(f[8])?;let elevation_m=number(f[9])?;let bytes=f[1].len();let demand=RetirementDemand{copy_bytes:bytes+size_of::<WeatherData>(),capacity_bytes:bytes,depth:1,..Default::default()};
            let admitted = birth(cx, demand, || {
                let mut location = allocate_exact_string(bytes)?;
                location.push_str(f[1]);
                Ok(location)
            }, |location| {
                self.weather=Some(WeatherData{calendar:WeatherCalendar::TypicalYear,location,latitude_deg,longitude_deg,time_zone_hours,elevation_m,records:Vec::new()});
            })?;
            if !admitted { return Ok(false); }
        } else if self.row<7 {
            let prefix=HEADER[self.row];
            if !line.starts_with(prefix){return Err(invalid("captured EPW header is malformed").into())}
        } else if self.row==7 {self.weather.as_mut().unwrap().calendar=calendar(line)?;}
        else if !line.trim().is_empty(){
            let weather=self.weather.as_mut().unwrap();
            if weather.records.len()>=HOURS{return Err(invalid("captured EPW exceeds one year").into())}
            if weather.records.capacity() == 0 {
                let demand = RetirementDemand { capacity_bytes: exact_vector_bytes::<WeatherRecord>(HOURS)?, ..metadata::<Vec<WeatherRecord>>() };
                birth(cx, demand, || allocate_exact_vector(HOURS), |records| weather.records = records)?;
                return Ok(false);
            }
            let demand=metadata::<WeatherRecord>();if !funds(cx.retained_grant(),demand){return Ok(false)}weather.records.push(record(line)?);self.records+=1;paid(cx,demand.copy_bytes,0)?;
        }
        self.row+=1;self.length=0;self.ready=false;cx.consume_fuel(1);Ok(false)
    }

    pub(crate) fn close_demands(&self)->Result<RetirementDemand,ValueError>{if let Some(close)=&self.closing{return if close.terminal_is_empty(){Ok(metadata::<Option<ControlledRetirement<WeatherData>>>())}else{close.selected_demand(4096)}}if self.weather.is_some(){return Ok(metadata::<(WeatherData,ControlledRetirement<WeatherData>)>())}Ok(metadata::<Option<PortableWeather>>())}
    pub(crate) fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<RetainedCloneProgress,OriginalTurnFailure>{let demand=self.close_demands()?;let before=cx.retained_progress();crate::sim_retirement::energy_effect_step(cx,demand,|effect|{if let Some(close)=self.closing.as_mut(){if !close.terminal_is_empty(){return crate::settled_step(close.step(4096,effect))}self.closing=None;self.closed=true;}else if let Some(weather)=self.weather.take(){match ControlledRetirement::new(weather){Ok(close)=>self.closing=Some(close),Err((error,weather))=>{self.weather=Some(weather);return Err(error)}}}else{self.closed=true;}crate::effect_move(effect,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})})?;let after=cx.retained_progress();Ok(RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes})}
    pub(crate) fn terminal_is_empty(&self)->bool{self.closed&&self.weather.is_none()&&self.closing.is_none()}
}
