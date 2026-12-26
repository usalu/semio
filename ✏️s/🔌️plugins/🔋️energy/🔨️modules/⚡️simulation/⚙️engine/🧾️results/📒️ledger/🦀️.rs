//! 📒️ The result ledger: one fixed-layout little-endian byte image of a run's published figures, written
//! one hour at a time into storage admitted once and read back through bounded reads.
//!
//! 🔗️ Layout: a 64-byte header, a directory (location, zones, meters, series, ignored output variables,
//! approximations, sizing basis), a summary block updated in place (monthly meter totals and peaks, monthly water
//! volumes, site peaks, zone statistics), the `f32` data block (one hourly column per meter, one column per
//! published series) and the face block (monthly scales and cumulative energies of every surface and window).

use crate::comfort::{pmv, ComfortInput};
pub use crate::meters::EndUse;
use crate::model::{Model, OutputReportFrequency, OutputVariableSpec};
use crate::props::rh_from_humidity_ratio;

pub const LEDGER_MAGIC: [u8; 4] = *b"ERS1";
pub const LEDGER_HEADER_BYTES: usize = 64;
/// 🧱️ The largest single read a consumer is asked to serve.
pub const LEDGER_READ_BYTES: usize = 64;
/// 🧱️ The bytes one end-use total is summed from: twelve months under every carrier.
pub const LEDGER_TOTAL_BYTES: usize = Carrier::ALL.len() * 12 * 8;
const SITE_PEAK_BYTES: usize = 12;
const BOOK_OFFSET_AT: usize = 44;
const SIZED_AT: usize = 48;
const FACES_AT: usize = 52;
/// 🗓️ Month slots per face: a year that starts inside a month touches thirteen.
pub const FACE_MONTH_SLOTS: usize = 13;
const FACE_BOUNDS_BYTES: usize = 4 * 16;
const FACE_SLOT_BYTES: usize = 4 * 4;
const ZONE_COUNTERS: usize = 9;
const ZONE_SUMMARY_BYTES: usize = 2 * SITE_PEAK_BYTES + 9 * 8 + ZONE_COUNTERS * 4 + ZONE_SIZING_BYTES;
const ZONE_ENVELOPE_AT: usize = 2 * SITE_PEAK_BYTES + 6 * 8;
/// 🧱️ Hourly facility columns: one per carrier, the heating and cooling loads delivered to zones, then
/// the electricity flows.
pub const LEDGER_COLUMNS: usize = Carrier::ALL.len() + Load::ALL.len() + Flow::ALL.len();
const BOOK_BYTES: usize = Carrier::ALL.len() * END_USES.len() * 12 * 8;
const COLUMN_SUMMARY_BYTES: usize = SITE_PEAK_BYTES + 12 * 8;
const SITE_ZONE: u16 = u16::MAX;
const UNMET_THRESHOLD_W: f64 = 1.0;
const COMFORT_PMV: f64 = 0.5;

/// ⛽️ What a booked energy flow is carried by. The ideal-loads carriers are thermal loads a fictitious
/// system met, not purchased fuels; EnergyPlus reports them as district heating and cooling.
///
/// 🔗️ Purchased energy of real equipment is booked with [`Ledger::book`] under the first five carriers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carrier {
    Electricity,
    NaturalGas,
    DistrictHeating,
    DistrictCooling,
    OtherFuel,
    IdealHeating,
    IdealCooling,
    OnSiteGeneration,
}

impl Carrier {
    pub const ALL: [Self; 8] = [Self::Electricity, Self::NaturalGas, Self::DistrictHeating, Self::DistrictCooling, Self::OtherFuel, Self::IdealHeating, Self::IdealCooling, Self::OnSiteGeneration];

    pub fn is_purchased(self) -> bool {
        matches!(self, Self::Electricity | Self::NaturalGas | Self::DistrictHeating | Self::DistrictCooling | Self::OtherFuel)
    }

    pub fn is_ideal_load(self) -> bool {
        matches!(self, Self::IdealHeating | Self::IdealCooling)
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// 🌡️ Thermal load delivered to zones, whatever supplied it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Heating,
    Cooling,
}

impl Load {
    pub const ALL: [Self; 2] = [Self::Heating, Self::Cooling];
}

/// 🔌️ Electricity exchanged with the grid and the batteries. None of it is consumption of the building:
/// import = consumption - generation + export + storage loss + change in stored energy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Import,
    Export,
    Charge,
    Discharge,
    StorageLoss,
    StoredChange,
}

impl Flow {
    pub const ALL: [Self; 6] = [Self::Import, Self::Export, Self::Charge, Self::Discharge, Self::StorageLoss, Self::StoredChange];

    fn column(self) -> usize {
        Carrier::ALL.len() + Load::ALL.len() + self as usize
    }
}

