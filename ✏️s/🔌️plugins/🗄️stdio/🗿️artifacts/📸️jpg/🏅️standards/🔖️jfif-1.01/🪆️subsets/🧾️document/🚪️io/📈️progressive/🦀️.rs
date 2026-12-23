//! 📈️ Huffman progressive frames (T.81 Annex G): the scans accumulate quantized coefficients in any order of spectral
//! selection and successive approximation, the inverse transform runs once after the last scan. See [`super`].

use super::*;

//#region 🔖️Progressive
/// ⏱️ Entropy-only blocks one decoder unit advances; a baseline unit of a 4:2:0 frame is as many blocks.
pub(crate) const PROGRESSIVE_BLOCKS_PER_UNIT: usize = 6;

/// 🛑️ Scans one frame may declare; libjpeg's standard scripts use fewer than twenty.
const PROGRESSIVE_MAXIMUM_SCANS: usize = 256;

/// 🧮️ One component's coefficient blocks, padded to whole MCUs, and the quantization table latched at its first scan.
/// A block keeps the coefficients of `kept` (zigzag positions, ascending); of the others only which are nonzero, one bit
/// each in `nonzero`, which is all a refinement scan reads of them.
struct ComponentCoefficients {
    blocks_across: usize,
    scan_across: usize,
    scan_down: usize,
    values: Vec<i16>,
    nonzero: Vec<u64>,
    kept: Vec<usize>,
    quant: Option<[i32; 64]>,
}

/// 🔍️ The scan in flight: its components as `(frame index, DC table, AC table)`, spectral band, approximation bits and
/// the next unit (MCU of an interleaved scan, block of a single-component scan).
struct Scan {
    components: Vec<(usize, u8, u8)>,
    start: usize,
    end: usize,
    high: u8,
    low: u8,
    unit: usize,
    units: usize,
}

/// 📈️ Resumable state of a progressive frame.
pub(crate) struct ProgressiveState {
    components: Vec<ComponentCoefficients>,
    scan: Option<Scan>,
    scans: usize,
    predictors: Vec<i32>,
    band_run: u32,
    mcus: (usize, usize),
}

fn malformed(message: &str) -> JpgError {
    JpgError::Malformed(message.into())
}

impl ProgressiveState {
    pub(crate) fn new(header: &JpgHeader, mcus_x: usize, mcus_y: usize, transforms: &[Transform]) -> Result<Self, JpgError> {
        let frame = &header.frame;
        let hmax = frame.components.iter().map(|component| component.h_sampling).max().unwrap_or(1) as usize;
        let vmax = frame.components.iter().map(|component| component.v_sampling).max().unwrap_or(1) as usize;
        let mut components = Vec::with_capacity(frame.components.len());
        for (component, transform) in frame.components.iter().zip(transforms) {
            let kept: Vec<usize> = (0..64).filter(|&z| ZIGZAG_TO_NATURAL[z] / 8 < transform.height && ZIGZAG_TO_NATURAL[z] % 8 < transform.width).collect();
            let (h, v) = (component.h_sampling as usize, component.v_sampling as usize);
            let (blocks_across, blocks_down) = (mcus_x * h, mcus_y * v);
            let refused = |error| JpgError::Malformed(format!("JPEG coefficient allocation refused: {error}"));
            let mut values = Vec::new();
            values.try_reserve_exact(blocks_across * blocks_down * kept.len()).map_err(refused)?;
            values.resize(blocks_across * blocks_down * kept.len(), 0);
            let dropped = if kept.len() == 64 { 0 } else { blocks_across * blocks_down };
            let mut nonzero = Vec::new();
            nonzero.try_reserve_exact(dropped).map_err(refused)?;
            nonzero.resize(dropped, 0);
            let scan_across = (frame.width as usize * h).div_ceil(hmax).div_ceil(8);
            let scan_down = (frame.height as usize * v).div_ceil(vmax).div_ceil(8);
            components.push(ComponentCoefficients { blocks_across, scan_across, scan_down, values, nonzero, kept, quant: None });
        }
        let mut state = Self { components, scan: None, scans: 0, predictors: vec![0; frame.components.len()], band_run: 0, mcus: (mcus_x, mcus_y) };
        state.begin_scan(header, header.scan_components.iter().map(|component| (component.id, component.dc_table_id, component.ac_table_id)).collect(), header.scan_parameters)?;
        Ok(state)
    }

