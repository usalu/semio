//! 👁️ The ledger's reader: bounded reads into plain figures, and the annual, monthly and peak arithmetic
//! every consumer (window, export, comparison) shares so no two of them can disagree.

use super::*;

/// 🧱️ A byte image served in reads of at most [`LEDGER_READ_BYTES`].
pub trait LedgerSource {
    fn len(&self) -> usize;
    fn read(&self, offset: usize, target: &mut [u8]) -> bool;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl LedgerSource for &[u8] {
    fn len(&self) -> usize {
        <[u8]>::len(self)
    }

    fn read(&self, offset: usize, target: &mut [u8]) -> bool {
        offset.checked_add(target.len()).and_then(|end| self.get(offset..end)).map(|source| target.copy_from_slice(source)).is_some()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Peak {
    pub watts: f64,
    pub hour: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeterFigures {
    pub carrier: Carrier,
    pub end_use: EndUse,
    pub monthly_kwh: [f64; 12],
}

impl MeterFigures {
    pub fn annual_kwh(&self) -> f64 {
        self.monthly_kwh.iter().sum()
    }
}

/// 🧱️ One hourly facility column: its monthly totals and its highest hourly mean power.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColumnFigures {
    pub monthly_kwh: [f64; 12],
    pub peak: Peak,
}

impl ColumnFigures {
    pub fn annual_kwh(&self) -> f64 {
        self.monthly_kwh.iter().sum()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ZoneFigures {
    pub spec: ZoneSpec,
    pub heating_peak: Peak,
    pub cooling_peak: Peak,
    pub minimum_temperature_c: f64,
    pub maximum_temperature_c: f64,
    pub heating_kwh: f64,
    pub cooling_kwh: f64,
    pub internal_gains_kwh: f64,
    pub convective_gains_kwh: f64,
    pub surface_loss_kwh: f64,
    pub surface_gain_kwh: f64,
    pub solar_kwh: f64,
    pub comfort_hours: u32,
    pub warm_hours: u32,
    pub cold_hours: u32,
    pub unmet_heating_hours: u32,
    pub unmet_cooling_hours: u32,
    pub hours_above_32c: u32,
    pub hours_below_10c: u32,
    pub below_heating_setpoint_hours: u32,
    pub above_cooling_setpoint_hours: u32,
    /// 📐️ `None` until the run has sized this zone.
    pub sizing: Option<ZoneSizing>,
}

impl ZoneFigures {
    /// ⚖️ Heat in kWh that the stated flows do not explain, given to outdoor air exchange and storage: heating
    /// less cooling, plus convective gains and the heat from the inside surfaces, less the heat into them.
    pub fn air_balance_remainder_kwh(&self) -> f64 {
        self.heating_kwh - self.cooling_kwh + self.convective_gains_kwh + self.surface_gain_kwh - self.surface_loss_kwh
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SeriesFigures {
    pub spec: SeriesSpec,
    offset: usize,
    capacity: u32,
}

/// 📋️ Everything a ledger states except the sample columns, which are read on demand.
#[derive(Clone, Debug, PartialEq)]
pub struct LedgerFigures {
    pub location: String,
    pub synthetic_weather: bool,
    pub start: (u16, u8, u8),
    pub hours: u32,
    pub hours_filled: u32,
    pub zones: Vec<ZoneFigures>,
    pub meters: Vec<MeterFigures>,
    columns: Vec<ColumnFigures>,
    pub series: Vec<SeriesFigures>,
    pub ignored_outputs: Vec<String>,
    pub approximations: Vec<Approximation>,
    pub sizing_basis: Option<SizingBasis>,
    /// 🚰️ Water drawn per calendar month.
    pub water_monthly_m3: [f64; 12],
    column_data: usize,
}

struct Cursor<'a, S: LedgerSource> {
    source: &'a S,
    offset: usize,
}

impl<S: LedgerSource> Cursor<'_, S> {
    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        let mut bytes = [0; N];
        self.source.read(self.offset, &mut bytes).then(|| self.offset += N)?;
        Some(bytes)
    }

    fn u8(&mut self) -> Option<u8> {
        self.array::<1>().map(|bytes| bytes[0])
    }

    fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn f64(&mut self) -> Option<f64> {
        self.array().map(f64::from_le_bytes)
    }

    fn peak(&mut self) -> Option<Peak> {
        Some(Peak { watts: self.f64()?, hour: self.u32()? })
    }

    fn text(&mut self) -> Option<String> {
        let length = usize::from(self.u16()?);
        if length > self.source.len() {
            return None;
        }
        let mut bytes = vec![0; length];
        for chunk in bytes.chunks_mut(LEDGER_READ_BYTES) {
            self.source.read(self.offset, chunk).then_some(())?;
            self.offset += chunk.len();
        }
        String::from_utf8(bytes).ok()
    }
}

impl LedgerFigures {
    /// 📋️ `None` for anything that is not a complete ledger image.
    pub fn read<S: LedgerSource>(source: &S) -> Option<Self> {
        let mut cursor = Cursor { source, offset: 0 };
        if cursor.array::<4>()? != LEDGER_MAGIC {
            return None;
        }
        let synthetic_weather = cursor.u16()? & 1 != 0;
        let ignored = usize::from(cursor.u16()?);
        let hours = cursor.u32()?;
        let hours_filled = cursor.u32()?.min(hours);
        let start = super::date::ledger_start(cursor.u32()?, cursor.u32()?, cursor.u32()?, hours)?;
        let zone_count = cursor.u32()? as usize;
        if cursor.u32()? as usize != LEDGER_COLUMNS {
            return None;
        }
        let series_count = cursor.u32()? as usize;
        let note_count = cursor.u32()? as usize;
        if [zone_count, series_count, note_count].into_iter().any(|count| count > source.len()) {
            return None;
        }
        cursor.offset = SIZED_AT;
        let sized = cursor.u32()? as usize;
        let faces = cursor.u32()? as usize;
        if faces > source.len() {
            return None;
        }
        cursor.offset = LEDGER_HEADER_BYTES;
        let location = cursor.text()?;
        let mut zones = Vec::with_capacity(zone_count);
        for _ in 0..zone_count {
            let id = cursor.u32()?;
            let multiplier = cursor.u32()?;
            let floor_area_m2 = cursor.f64()?;
            let counts_floor_area = cursor.u8()? != 0;
            zones.push(ZoneSpec { id, name: cursor.text()?, floor_area_m2, multiplier, counts_floor_area, ideal: false });
        }
        let mut described = Vec::with_capacity(series_count);
        for _ in 0..series_count {
            let quantity = Quantity::from_code(cursor.u8()?)?;
            let period = *Period::ALL.get(usize::from(cursor.u8()?))?;
            let zone = Some(cursor.u16()?).filter(|zone| *zone != SITE_ZONE);
            described.push((SeriesSpec { quantity, zone, period }, cursor.u32()?));
        }
        let ignored_outputs = (0..ignored).map(|_| cursor.text()).collect::<Option<Vec<_>>>()?;
        let mut approximations = Vec::with_capacity(note_count);
        for _ in 0..note_count {
            let end_uses = cursor.u16()?;
            let ignored = cursor.u8()? != 0;
            let code = cursor.text()?;
            let count = cursor.u32()? as usize;
            let entities = (0..count).map(|_| cursor.text()).collect::<Option<Vec<_>>>()?;
            approximations.push(Approximation { end_uses, ignored, code, entities });
        }
        let sizing_basis = decode_sizing_basis(source, &mut cursor.offset)?;
        cursor.offset = cursor.u32()? as usize;
        let mut meters = Vec::new();
        for carrier in Carrier::ALL {
            for end_use in END_USES {
                let mut monthly_kwh = [0.0; 12];
                for month in &mut monthly_kwh {
                    *month = cursor.f64()?;
                }
                if monthly_kwh.iter().any(|kwh| *kwh != 0.0) {
                    meters.push(MeterFigures { carrier, end_use, monthly_kwh });
                }
            }
        }
        let mut water_monthly_m3 = [0.0; 12];
        for month in &mut water_monthly_m3 {
            *month = cursor.f64()?;
        }
        let mut columns = Vec::with_capacity(LEDGER_COLUMNS);
        for _ in 0..LEDGER_COLUMNS {
            let peak = cursor.peak()?;
            let mut monthly_kwh = [0.0; 12];
            for month in &mut monthly_kwh {
                *month = cursor.f64()?;
            }
            columns.push(ColumnFigures { monthly_kwh, peak });
        }
        let zones = zones
            .into_iter()
            .enumerate()
            .map(|(index, spec)| {
                let heating_peak = cursor.peak()?;
                let cooling_peak = cursor.peak()?;
                let minimum_temperature_c = cursor.f64()?;
                let maximum_temperature_c = cursor.f64()?;
                let heating_kwh = cursor.f64()?;
                let cooling_kwh = cursor.f64()?;
                let internal_gains_kwh = cursor.f64()?;
                let convective_gains_kwh = cursor.f64()?;
                let surface_loss_kwh = cursor.f64()?;
                let surface_gain_kwh = cursor.f64()?;
                let solar_kwh = cursor.f64()?;
                let mut figures = ZoneFigures {
                    spec,
                    heating_peak,
                    cooling_peak,
                    minimum_temperature_c,
                    maximum_temperature_c,
                    heating_kwh,
                    cooling_kwh,
                    internal_gains_kwh,
                    convective_gains_kwh,
                    surface_loss_kwh,
                    surface_gain_kwh,
                    solar_kwh,
                    comfort_hours: cursor.u32()?,
                    warm_hours: cursor.u32()?,
                    cold_hours: cursor.u32()?,
                    unmet_heating_hours: cursor.u32()?,
                    unmet_cooling_hours: cursor.u32()?,
                    hours_above_32c: cursor.u32()?,
                    hours_below_10c: cursor.u32()?,
                    below_heating_setpoint_hours: cursor.u32()?,
                    above_cooling_setpoint_hours: cursor.u32()?,
                    sizing: None,
                };
                let loads = ZoneSizing::from_bytes(cursor.array()?);
                figures.sizing = (index < sized).then_some(loads);
                Some(figures)
            })
            .collect::<Option<Vec<_>>>()?;
        let column_data = cursor.offset;
        let mut offset = column_data.checked_add(LEDGER_COLUMNS.checked_mul(hours as usize)?.checked_mul(4)?)?;
        let mut series = Vec::with_capacity(series_count);
        for (spec, capacity) in described {
            series.push(SeriesFigures { spec, offset, capacity });
            offset = offset.checked_add((capacity as usize).checked_mul(4)?)?;
        }
        (offset.checked_add(face_block_bytes(faces))? == source.len()).then_some(Self { location, synthetic_weather, start, hours, hours_filled, zones, meters, columns, series, ignored_outputs, approximations, sizing_basis, water_monthly_m3, column_data })
    }

    /// 📈️ Samples of one column, read in bounded chunks.
    fn column<S: LedgerSource>(source: &S, offset: usize, count: usize) -> Vec<f64> {
        let mut values = Vec::with_capacity(count);
        let mut chunk = [0u8; LEDGER_READ_BYTES];
        while values.len() < count {
            let taken = (count - values.len()).min(LEDGER_READ_BYTES / 4);
            if !source.read(offset + values.len() * 4, &mut chunk[..taken * 4]) {
                break;
            }
            values.extend(chunk[..taken * 4].chunks_exact(4).map(|word| f64::from(f32::from_le_bytes([word[0], word[1], word[2], word[3]]))));
        }
        values
    }

    pub fn carrier(&self, carrier: Carrier) -> ColumnFigures {
        self.columns.get(carrier as usize).copied().unwrap_or_default()
    }

    pub fn load(&self, load: Load) -> ColumnFigures {
        self.columns.get(Carrier::ALL.len() + load as usize).copied().unwrap_or_default()
    }

    /// 🔌️ One electricity flow with its monthly totals and highest hourly mean.
    pub fn flow(&self, flow: Flow) -> ColumnFigures {
        self.columns.get(flow.column()).copied().unwrap_or_default()
    }

    pub fn flow_hours<S: LedgerSource>(&self, source: &S, flow: Flow) -> Vec<f64> {
        self.flow_hours_in(source, flow, 0..self.hours_filled)
    }

    /// 🚰️ The selected range of hourly mean flow power in W.
    pub fn flow_hours_in<S: LedgerSource>(&self, source: &S, flow: Flow, hours: std::ops::Range<u32>) -> Vec<f64> {
        self.hours_of(source, flow.column(), hours)
    }

    /// ⚡️ Hourly mean power in W booked under one carrier.
    pub fn carrier_hours<S: LedgerSource>(&self, source: &S, carrier: Carrier) -> Vec<f64> {
        self.carrier_hours_in(source, carrier, 0..self.hours_filled)
    }

    /// 🛢️ The selected range of hourly mean power in W for one carrier.
    pub fn carrier_hours_in<S: LedgerSource>(&self, source: &S, carrier: Carrier, hours: std::ops::Range<u32>) -> Vec<f64> {
        self.hours_of(source, carrier as usize, hours)
    }

    /// 🌡️ Hourly mean thermal load in W delivered to all zones.
    pub fn load_hours<S: LedgerSource>(&self, source: &S, load: Load) -> Vec<f64> {
        self.load_hours_in(source, load, 0..self.hours_filled)
    }

    /// ♨️ The selected range of hourly mean thermal load in W.
    pub fn load_hours_in<S: LedgerSource>(&self, source: &S, load: Load, hours: std::ops::Range<u32>) -> Vec<f64> {
        self.hours_of(source, Carrier::ALL.len() + load as usize, hours)
    }

    fn hours_of<S: LedgerSource>(&self, source: &S, column: usize, hours: std::ops::Range<u32>) -> Vec<f64> {
        let offset = self.column_data + column * self.hours as usize * 4;
        Self::column_range(source, offset, self.hours_filled as usize, hours.start as usize..hours.end as usize)
    }

    fn column_range<S: LedgerSource>(source: &S, offset: usize, available: usize, range: std::ops::Range<usize>) -> Vec<f64> {
        let start = range.start;
        let end = range.end.min(available);
        if start >= end { return Vec::new(); }
        Self::column(source, offset + start * 4, end - start)
    }

    /// 📅️ How many samples of a series carry data.
    pub fn series_len(&self, series: usize) -> usize {
        let Some(figures) = self.series.get(series) else { return 0 };
        let filled = self.hours_filled;
        let length = match figures.spec.period {
            Period::Hour => filled,
            Period::Day => filled.div_ceil(24),
            Period::Month => self.months().len() as u32,
            Period::Run => u32::from(filled > 0),
        };
        length.min(figures.capacity) as usize
    }

    pub fn series_values<S: LedgerSource>(&self, source: &S, series: usize) -> Vec<f64> {
        self.series_values_in(source, series, 0..usize::MAX)
    }

    /// 🔢️ The original values in the requested sample-index range at this series' cadence.
    pub fn series_values_in<S: LedgerSource>(&self, source: &S, series: usize, range: std::ops::Range<usize>) -> Vec<f64> {
        let Some(figures) = self.series.get(series) else { return Vec::new() };
        Self::column_range(source, figures.offset, self.series_len(series), range)
    }

    /// 🗓️ `(calendar month, first run hour, hour count)` of every month the filled hours touch.
    pub fn months(&self) -> Vec<(u8, u32, u32)> {
        let mut months: Vec<(u8, u32, u32)> = Vec::new();
        let mut hour = 0;
        while hour < self.hours_filled {
            let (year, month, day) = date_of(self.start, hour);
            let count = (u32::from(days_in_month(year, month) - day + 1) * 24).min(self.hours_filled - hour);
            months.push((month, hour, count));
            hour += count;
        }
        months
    }

    /// 📐️ Floor area of the zones that count towards it, multipliers applied.
    pub fn floor_area_m2(&self) -> f64 {
        self.zones.iter().filter(|zone| zone.spec.counts_floor_area).map(|zone| zone.spec.floor_area_m2 * f64::from(zone.spec.multiplier)).sum()
    }

    /// ⛽️ Energy consumption by fuel and electricity in kWh. Ideal loads are loads, not fuels, and are not listed.
    pub fn fuels_kwh(&self) -> Vec<(Carrier, f64)> {
        Carrier::ALL.into_iter().filter(|carrier| carrier.is_purchased()).map(|carrier| (carrier, self.carrier(carrier).annual_kwh())).filter(|(_, kwh)| *kwh != 0.0).collect()
    }

    /// 🧾️ Purchased and ideal-load energy by end use in kWh.
    pub fn end_uses_kwh(&self) -> Vec<(EndUse, f64)> {
        END_USES
            .into_iter()
            .filter_map(|end_use| {
                let mut meters = self.meters.iter().filter(|meter| meter.end_use == end_use && meter.carrier != Carrier::OnSiteGeneration).peekable();
                meters.peek()?;
                Some((end_use, meters.map(|meter| meter.monthly_kwh.iter().sum::<f64>()).sum()))
            })
            .collect()
    }

    pub fn generation_kwh(&self) -> f64 {
        self.carrier(Carrier::OnSiteGeneration).annual_kwh()
    }

    pub fn consumed_energy_kwh(&self) -> f64 {
        self.fuels_kwh().iter().map(|(_, kwh)| kwh).sum()
    }

    pub fn ideal_load_energy_kwh(&self) -> f64 {
        Carrier::ALL.into_iter().filter(|carrier| carrier.is_ideal_load()).map(|carrier| self.carrier(carrier).annual_kwh()).sum()
    }

    /// 🏢️ Consumed energy plus ideal loads counted as district energy, the total EnergyPlus calls site energy.
    /// It is consumption: generation, grid exchange and storage do not enter it.
    pub fn site_energy_kwh(&self) -> f64 {
        self.consumed_energy_kwh() + self.ideal_load_energy_kwh()
    }

    /// 🚚️ What was supplied under a carrier: the grid import for electricity, the consumption otherwise.
    pub fn supplied_kwh(&self, carrier: Carrier) -> f64 {
        if carrier == Carrier::Electricity { self.flow(Flow::Import).annual_kwh() } else { self.carrier(carrier).annual_kwh() }
    }

    /// 🌿️ The supplied energy weighted by one kind of factor: kWh of primary energy, or g CO2 equivalent.
    /// The carriers that were supplied but have no factor are returned instead, none is assumed.
    pub fn weighted(&self, factors: &Factors, kind: FactorKind) -> Result<f64, Vec<Carrier>> {
        let supplied: Vec<(Carrier, f64)> = FACTOR_CARRIERS.into_iter().map(|carrier| (carrier, self.supplied_kwh(carrier))).filter(|(_, kwh)| *kwh != 0.0).collect();
        let missing: Vec<Carrier> = supplied.iter().filter(|(carrier, _)| factors.get(kind, *carrier).is_none()).map(|(carrier, _)| *carrier).collect();
        if missing.is_empty() {
            Ok(supplied.iter().filter_map(|(carrier, kwh)| factors.get(kind, *carrier).map(|factor| kwh * factor.value)).sum())
        } else {
            Err(missing)
        }
    }

    /// 📊️ Site energy use intensity in kWh/m², `None` without floor area.
    pub fn energy_use_intensity(&self) -> Option<f64> {
        let area = self.floor_area_m2();
        (area > 0.0).then(|| self.site_energy_kwh() / area)
    }

    pub fn is_approximate(&self, end_use: EndUse) -> bool {
        let bit = 1u16.checked_shl(u32::from(end_use_code(end_use))).unwrap_or(0);
        self.approximations.iter().any(|note| note.end_uses & bit != 0)
    }
}

/// 🗓️ The monthly per-face figures of an image, read without the directory.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceMonths {
    pub faces: usize,
    /// 🗓️ The closed months as `(year, month)`.
    pub periods: Vec<(u16, u8)>,
    /// 📏️ `[minimum, maximum]` per field over all faces and closed months, in kWh.
    pub bounds: [[f64; 2]; 4],
    records: usize,
}

impl FaceMonths {
    /// 🗓️ `None` for anything that is not a complete ledger image.
    pub fn read<S: LedgerSource>(source: &S) -> Option<Self> {
        let mut header = [0; LEDGER_HEADER_BYTES];
        source.read(0, &mut header).then_some(())?;
        let word = |at: usize| u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]);
        let (hours, filled, faces, block) = (word(8), word(12), word(FACES_AT) as usize, word(FACES_AT + 4) as usize);
        if header[..4] != LEDGER_MAGIC || faces > source.len() || block.checked_add(face_block_bytes(faces))? != source.len() {
            return None;
        }
        let mut scales = [0; FACE_BOUNDS_BYTES];
        source.read(block, &mut scales).then_some(())?;
        let mut bounds = [[0.0; 2]; 4];
        for (end, value) in bounds.iter_mut().flatten().zip(scales.chunks_exact(8)) {
            *end = f64::from_le_bytes(value.try_into().ok()?);
        }
        let start = super::date::ledger_start(word(16), word(20), word(24), hours)?;
        let (mut periods, mut hour) = (Vec::new(), 0);
        while hour < hours && periods.len() < FACE_MONTH_SLOTS {
            let (year, month, day) = date_of(start, hour);
            let end = hours.min(hour + u32::from(days_in_month(year, month) - day + 1) * 24);
            if end > filled {
                break;
            }
            periods.push((year, month));
            hour = end;
        }
        Some(Self { faces, periods, bounds, records: block + FACE_BOUNDS_BYTES })
    }

    /// 🧱️ One face's four kWh of one closed month, two bounded reads.
    pub fn kwh<S: LedgerSource>(&self, source: &S, face: usize, month: usize) -> Option<[f64; 4]> {
        if face >= self.faces || month >= self.periods.len() {
            return None;
        }
        let total = |slot: usize| {
            let mut bytes = [0; FACE_SLOT_BYTES];
            source.read(self.records + (face * FACE_MONTH_SLOTS + slot) * FACE_SLOT_BYTES, &mut bytes).then(|| [0, 4, 8, 12].map(|at| f64::from(f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]))))
        };
        let now = total(month)?;
        let before = if month == 0 { [0.0; 4] } else { total(month - 1)? };
        Some([0, 1, 2, 3].map(|field| now[field] - before[field]))
    }
}