/// 🔢️ Stable wire codes of the end uses a meter column can name.
pub const END_USES: [EndUse; 14] = [EndUse::Heating, EndUse::Cooling, EndUse::InteriorLighting, EndUse::ExteriorLighting, EndUse::InteriorEquipment, EndUse::ExteriorEquipment, EndUse::Fans, EndUse::Pumps, EndUse::HeatRejection, EndUse::Humidification, EndUse::WaterSystems, EndUse::Refrigeration, EndUse::Dehumidification, EndUse::Generators];

pub fn end_use_code(end_use: EndUse) -> u8 {
    END_USES.iter().position(|candidate| *candidate == end_use).unwrap_or(END_USES.len()) as u8
}

/// 📈️ A published per-zone or site quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    AirTemperature,
    OperativeTemperature,
    Pmv,
    Heating,
    Cooling,
    InternalGains,
    OutdoorTemperature,
}

impl Quantity {
    pub const ALL: [Self; 7] = [Self::AirTemperature, Self::OperativeTemperature, Self::Pmv, Self::Heating, Self::Cooling, Self::InternalGains, Self::OutdoorTemperature];
    const DEFAULT_ZONE: [Self; 4] = [Self::AirTemperature, Self::OperativeTemperature, Self::Heating, Self::Cooling];

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    /// 🏷️ The EnergyPlus output variable names this quantity answers to.
    pub fn output_variable_names(self) -> &'static [&'static str] {
        match self {
            Self::AirTemperature => &["Zone Mean Air Temperature", "Zone Air Temperature"],
            Self::OperativeTemperature => &["Zone Operative Temperature"],
            Self::Pmv => &["Zone Thermal Comfort Fanger Model PMV"],
            Self::Heating => &["Zone Ideal Loads Supply Air Total Heating Energy", "Zone Air System Sensible Heating Energy", "Zone Air System Sensible Heating Rate"],
            Self::Cooling => &["Zone Ideal Loads Supply Air Total Cooling Energy", "Zone Air System Sensible Cooling Energy", "Zone Air System Sensible Cooling Rate"],
            Self::InternalGains => &["Zone Total Internal Total Heating Rate", "Zone Total Internal Total Heating Energy"],
            Self::OutdoorTemperature => &["Site Outdoor Air Drybulb Temperature"],
        }
    }
}

/// 🗓️ How many hours one published sample of a series covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Hour,
    Day,
    Month,
    Run,
}

impl Period {
    pub const ALL: [Self; 4] = [Self::Hour, Self::Day, Self::Month, Self::Run];

    pub fn from_frequency(frequency: OutputReportFrequency) -> Self {
        match frequency {
            OutputReportFrequency::Timestep | OutputReportFrequency::Hourly => Self::Hour,
            OutputReportFrequency::Daily => Self::Day,
            OutputReportFrequency::Monthly => Self::Month,
            OutputReportFrequency::RunPeriod => Self::Run,
        }
    }

    fn capacity(self, hours: u32) -> u32 {
        match self {
            Self::Hour => hours,
            Self::Day => hours.div_ceil(24),
            Self::Month => 13,
            Self::Run => 1,
        }
    }
}

/// 📈️ One series the ledger publishes; `zone` is an index into the zone directory, `None` for the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeriesSpec {
    pub quantity: Quantity,
    pub zone: Option<u16>,
    pub period: Period,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ZoneSpec {
    pub id: u32,
    pub name: String,
    pub floor_area_m2: f64,
    pub multiplier: u32,
    pub counts_floor_area: bool,
    pub ideal: bool,
}

/// ⚠️ Modelled content the run did not take at face value: the finding code, the entities it concerns,
/// whether it was ignored rather than approximated and the end uses whose figures it affects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approximation {
    pub code: String,
    pub entities: Vec<String>,
    pub ignored: bool,
    pub end_uses: u16,
}

impl Approximation {
    pub fn new(code: &str, ignored: bool, entities: Vec<String>) -> Self {
        Self { end_uses: affected_end_uses(code), code: code.to_string(), entities, ignored }
    }
}