    pub(crate) fn scans_done(&self) -> bool {
        self.scan.is_none()
    }

    fn begin_scan(&mut self, header: &JpgHeader, selected: Vec<(u8, u8, u8)>, parameters: [u8; 3]) -> Result<(), JpgError> {
        self.scans += 1;
        if self.scans > PROGRESSIVE_MAXIMUM_SCANS {
            return Err(malformed("progressive JPEG declares too many scans"));
        }
        let [start, end, approximation] = parameters;
        let (start, end, high, low) = (start as usize, end as usize, approximation >> 4, approximation & 0x0F);
        if end > 63 || start > end || (start == 0 && end != 0) || (start > 0 && selected.len() != 1) || low > 13 || (high != 0 && high != low + 1) {
            return Err(malformed("progressive scan parameters are invalid"));
        }
        let mut components = Vec::with_capacity(selected.len());
        for (id, dc, ac) in selected {
            let index = header.frame.components.iter().position(|component| component.id == id).ok_or_else(|| malformed("SOS names an absent frame component"))?;
            if components.iter().any(|&(seen, _, _)| seen == index) {
                return Err(malformed("SOS component selectors must be unique"));
            }
            let component = &mut self.components[index];
            if component.quant.is_none() {
                component.quant = Some(*header.quant.get(&header.frame.components[index].quant_table_id).ok_or_else(|| malformed("missing quant table"))?);
            }
            components.push((index, dc, ac));
        }
        let units = match components[..] {
            [(index, _, _)] => self.components[index].scan_across * self.components[index].scan_down,
            _ => self.mcus.0 * self.mcus.1,
        };
        self.predictors.fill(0);
        self.band_run = 0;
        self.scan = Some(Scan { components, start, end, high, low, unit: 0, units });
        Ok(())
    }

    /// ⏱️ Decodes about `block_budget` blocks of the scan in flight; after its last unit reads the marker segments up to
    /// the next scan or the end of the image.
    pub(crate) fn advance_scan(&mut self, header: &mut JpgHeader, reader: &mut BitReader<'_>, block_budget: usize) -> Result<(), JpgError> {
        let Some(mut scan) = self.scan.take() else { return Ok(()) };
        let restart = header.restart_interval_raw as usize;
        let mut blocks = 0usize;
        while scan.unit < scan.units && blocks < block_budget {
            if restart > 0 && scan.unit > 0 && scan.unit % restart == 0 {
                reader.skip_restart_marker()?;
                self.predictors.fill(0);
                self.band_run = 0;
            }
            let interleaved = scan.components.len() > 1;
            for &(index, dc_id, ac_id) in &scan.components {
                let (h, v) = (header.frame.components[index].h_sampling as usize, header.frame.components[index].v_sampling as usize);
                let (across, down) = if interleaved { (h, v) } else { (1, 1) };
                for by in 0..down {
                    for bx in 0..across {
                        let component = &mut self.components[index];
                        let (column, row) = if interleaved {
                            ((scan.unit % self.mcus.0) * h + bx, (scan.unit / self.mcus.0) * v + by)
                        } else {
                            (scan.unit % component.scan_across, scan.unit / component.scan_across)
                        };
                        let number = row * component.blocks_across + column;
                        let at = number * component.kept.len();
                        let mask = component.nonzero.get(number).copied().unwrap_or(0);
                        let mut coefficients: [i16; 64] = std::array::from_fn(|z| (mask >> z & 1) as i16);
                        for (slot, &z) in component.kept.iter().enumerate() {
                            coefficients[z] = component.values[at + slot];
                        }
                        let block = &mut coefficients[..];
                        if scan.start == 0 {
                            if scan.high == 0 {
                                let table = header.dc_tables.get(&dc_id).ok_or_else(|| malformed("missing DC huffman table"))?;
                                let size = reader.decode_symbol(table)?;
                                if size > 15 {
                                    return Err(malformed("JPEG DC category exceeds its domain"));
                                }
                                let bits = reader.read_bits(size)?;
                                self.predictors[index] = self.predictors[index].checked_add(extend_sign(bits, size)).ok_or_else(|| malformed("JPEG DC predictor overflow"))?;
                                block[0] = clamp_coefficient(i64::from(self.predictors[index]) << scan.low);
                            } else if reader.read_bit()? == 1 {
                                block[0] |= 1 << scan.low;
                            }
                        } else {
                            let table = header.ac_tables.get(&ac_id).ok_or_else(|| malformed("missing AC huffman table"))?;
                            if scan.high == 0 {
                                first_band(reader, table, block, &scan, &mut self.band_run)?;
                            } else {
                                refine_band(reader, table, block, &scan, &mut self.band_run)?;
                            }
                        }
                        for (slot, &z) in component.kept.iter().enumerate() {
                            component.values[at + slot] = coefficients[z];
                        }
                        if let Some(mask) = component.nonzero.get_mut(number) {
                            *mask = coefficients.iter().enumerate().fold(0, |mask, (z, &value)| mask | u64::from(value != 0) << z);
                        }
                        blocks += 1;
                    }
                }
            }
            scan.unit += 1;
        }
        if scan.unit < scan.units {
            self.scan = Some(scan);
            return Ok(());
        }
        self.read_between_scans(header, reader)
    }

    /// 🚏️ Reads table, restart and comment segments after a scan until the next `SOS` or `EOI`.
    fn read_between_scans(&mut self, header: &mut JpgHeader, reader: &mut BitReader<'_>) -> Result<(), JpgError> {
        let data = reader.data;
        let mut at = reader.pos;
        (reader.acc, reader.nbits) = (0, 0);
        loop {
            while data.byte(at) == Some(0xFF) && data.byte(at + 1) == Some(0xFF) {
                at += 1;
            }
            let (Some(0xFF), Some(marker)) = (data.byte(at), data.byte(at + 1)) else { return Err(malformed("progressive scan is not followed by a marker")) };
            at += 2;
            if marker == 0xD9 {
                reader.pos = at;
                return Ok(());
            }
            let length = read_u16(data, at)?;
            if length < 2 || at + length > data.len() {
                return Err(malformed("marker segment length is invalid"));
            }
            match marker {
                0xC4 => read_huffman_tables(data, at, length, &mut header.dc_tables, &mut header.ac_tables, &mut Vec::new())?,
                0xDB => read_quant_tables(data, at, length, &mut header.quant, &mut Vec::new())?,
                0xDD => header.restart_interval_raw = read_u16(data, at + 2)? as u16,
                0xDA => {
                    let count = data.byte(at + 2).map_or(0, usize::from);
                    if !(1..=4).contains(&count) || length != 6 + 2 * count {
                        return Err(malformed("SOS component shape is invalid"));
                    }
                    let byte = |offset: usize| data.byte(at + 3 + offset).ok_or_else(|| malformed("SOS truncated"));
                    let mut selected = Vec::with_capacity(count);
                    for index in 0..count {
                        let tables = byte(2 * index + 1)?;
                        selected.push((byte(2 * index)?, tables >> 4, tables & 0x0F));
                    }
                    let parameters = [byte(2 * count)?, byte(2 * count + 1)?, byte(2 * count + 2)?];
                    self.begin_scan(header, selected, parameters)?;
                    reader.pos = at + length;
                    return Ok(());
                }
                0xE0..=0xEF | 0xFE => {}
                _ => return Err(JpgError::Malformed(format!("unhandled marker 0xFF{marker:02X} between scans"))),
            }
            at += length;
        }
    }