/// 🎯️ Bit mask over [`END_USES`] of the figures a coverage finding makes approximate.
pub fn affected_end_uses(code: &str) -> u16 {
    use EndUse::{Cooling, Fans, Generators, Heating, InteriorEquipment, InteriorLighting, Pumps, Refrigeration, WaterSystems};
    let end_uses: &[EndUse] = match code {
        "space" | "space-list" | "sizing-object" => &[],
        "people" | "surface-multiplier" | "surface-other-side" | "window-frame" | "thermostat-throttle" | "setpoint-manager" | "shading-transmittance" | "adjacency-pair" | "airflow-network" | "thermal-enclosure" | "room-air-model" | "humidistat" | "zone-unconditioned-flag" | "zone-without-thermostat" | "fault" | "fault-without-target" | "ideal-loads-outdoor-air" => &[Heating, Cooling],
        "zone-equipment-fan-coil-inert" | "zone-equipment-as-electric-baseboard" | "air-loop" | "outdoor-air-system" => &[Heating, Cooling, Fans],
        "lighting-return-air" | "daylight-zone" => &[Heating, Cooling, InteriorLighting],
        "plant-loop" | "water" => &[Pumps],
        "ventilation-fan" => &[Fans],
        "service-hot-water" | "solar-thermal" => &[WaterSystems],
        "refrigeration" => &[Refrigeration],
        "electrical-load-center" => &[Generators],
        _ => &[Heating, Cooling, InteriorLighting, InteriorEquipment, Fans, Pumps, WaterSystems, Refrigeration, Generators],
    };
    end_uses.iter().fold(0, |mask, end_use| mask | 1 << end_use_code(*end_use))
}

const fn face_block_bytes(faces: usize) -> usize {
    FACE_BOUNDS_BYTES + faces * FACE_MONTH_SLOTS * FACE_SLOT_BYTES
}

/// 🗺️ Everything a ledger is admitted from.
#[derive(Clone, Debug, PartialEq)]
pub struct LedgerPlan {
    pub zones: Vec<ZoneSpec>,
    pub series: Vec<SeriesSpec>,
    pub ignored_outputs: Vec<String>,
    pub approximations: Vec<Approximation>,
    pub location: String,
    pub synthetic_weather: bool,
    pub start: (u16, u8, u8),
    pub hours: u32,
    /// 📐️ The sizing basis the run will publish design loads for.
    pub sizing: Option<SizingBasis>,
    /// 🧱️ Opaque surfaces plus windows, the rows of the face block.
    pub faces: u32,
}

impl LedgerPlan {
    /// 🗺️ Zones and the series the model's output variables ask for. `floor_areas_m2` follows `model.zones`.
    pub fn from_model(model: &Model, floor_areas_m2: &[f64], location: &str, synthetic_weather: bool, start: (u16, u8, u8), hours: u32) -> Self {
        let zones: Vec<ZoneSpec> = model
            .zones
            .iter()
            .enumerate()
            .map(|(index, zone)| ZoneSpec {
                id: zone.id.0,
                name: zone.name.clone(),
                floor_area_m2: floor_areas_m2.get(index).copied().unwrap_or(0.0),
                multiplier: zone.multiplier.max(1),
                counts_floor_area: zone.part_of_total_floor_area,
                ideal: model.ideal_loads.iter().any(|ideal| ideal.zone_id == zone.id),
            })
            .collect();
        let (series, ignored_outputs) = requested_series(&model.output_variables, &zones);
        let faces = (model.surfaces.len() + model.fenestrations.len()) as u32;
        Self { zones, series, ignored_outputs, approximations: Vec::new(), location: location.to_string(), synthetic_weather, start, hours, sizing: None, faces }
    }
}

/// 📈️ The series the model's output variables ask for. A model naming no known variable gets air and
/// operative temperature, heating and cooling of every zone and the outdoor temperature, hourly. Unknown
/// names and keys matching no zone are returned so a run can say it did not honour them.
pub fn requested_series(variables: &[OutputVariableSpec], zones: &[ZoneSpec]) -> (Vec<SeriesSpec>, Vec<String>) {
    let mut series: Vec<SeriesSpec> = Vec::new();
    let mut ignored = Vec::new();
    for variable in variables {
        let quantity = Quantity::ALL.into_iter().find(|quantity| quantity.output_variable_names().iter().any(|name| name.eq_ignore_ascii_case(&variable.name)));
        let Some(quantity) = quantity else {
            ignored.push(variable.name.clone());
            continue;
        };
        let period = Period::from_frequency(variable.reporting_frequency);
        let targets: Vec<Option<u16>> = if quantity == Quantity::OutdoorTemperature {
            vec![None]
        } else {
            let every = variable.key.is_empty() || variable.key == "*";
            zones.iter().enumerate().filter(|(_, zone)| every || zone.name.eq_ignore_ascii_case(&variable.key)).map(|(index, _)| Some(index as u16)).collect()
        };
        if targets.is_empty() {
            ignored.push(format!("{} [{}]", variable.name, variable.key));
        }
        for zone in targets {
            let spec = SeriesSpec { quantity, zone, period };
            if !series.contains(&spec) {
                series.push(spec);
            }
        }
    }
    if series.is_empty() {
        series.push(SeriesSpec { quantity: Quantity::OutdoorTemperature, zone: None, period: Period::Hour });
        for zone in 0..zones.len() as u16 {
            series.extend(Quantity::DEFAULT_ZONE.into_iter().map(|quantity| SeriesSpec { quantity, zone: Some(zone), period: Period::Hour }));
        }
    }
    (series, ignored)
}