    /// 🖼️ Dequantizes and inverse-transforms the blocks of one MCU into the component planes.
    pub(crate) fn render_mcu(&self, header: &JpgHeader, (mcus_x, top): (usize, usize), mcu: usize, planes: &mut [Vec<u8>], plane_dims: &[(usize, usize)], transforms: &[Transform]) -> Result<(), JpgError> {
        for (index, component) in self.components.iter().enumerate() {
            let sampling = &header.frame.components[index];
            let (h, v) = (sampling.h_sampling as usize, sampling.v_sampling as usize);
            let quant = match component.quant {
                Some(table) => table,
                None => *header.quant.get(&sampling.quant_table_id).ok_or_else(|| malformed("missing quant table"))?,
            };
            let (stride, _) = plane_dims[index];
            let transform = &transforms[index];
            for by in 0..v {
                for bx in 0..h {
                    let (column, row) = ((mcu % mcus_x) * h + bx, (mcu / mcus_x) * v + by);
                    let at = (row * component.blocks_across + column) * component.kept.len();
                    let mut natural = [0f64; 64];
                    for (slot, &z) in component.kept.iter().enumerate() {
                        natural[ZIGZAG_TO_NATURAL[z]] = f64::from(component.values[at + slot]) * f64::from(quant[z]);
                    }
                    store_block(&mut planes[index], stride, (column * transform.width, (row - top * v) * transform.height), &natural, transform);
                }
            }
        }
        Ok(())
    }
}

fn clamp_coefficient(value: i64) -> i16 {
    value.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
}

/// 🥇️ First approximation of one block's AC band, with end-of-band runs.
fn first_band(reader: &mut BitReader<'_>, table: &HuffTable, block: &mut [i16], scan: &Scan, band_run: &mut u32) -> Result<(), JpgError> {
    if *band_run > 0 {
        *band_run -= 1;
        return Ok(());
    }
    let mut k = scan.start;
    while k <= scan.end {
        let symbol = reader.decode_symbol(table)?;
        let (run, size) = (symbol >> 4, symbol & 0x0F);
        if size == 0 {
            if run < 15 {
                *band_run = (1u32 << run) - 1 + u32::from(reader.read_bits(run)?);
                return Ok(());
            }
            k += 16;
            continue;
        }
        k += run as usize;
        if k > scan.end {
            return Err(malformed("ac coefficient run overruns its band"));
        }
        let bits = reader.read_bits(size)?;
        block[k] = clamp_coefficient(i64::from(extend_sign(bits, size)) << scan.low);
        k += 1;
    }
    Ok(())
}

/// 🔧️ Correction bit of an already nonzero coefficient.
fn correct(reader: &mut BitReader<'_>, coefficient: &mut i16, bit: i16) -> Result<(), JpgError> {
    if reader.read_bit()? == 1 && *coefficient & bit == 0 {
        *coefficient = coefficient.saturating_add(if *coefficient >= 0 { bit } else { -bit });
    }
    Ok(())
}

/// 🥈️ Successive-approximation refinement of one block's AC band (T.81 G.1.2.3).
fn refine_band(reader: &mut BitReader<'_>, table: &HuffTable, block: &mut [i16], scan: &Scan, band_run: &mut u32) -> Result<(), JpgError> {
    let bit = 1i16 << scan.low;
    let mut k = scan.start;
    if *band_run == 0 {
        while k <= scan.end {
            let symbol = reader.decode_symbol(table)?;
            let (mut run, size) = (symbol >> 4, symbol & 0x0F);
            let mut fresh = 0i16;
            if size == 1 {
                fresh = if reader.read_bit()? == 1 { bit } else { -bit };
            } else if size != 0 {
                return Err(malformed("refinement scan carries a magnitude category above one"));
            } else if run < 15 {
                *band_run = (1u32 << run) + u32::from(reader.read_bits(run)?);
                break;
            }
            while k <= scan.end {
                if block[k] != 0 {
                    correct(reader, &mut block[k], bit)?;
                } else if run == 0 {
                    break;
                } else {
                    run -= 1;
                }
                k += 1;
            }
            if fresh != 0 {
                if k > scan.end {
                    return Err(malformed("refinement coefficient overruns its band"));
                }
                block[k] = fresh;
            }
            k += 1;
        }
    }
    if *band_run > 0 {
        while k <= scan.end {
            if block[k] != 0 {
                correct(reader, &mut block[k], bit)?;
            }
            k += 1;
        }
        *band_run -= 1;
    }
    Ok(())
}
//#endregion 🔖️Progressive

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