/// 🏠️ One zone's completed hour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneHour {
    pub air_temperature_c: f64,
    pub radiant_temperature_c: f64,
    pub humidity_ratio: f64,
    pub pressure_pa: f64,
    pub heating_w: f64,
    pub cooling_w: f64,
    pub internal_gains_w: f64,
    pub convective_gains_w: f64,
    /// 🔥️ Heat the zone's own equipment delivered; what it bought for it is booked with [`Ledger::book`].
    pub equipment_heating_w: f64,
    /// ❄️ Heat the zone's own equipment removed.
    pub equipment_cooling_w: f64,
    pub unmet_heating_w: f64,
    pub unmet_cooling_w: f64,
    /// 🎚️ The thermostat setpoints of the hour, `None` for a zone without a thermostat.
    pub heating_setpoint_c: Option<f64>,
    pub cooling_setpoint_c: Option<f64>,
}

/// 😌️ The Fanger vote closer to neutral of a winter (1.0 clo) and a summer (0.5 clo) occupant at 1.1 met
/// and 0.1 m/s, the seasonless reading of ASHRAE 55.
pub fn comfort_vote(air_temperature_c: f64, radiant_temperature_c: f64, relative_humidity: f64) -> f64 {
    let vote = |clothing: f64| pmv(&ComfortInput { air_temp_c: air_temperature_c, mean_radiant_temp_c: radiant_temperature_c, air_speed_m_s: 0.1, relative_humidity, metabolic_rate_met: 1.1, clothing_insulation_clo: clothing, external_work_met: 0.0 });
    let (winter, summer) = (vote(1.0), vote(0.5));
    if winter * summer <= 0.0 {
        0.0
    } else if winter.abs() < summer.abs() {
        winter
    } else {
        summer
    }
}

/// 🗓️ `(month, day)` of the run hour `hour` counted from `start`.
pub fn date_of(start: (u16, u8, u8), hour: u32) -> (u16, u8, u8) {
    let (mut year, mut month, mut day) = start;
    for _ in 0..hour / 24 {
        day += 1;
        if day > days_in_month(year, month) {
            day = 1;
            month += 1;
            if month > 12 {
                month = 1;
                year += 1;
            }
        }
    }
    (year, month, day)
}

pub fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Offsets {
    book: usize,
    columns: usize,
    zones: usize,
    column_data: usize,
}

/// 📒️ The writer side: the byte image plus the running state of the hour and periods being filled.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    bytes: Vec<u8>,
    offsets: Offsets,
    zones: Vec<(u32, bool, Vec<usize>)>,
    series: Vec<(Quantity, Period, usize)>,
    site_series: Vec<usize>,
    hours: u32,
    current: Vec<f64>,
    month: u8,
    month_start: u32,
    months_elapsed: u32,
    envelope_j: Vec<[f64; 3]>,
    start: (u16, u8, u8),
    faces: usize,
    face_at: usize,
    month_closes: bool,
}

fn put_text(bytes: &mut Vec<u8>, text: &str) {
    let mut end = text.len().min(u16::MAX as usize);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    bytes.extend_from_slice(&(end as u16).to_le_bytes());
    bytes.extend_from_slice(&text.as_bytes()[..end]);
}

impl Ledger {
    /// 🧱️ The exact byte length a plan admits.
    pub fn extent(plan: &LedgerPlan) -> Option<usize> {
        let directory = plan.location.len()
            + 2
            + plan.zones.iter().map(|zone| 4 + 4 + 8 + 1 + 2 + zone.name.len()).sum::<usize>()
            + 8 * plan.series.len()
            + 2
            + plan.ignored_outputs.iter().map(|name| 2 + name.len()).sum::<usize>()
            + 2
            + plan.approximations.iter().map(|note| 3 + 2 + note.code.len() + 4 + note.entities.iter().map(|name| 2 + name.len()).sum::<usize>()).sum::<usize>()
            + sizing_basis_bytes(plan.sizing.as_ref());
        let summary = BOOK_BYTES + WATER_BYTES + LEDGER_COLUMNS * COLUMN_SUMMARY_BYTES + plan.zones.len() * ZONE_SUMMARY_BYTES;
        let samples = plan.series.iter().try_fold(LEDGER_COLUMNS.checked_mul(plan.hours as usize)?, |total, series| total.checked_add(series.period.capacity(plan.hours) as usize))?;
        let faces = (plan.faces as usize).checked_mul(FACE_MONTH_SLOTS * FACE_SLOT_BYTES)?.checked_add(FACE_BOUNDS_BYTES)?;
        LEDGER_HEADER_BYTES.checked_add(directory)?.checked_add(summary)?.checked_add(samples.checked_mul(4)?)?.checked_add(faces)
    }

    /// 🧱️ Admits the whole image once; `None` when the extent cannot be reserved.
    pub fn admit(plan: &LedgerPlan) -> Option<Self> {
        let total = Self::extent(plan)?;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(total).ok()?;
        bytes.extend_from_slice(&LEDGER_MAGIC);
        bytes.extend_from_slice(&u16::from(plan.synthetic_weather).to_le_bytes());
        bytes.extend_from_slice(&(plan.ignored_outputs.len() as u16).to_le_bytes());
        for word in [plan.hours, 0, u32::from(plan.start.0), u32::from(plan.start.1), u32::from(plan.start.2), plan.zones.len() as u32, LEDGER_COLUMNS as u32, plan.series.len() as u32, plan.approximations.len() as u32] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes.resize(LEDGER_HEADER_BYTES, 0);
        put_text(&mut bytes, &plan.location);
        for zone in &plan.zones {
            bytes.extend_from_slice(&zone.id.to_le_bytes());
            bytes.extend_from_slice(&zone.multiplier.to_le_bytes());
            bytes.extend_from_slice(&zone.floor_area_m2.to_le_bytes());
            bytes.push(u8::from(zone.counts_floor_area));
            put_text(&mut bytes, &zone.name);
        }
        let mut sample = 0usize;
        for series in &plan.series {
            bytes.push(series.quantity.code());
            bytes.push(series.period as u8);
            bytes.extend_from_slice(&series.zone.unwrap_or(SITE_ZONE).to_le_bytes());
            bytes.extend_from_slice(&series.period.capacity(plan.hours).to_le_bytes());
            sample += series.period.capacity(plan.hours) as usize;
        }
        for name in &plan.ignored_outputs {
            put_text(&mut bytes, name);
        }
        for note in &plan.approximations {
            bytes.extend_from_slice(&note.end_uses.to_le_bytes());
            bytes.push(u8::from(note.ignored));
            put_text(&mut bytes, &note.code);
            bytes.extend_from_slice(&(note.entities.len() as u32).to_le_bytes());
            for name in &note.entities {
                put_text(&mut bytes, name);
            }
        }
        encode_sizing_basis(plan.sizing.as_ref(), &mut bytes);
        let book = bytes.len() + 4;
        bytes.extend_from_slice(&0u32.to_le_bytes());
        let columns = book + BOOK_BYTES + WATER_BYTES;
        let zones = columns + LEDGER_COLUMNS * COLUMN_SUMMARY_BYTES;
        let column_data = zones + plan.zones.len() * ZONE_SUMMARY_BYTES;
        let series_data = column_data + LEDGER_COLUMNS * plan.hours as usize * 4;
        let face_at = series_data + sample * 4;
        let total = face_at + face_block_bytes(plan.faces as usize);
        bytes.try_reserve_exact(total.saturating_sub(bytes.len())).ok()?;
        bytes.resize(total, 0);
        bytes[book - 4..book].copy_from_slice(&(book as u32).to_le_bytes());
        bytes[BOOK_OFFSET_AT..BOOK_OFFSET_AT + 4].copy_from_slice(&(book as u32).to_le_bytes());
        bytes[FACES_AT..FACES_AT + 4].copy_from_slice(&plan.faces.to_le_bytes());
        bytes[FACES_AT + 4..FACES_AT + 8].copy_from_slice(&(face_at as u32).to_le_bytes());
        for (field, bound) in bytes[face_at..face_at + FACE_BOUNDS_BYTES].chunks_exact_mut(8).enumerate() {
            bound.copy_from_slice(&if field % 2 == 0 { f64::INFINITY } else { f64::NEG_INFINITY }.to_le_bytes());
        }
        for index in 0..plan.zones.len() {
            let record = zones + index * ZONE_SUMMARY_BYTES + 2 * SITE_PEAK_BYTES;
            bytes[record..record + 8].copy_from_slice(&f64::INFINITY.to_le_bytes());
            bytes[record + 8..record + 16].copy_from_slice(&f64::NEG_INFINITY.to_le_bytes());
        }
        let mut zone_series: Vec<(u32, bool, Vec<usize>)> = plan.zones.iter().map(|zone| (zone.multiplier, zone.ideal, Vec::new())).collect();
        let mut series = Vec::with_capacity(plan.series.len());
        let mut site_series = Vec::new();
        let mut offset = series_data;
        for (index, spec) in plan.series.iter().enumerate() {
            series.push((spec.quantity, spec.period, offset));
            offset += spec.period.capacity(plan.hours) as usize * 4;
            match spec.zone.and_then(|zone| zone_series.get_mut(usize::from(zone))) {
                Some(zone) => zone.2.push(index),
                None => site_series.push(index),
            }
        }
        Some(Self {
            bytes,
            offsets: Offsets { book, columns, zones, column_data },
            zones: zone_series,
            series,
            site_series,
            hours: plan.hours,
            current: vec![0.0; LEDGER_COLUMNS],
            month: 0,
            month_start: 0,
            months_elapsed: 0,
            envelope_j: vec![[0.0; 3]; plan.zones.len()],
            start: plan.start,
            faces: plan.faces as usize,
            face_at,
            month_closes: false,
        })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// 📤️ Hands the image over once nothing more will be written to it.
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub fn hours_filled(&self) -> u32 {
        self.bytes.get(12..16).map_or(0, |word| u32::from_le_bytes(word.try_into().unwrap_or_default()))
    }

    pub fn is_ideal(&self, zone: usize) -> bool {
        self.zones.get(zone).is_some_and(|zone| zone.1)
    }

    fn f64_at(&self, offset: usize) -> f64 {
        f64::from_le_bytes(self.bytes[offset..offset + 8].try_into().unwrap_or_default())
    }

    fn f32_at(&self, offset: usize) -> f32 {
        f32::from_le_bytes(self.bytes[offset..offset + 4].try_into().unwrap_or_default())
    }

    fn set_f64(&mut self, offset: usize, value: f64) {
        self.bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn add_f64(&mut self, offset: usize, value: f64) {
        self.set_f64(offset, self.f64_at(offset) + value);
    }

    fn count(&mut self, offset: usize, happened: bool) {
        let value = u32::from_le_bytes(self.bytes[offset..offset + 4].try_into().unwrap_or_default()) + u32::from(happened);
        self.bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn peak(&mut self, offset: usize, watts: f64, hour: u32) {
        if watts > self.f64_at(offset) {
            self.set_f64(offset, watts);
            self.bytes[offset + 8..offset + 12].copy_from_slice(&hour.to_le_bytes());
        }
    }

    /// 🕐️ Opens the next run hour, falling in calendar `month` (1 to 12).
    pub fn begin_hour(&mut self, month: u8, outdoor_temperature_c: f64) {
        let hour = self.hours_filled();
        if hour >= self.hours {
            return;
        }
        if self.month != month {
            if self.month != 0 {
                self.months_elapsed += 1;
            }
            self.month = month;
            self.month_start = hour;
        }
        self.month_closes = hour + 1 >= self.hours || (hour % 24 == 23 && date_of(self.start, hour + 1).1 != month);
        self.current.iter_mut().for_each(|value| *value = 0.0);
        for index in 0..self.site_series.len() {
            self.sample(self.site_series[index], outdoor_temperature_c);
        }
    }

    fn sample(&mut self, series: usize, value: f64) {
        let hour = self.hours_filled();
        let (_, period, base) = self.series[series];
        let (slot, within) = match period {
            Period::Hour => (hour, 0),
            Period::Day => (hour / 24, hour % 24),
            Period::Month => (self.months_elapsed, hour - self.month_start),
            Period::Run => (0, hour),
        };
        let offset = base + slot as usize * 4;
        let Some(target) = self.bytes.get_mut(offset..offset + 4) else { return };
        let previous = f64::from(f32::from_le_bytes([target[0], target[1], target[2], target[3]]));
        let mean = if within == 0 { value } else { previous + (value - previous) / f64::from(within + 1) };
        target.copy_from_slice(&(mean as f32).to_le_bytes());
    }

    /// ⚡️ Books a mean power of the open hour under a carrier and an end use, zone multipliers already
    /// applied. This is the one input for energy real equipment purchases.
    pub fn book(&mut self, carrier: Carrier, end_use: EndUse, watts: f64) {
        let hour = self.hours_filled();
        let end_use = usize::from(end_use_code(end_use));
        if hour >= self.hours || self.month == 0 || end_use >= END_USES.len() || watts == 0.0 {
            return;
        }
        self.current[carrier.index()] += watts;
        let offset = self.offsets.book + ((carrier.index() * END_USES.len() + end_use) * 12 + usize::from(self.month - 1)) * 8;
        self.add_f64(offset, watts / 1000.0);
    }

    /// 🔌️ Records a mean power of the open hour exchanged with the grid or the batteries, building-wide.
    pub fn record_flow(&mut self, flow: Flow, watts: f64) {
        if self.hours_filled() < self.hours {
            self.current[flow.column()] += watts;
        }
    }

    /// 🏠️ Records one zone's open hour: its series and statistics, the loads delivered to it. What the zone
    /// bought is booked with [`Self::book`]. A zone with an ideal loads system books the
    /// load its own equipment did not cover as an ideal load, never as a fuel.
    pub fn record_zone(&mut self, zone: usize, hour_values: ZoneHour) {
        let hour = self.hours_filled();
        if hour >= self.hours || zone >= self.zones.len() {
            return;
        }
        let multiplier = f64::from(self.zones[zone].0.max(1));
        let relative_humidity = rh_from_humidity_ratio(hour_values.air_temperature_c, hour_values.humidity_ratio, hour_values.pressure_pa.max(1.0));
        let operative = 0.5 * (hour_values.air_temperature_c + hour_values.radiant_temperature_c);
        let vote = comfort_vote(hour_values.air_temperature_c, hour_values.radiant_temperature_c, relative_humidity);
        for position in 0..self.zones[zone].2.len() {
            let series = self.zones[zone].2[position];
            let value = match self.series[series].0 {
                Quantity::AirTemperature => hour_values.air_temperature_c,
                Quantity::OperativeTemperature => operative,
                Quantity::Pmv => vote,
                Quantity::Heating => hour_values.heating_w,
                Quantity::Cooling => hour_values.cooling_w,
                Quantity::InternalGains => hour_values.internal_gains_w,
                Quantity::OutdoorTemperature => continue,
            };
            self.sample(series, value);
        }
        let heating = Carrier::ALL.len();
        self.current[heating] += hour_values.heating_w * multiplier;
        self.current[heating + 1] += hour_values.cooling_w * multiplier;
        if self.zones[zone].1 {
            self.book(Carrier::IdealHeating, EndUse::Heating, (hour_values.heating_w - hour_values.equipment_heating_w).max(0.0) * multiplier);
            self.book(Carrier::IdealCooling, EndUse::Cooling, (hour_values.cooling_w - hour_values.equipment_cooling_w).max(0.0) * multiplier);
        }
        let record = self.offsets.zones + zone * ZONE_SUMMARY_BYTES;
        self.peak(record, hour_values.heating_w, hour);
        self.peak(record + SITE_PEAK_BYTES, hour_values.cooling_w, hour);
        let range = record + 2 * SITE_PEAK_BYTES;
        self.set_f64(range, self.f64_at(range).min(hour_values.air_temperature_c));
        self.set_f64(range + 8, self.f64_at(range + 8).max(hour_values.air_temperature_c));
        self.add_f64(range + 16, hour_values.heating_w / 1000.0);
        self.add_f64(range + 24, hour_values.cooling_w / 1000.0);
        self.add_f64(range + 32, hour_values.internal_gains_w / 1000.0);
        self.add_f64(range + 40, hour_values.convective_gains_w / 1000.0);
        let counters = record + ZONE_ENVELOPE_AT + 3 * 8;
        let [below, above] = setpoint_misses(hour_values.air_temperature_c, hour_values.heating_setpoint_c, hour_values.cooling_setpoint_c);
        for (index, happened) in [
            vote.abs() <= COMFORT_PMV,
            vote > COMFORT_PMV,
            vote < -COMFORT_PMV,
            hour_values.unmet_heating_w > UNMET_THRESHOLD_W,
            hour_values.unmet_cooling_w > UNMET_THRESHOLD_W,
            hour_values.air_temperature_c > 32.0,
            hour_values.air_temperature_c < 10.0,
            below,
            above,
        ]
        .into_iter()
        .enumerate()
        {
            self.count(counters + index * 4, happened);
        }
    }

    /// 📐️ Records the design loads of the next zone, in directory order.
    pub fn record_sizing(&mut self, zone: usize, sizing: ZoneSizing) {
        if zone >= self.zones.len() {
            return;
        }
        let at = self.offsets.zones + (zone + 1) * ZONE_SUMMARY_BYTES - ZONE_SIZING_BYTES;
        self.bytes[at..at + ZONE_SIZING_BYTES].copy_from_slice(&sizing.to_bytes());
        self.bytes[SIZED_AT..SIZED_AT + 4].copy_from_slice(&(zone as u32 + 1).to_le_bytes());
    }

    /// 🧱️ Stores one face's cumulative energies in J for the open month; a closing month widens the scales.
    pub fn record_face(&mut self, face: usize, joules: [f64; 4]) {
        let slot = self.months_elapsed as usize;
        if self.month == 0 || face >= self.faces || slot >= FACE_MONTH_SLOTS {
            return;
        }
        let at = self.face_at + FACE_BOUNDS_BYTES + (face * FACE_MONTH_SLOTS + slot) * FACE_SLOT_BYTES;
        for (field, joules) in joules.into_iter().enumerate() {
            let total = (joules / 3_600_000.0) as f32;
            let at = at + field * 4;
            self.bytes[at..at + 4].copy_from_slice(&total.to_le_bytes());
            if self.month_closes {
                let before = if slot == 0 { 0.0 } else { self.f32_at(at - FACE_SLOT_BYTES) };
                let value = f64::from(total) - f64::from(before);
                let bound = self.face_at + field * 16;
                self.set_f64(bound, self.f64_at(bound).min(value));
                self.set_f64(bound + 8, self.f64_at(bound + 8).max(value));
            }
        }
    }

    /// 🧱️ Adds one envelope face's run-period energies in J to its zone: heat from zone air into the face,
    /// heat from the face into zone air and solar transmitted into the zone. Published by [`Self::commit_envelope`].
    pub fn add_envelope(&mut self, zone: usize, loss_j: f64, gain_j: f64, solar_j: f64) {
        if let Some(total) = self.envelope_j.get_mut(zone) {
            total[0] += loss_j;
            total[1] += gain_j;
            total[2] += solar_j;
        }
    }

    /// 🧱️ Publishes the envelope totals gathered since the last commit, one zone per call; `true` once all are written.
    pub fn commit_envelope(&mut self, zone: usize) -> bool {
        let Some(total) = self.envelope_j.get_mut(zone).map(std::mem::take) else { return true };
        let record = self.offsets.zones + zone * ZONE_SUMMARY_BYTES + ZONE_ENVELOPE_AT;
        for (index, joules) in total.into_iter().enumerate() {
            self.set_f64(record + index * 8, joules / 3_600_000.0);
        }
        false
    }

    /// ✅️ Closes the open hour: the hourly columns with their monthly totals and peaks.
    pub fn end_hour(&mut self) {
        let hour = self.hours_filled();
        if hour >= self.hours || self.month == 0 {
            return;
        }
        for column in 0..LEDGER_COLUMNS {
            let watts = self.current[column];
            let offset = self.offsets.column_data + (column * self.hours as usize + hour as usize) * 4;
            self.bytes[offset..offset + 4].copy_from_slice(&(watts as f32).to_le_bytes());
            let record = self.offsets.columns + column * COLUMN_SUMMARY_BYTES;
            self.peak(record, watts, hour);
            self.add_f64(record + SITE_PEAK_BYTES + usize::from(self.month - 1) * 8, watts / 1000.0);
        }
        self.bytes[12..16].copy_from_slice(&(hour + 1).to_le_bytes());
    }

    /// ⚡️ Electricity consumed over the filled hours.
    pub fn facility_electricity_kwh(&self) -> f64 {
        carrier_kwh(&self.bytes, Carrier::Electricity)
    }
}

/// 📖️ One booked total of an image in constant time, zero for anything that is not a ledger.
fn booked_kwh(image: &[u8], carrier: Carrier, end_use: usize) -> f64 {
    let book = image.get(BOOK_OFFSET_AT..BOOK_OFFSET_AT + 4).and_then(|word| word.try_into().ok()).map_or(0, |word| u32::from_le_bytes(word) as usize);
    let start = book + (carrier.index() * END_USES.len() + end_use) * 12 * 8;
    match image.get(start..start + 12 * 8) {
        Some(months) if image.starts_with(&LEDGER_MAGIC) && book >= LEDGER_HEADER_BYTES => months.chunks_exact(8).map(|month| f64::from_le_bytes(month.try_into().unwrap_or_default())).sum(),
        _ => 0.0,
    }
}

/// ⚡️ Everything booked under one carrier.
pub fn carrier_kwh(image: &[u8], carrier: Carrier) -> f64 {
    (0..END_USES.len()).map(|end_use| booked_kwh(image, carrier, end_use)).sum()
}

/// 🧾️ Purchased and ideal-load energy of one end use, the figure the summary states for it.
pub fn end_use_kwh(image: &[u8], end_use: EndUse) -> f64 {
    let end_use = usize::from(end_use_code(end_use));
    Carrier::ALL.into_iter().filter(|carrier| *carrier != Carrier::OnSiteGeneration && end_use < END_USES.len()).map(|carrier| booked_kwh(image, carrier, end_use)).sum()
}

#[path = "📐️sizing-basis/🦀️.rs"]
mod sizing_basis;
pub use sizing_basis::*;

#[path = "🎯️setpoint-band/🦀️.rs"]
mod setpoint_band;
pub use setpoint_band::*;

#[path = "🚰️water-volume/🦀️.rs"]
mod water_volume;
pub use water_volume::*;

#[path = "🌿️factors/🦀️.rs"]
mod factors;
pub use factors::*;

#[path = "👁️view/🦀️.rs"]
mod view;
pub use view::*;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
