//! 🪜️ Stepwise decoder of the JPEG codec: the resumable decoder state and its scan, restart and output steps. See [`super`].

use super::*;

//#region Decode
/// 🎞️ Resumable baseline and progressive decoder: [`JpgStepDecoder::new`] parses the marker segments up to `SOS`,
/// then every [`JpgStepDecoder::step`] either decodes at most `unit_budget` MCUs or converts at most `unit_budget`
/// finished output rows to RGBA (nearest-neighbor chroma upsampling for subsampled components), so a worker can hold
/// one fixed-cost microstep per call however large the admitted frame is. The RGBA path keeps one MCU row of `u8`
/// sample planes and writes it out before the next row is decoded; a progressive frame additionally keeps its `i16`
/// coefficients until its last scan. [`JpgStepDecoder::with_reduction`] decodes in the DCT domain at 1/2, 1/4 or 1/8
/// of the frame, keeping only the coefficients that reach the reduced raster. The bit reader's cursor
/// (`pos`/`acc`/`nbits`) and the DC predictors persist between steps, so a stepped decode reads
/// every source byte exactly as often as a one-shot decode and yields the identical raster.
pub struct JpgStepDecoder {
    pub(crate) observations:Option<JpgNativeObservations>,
    pub(crate) header: Option<Box<JpgHeader>>,
    pub(crate) planes: Vec<Vec<u8>>,
    pub(crate) plane_dims: Vec<(usize, usize)>,
    pub(crate) hmax: usize,
    pub(crate) vmax: usize,
    pub(crate) mcus_x: usize,
    pub(crate) mcus_y: usize,
    pub(crate) mcu: usize,
    mcus_since_restart: u32,
    pub(crate) dc_pred: Vec<i32>,
    pub(crate) pos: usize,
    pub(crate) acc: u32,
    pub(crate) nbits: u32,
    pub(crate) entropy_done: bool,
    /// 📈️ The scan and coefficient state of a progressive (SOF2) frame; absent for a baseline frame.
    progressive: Option<Box<ProgressiveState>>,
    rgba: Vec<u8>,
    pub(crate) row: usize,
    /// 🔲️ Samples one 8 × 8 coefficient block yields per side: 8 divided by the reduction.
    block: usize,
    /// 🧮️ One inverse transform per component: a subsampled axis is transformed larger where that spares upsampling.
    transforms: Vec<Transform>,
    /// 🎗️ The planes hold one MCU row instead of the whole frame.
    banded: bool,
    output: (usize, usize),
}

impl JpgStepDecoder {
    /// 🧾️ Transfers exact native observations after the decoded content completed.
    pub fn take_observations(&mut self)->Option<JpgNativeObservations>{self.observations.take()}
    pub fn new(data: &dyn JpgByteSource) -> Result<Self, JpgError> {
        Self::with_pixel_limit(data, u64::MAX)
    }

    /// 🧮️ Checks the decoded raster extent before reserving any component planes.
    pub fn with_pixel_limit(data: &dyn JpgByteSource, maximum_pixels: u64) -> Result<Self, JpgError> {
        Self::with_reduction(data, maximum_pixels, 1)
    }

    /// 🔬️ Decodes at `1 / denominator` of the frame (1, 2, 4 or 8; sides round up); the pixel limit binds the reduced raster.
    pub fn with_reduction(data: &dyn JpgByteSource, maximum_pixels: u64, denominator: u8) -> Result<Self, JpgError> {
        if !matches!(denominator, 1 | 2 | 4 | 8) {
            return Err(JpgError::Unsupported(format!("JPEG reduction 1/{denominator} is not one of 1, 1/2, 1/4, 1/8")));
        }
        let header = parse_jpg_header(data, false)?;
        let denominator = u32::from(denominator);
        if u64::from(u32::from(header.frame.width).div_ceil(denominator)) * u64::from(u32::from(header.frame.height).div_ceil(denominator)) > maximum_pixels {
            return Err(JpgError::Malformed(format!("JPEG exceeds the bounded {maximum_pixels}-pixel decoder envelope")));
        }
        Self::prepared(header, true, denominator as usize)
    }

    pub(crate) fn from_header(header: JpgHeader, initialize: bool) -> Result<Self, JpgError> {
        Self::prepared(header, initialize, 1)
    }

    fn prepared(header: JpgHeader, initialize: bool, denominator: usize) -> Result<Self, JpgError> {
        let frame = &header.frame;
        if frame.precision!=8||frame.width==0||frame.height==0||!(1..=4).contains(&frame.components.len()){return Err(JpgError::Unsupported("component decoding requires a nonempty 8-bit frame".into()));}
        if frame.components.iter().any(|component|!(1..=4).contains(&component.h_sampling)||!(1..=4).contains(&component.v_sampling)){return Err(JpgError::Malformed("component sampling exceeds the native 1..=4 domain".into()));}
        let mut ids=std::collections::HashSet::new();
        if frame.components.iter().any(|component|!ids.insert(component.id)){return Err(JpgError::Malformed("duplicate frame component identifier".into()));}
        if initialize&&!matches!(frame.components.len(),1|3){return Err(JpgError::Unsupported("RGBA admission supports grayscale and JFIF YCbCr images".into()));}
        let hmax = frame.components.iter().map(|c| c.h_sampling).max().unwrap_or(1).max(1) as usize;
        let vmax = frame.components.iter().map(|c| c.v_sampling).max().unwrap_or(1).max(1) as usize;
        let (width, height) = (frame.width as usize, frame.height as usize);
        let mcus_x = width.div_ceil(8 * hmax);
        let mcus_y = height.div_ceil(8 * vmax);
        let block = 8 / denominator;
        let banded = initialize;
        let mut planes: Vec<Vec<u8>> = Vec::with_capacity(frame.components.len());
        let mut plane_dims: Vec<(usize, usize)> = Vec::with_capacity(frame.components.len());
        let transforms: Vec<Transform> = frame.components.iter().map(|c| {
            let grow = |sampling: u8, maximum: usize| {
                let mut size = block;
                while size < 8 && sampling.max(1) as usize * size * 2 <= maximum * block {
                    size *= 2;
                }
                size
            };
            Transform::new(grow(c.h_sampling, hmax), grow(c.v_sampling, vmax))
        }).collect();
        for (c, transform) in frame.components.iter().zip(&transforms) {
            let pwc = mcus_x * c.h_sampling.max(1) as usize * transform.width;
            let phc = if banded { 1 } else { mcus_y } * c.v_sampling.max(1) as usize * transform.height;
            let mut plane=Vec::new();
            plane.try_reserve_exact(pwc*phc).map_err(|error|JpgError::Malformed(format!("JPEG plane allocation refused: {error}")))?;
            if initialize {plane.resize(pwc*phc,0);}
            planes.push(plane);
            plane_dims.push((pwc, phc));
        }
        let dc_pred = vec![0i32; frame.components.len()];
        let pos = header.scan_start;
        let progressive = if header.sof_marker == 0xc2 { Some(Box::new(ProgressiveState::new(&header, mcus_x, mcus_y, &transforms)?)) } else { None };
        let output = (width.div_ceil(denominator), height.div_ceil(denominator));
        Ok(Self { block, transforms, banded, output, observations:None,header: Some(Box::new(header)), planes, plane_dims, hmax, vmax, mcus_x, mcus_y, mcu: 0, mcus_since_restart: 0, dc_pred, pos, acc: 0, nbits: 0, entropy_done: false, progressive, rgba: Vec::new(), row: 0 })
    }

    /// ⏱️ One bounded unit of work: `Ok(None)` while decoding continues, `Ok(Some(snapshot))` once.
    pub(crate) fn step_entropy(&mut self, data: &dyn JpgByteSource, unit_budget: usize) -> Result<bool, JpgError> {
        let budget = unit_budget.max(1);
        if self.progressive.is_some() {
            return self.step_progressive(data, budget);
        }
        let header = self.header.as_deref().ok_or_else(|| JpgError::Malformed("JPEG decoder stepped after completion".into()))?;
        let frame = &header.frame;
        if !self.entropy_done {
            let total = self.mcus_x * self.mcus_y;
            let end = self.unit_end(budget);
            let restart_interval = header.restart_interval_raw;
            let mut br = BitReader { data, pos: self.pos, acc: self.acc, nbits: self.nbits };
            while self.mcu < end {
                let (my, mx) = (self.mcu / self.mcus_x, self.mcu % self.mcus_x);
                if restart_interval > 0 && self.mcus_since_restart == restart_interval as u32 && self.mcu != 0 {
                    br.skip_restart_marker()?;
                    for p in self.dc_pred.iter_mut() {
                        *p = 0;
                    }
                    self.mcus_since_restart = 0;
                }
                for &(ci,dc_id,ac_id) in &header.scan_tabs {
                    let c=&frame.components[ci];
                    let dc_tab = header.dc_tables.get(&dc_id).ok_or_else(|| JpgError::Malformed("missing DC huffman table".into()))?;
                    let ac_tab = header.ac_tables.get(&ac_id).ok_or_else(|| JpgError::Malformed("missing AC huffman table".into()))?;
                    let q = header.quant.get(&c.quant_table_id).ok_or_else(|| JpgError::Malformed("missing quant table".into()))?;
                    let (pwc, _) = self.plane_dims[ci];
                    let transform = &self.transforms[ci];
                    for by in 0..c.v_sampling.max(1) as usize {
                        for bx in 0..c.h_sampling.max(1) as usize {
                            let zz = decode_block(&mut br, &mut self.dc_pred[ci], dc_tab, ac_tab)?;
                            let mut natural = [0f64; 64];
                            for z in 0..64 {
                                natural[ZIGZAG_TO_NATURAL[z]] = (zz[z] * q[z]) as f64;
                            }
                            let ox = (mx * c.h_sampling.max(1) as usize + bx) * transform.width;
                            let oy = (if self.banded { 0 } else { my * c.v_sampling.max(1) as usize } + by) * transform.height;
                            store_block(&mut self.planes[ci], pwc, (ox, oy), &natural, transform);
                        }
                    }
                }
                self.mcus_since_restart += 1;
                self.mcu += 1;
            }
            if self.mcu == total {
                br.expect_end_of_image()?;
                self.entropy_done = true;

            }
            (self.pos, self.acc, self.nbits) = (br.pos, br.acc, br.nbits);
            return Ok(self.entropy_done);
        }
        Ok(true)
    }

    /// 📈️ One bounded unit of a progressive frame: scan blocks while scans arrive, then the inverse transform of one MCU.
    fn step_progressive(&mut self, data: &dyn JpgByteSource, budget: usize) -> Result<bool, JpgError> {
        if self.entropy_done {
            return Ok(true);
        }
        let state = self.progressive.as_mut().expect("progressive state");
        let header = self.header.as_deref_mut().ok_or_else(|| JpgError::Malformed("JPEG decoder stepped after completion".into()))?;
        if !state.scans_done() {
            let mut reader = BitReader { data, pos: self.pos, acc: self.acc, nbits: self.nbits };
            state.advance_scan(header, &mut reader, budget.saturating_mul(PROGRESSIVE_BLOCKS_PER_UNIT))?;
            (self.pos, self.acc, self.nbits) = (reader.pos, reader.acc, reader.nbits);
            return Ok(false);
        }
        let end = if self.banded { (self.mcu / self.mcus_x + 1) * self.mcus_x } else { self.mcus_x * self.mcus_y }.min(self.mcu.saturating_add(budget));
        while self.mcu < end {
            let top = if self.banded { self.mcu / self.mcus_x } else { 0 };
            state.render_mcu(header, (self.mcus_x, top), self.mcu, &mut self.planes, &self.plane_dims, &self.transforms)?;
            self.mcu += 1;
        }
        self.entropy_done = self.mcu == self.mcus_x * self.mcus_y;
        if self.entropy_done {
            self.progressive = None;
        }
        Ok(self.entropy_done)
    }

    /// 🛑️ The MCU this unit stops before: banded planes never reach into the next MCU row.
    fn unit_end(&self, budget: usize) -> usize {
        let end = self.mcu.saturating_add(budget).min(self.mcus_x * self.mcus_y);
        if self.banded { end.min((self.mcu / self.mcus_x + 1) * self.mcus_x) } else { end }
    }

    /// 🎞️ Decodes bounded MCU or output-row units into the logical RGBA snapshot.
    pub fn step(&mut self, data: &dyn JpgByteSource, unit_budget: usize) -> Result<Option<JpgSnapshot>, JpgError> {
        let budget=unit_budget.max(1);
        let (width, height) = self.output;
        let band = self.vmax * self.block;
        let ready = (self.mcu / self.mcus_x.max(1) * band).min(height);
        if self.row >= ready {
            self.step_entropy(data,budget)?;
            return Ok(None);
        }
        let header=self.header.as_deref().ok_or_else(||JpgError::Malformed("JPEG decoder stepped after completion".into()))?;
        let frame=&header.frame;
        if self.rgba.is_empty() {
            self.rgba.try_reserve_exact(width*height*4).map_err(|error|JpgError::Malformed(format!("JPEG raster allocation refused: {error}")))?;
            self.rgba.resize(width*height*4,0);
        }
        let (hmax, vmax) = (self.hmax, self.vmax);
        let grayscale = frame.components.len() == 1;
        let y_idx = frame.components.iter().position(|c| c.id == 1).unwrap_or(0);
        let (cb_idx, cr_idx) = if grayscale { (None, None) } else { (frame.components.iter().position(|c| c.id == 2), frame.components.iter().position(|c| c.id == 3)) };
        let end = self.row.saturating_add(budget).min(ready);
        let across: Vec<usize> = frame.components.iter().zip(&self.transforms).map(|(c, transform)| c.h_sampling.max(1) as usize * transform.width).collect();
        let down: Vec<usize> = frame.components.iter().zip(&self.transforms).map(|(c, transform)| c.v_sampling.max(1) as usize * transform.height).collect();
        let full = hmax * self.block;
        for y in self.row..end {
            let top = if self.banded { y / band } else { 0 };
            for x in 0..width {
                let sample = |index: usize| {
                    let (stride, _) = self.plane_dims[index];
                    let row = y * down[index] / band - top * down[index];
                    f64::from(self.planes[index][row * stride + x * across[index] / full])
                };
                let yy = sample(y_idx);
                let (r, g, b) = if grayscale {
                    let v = yy as u8;
                    (v, v, v)
                } else {
                    let cb_idx = cb_idx.ok_or_else(|| JpgError::Malformed("missing Cb component".into()))?;
                    let cr_idx = cr_idx.ok_or_else(|| JpgError::Malformed("missing Cr component".into()))?;
                    ycbcr_to_rgb(yy, sample(cb_idx), sample(cr_idx))
                };
                let idx = (y * width + x) * 4;
                self.rgba[idx] = r;
                self.rgba[idx + 1] = g;
                self.rgba[idx + 2] = b;
                self.rgba[idx + 3] = 255;
            }
        }
        self.row = end;
        if self.row < height {
            return Ok(None);
        }
        let header = *self.header.take().ok_or_else(|| JpgError::Malformed("JPEG decoder stepped after completion".into()))?;
        self.planes = Vec::new();
        self.observations=Some(JpgNativeObservations{frame:header.frame,sof_marker:header.sof_marker,arithmetic:header.arithmetic,arithmetic_conditioning:header.arithmetic_conditioning,scan_components:header.scan_components,scan_parameters:header.scan_parameters,quant_tables:header.quant_tables,huffman_tables:header.huffman_tables,restart_interval:header.restart_interval});
        Ok(Some(JpgSnapshot { schema: STDIO_JPG_DOCUMENT_SCHEMA.into(), image: crate::schema::snapshot::JpgImage { width: width as u32,height: height as u32,pixels: std::mem::take(&mut self.rgba),jfif_version: header.jfif_version,jfif_density_units: header.jfif_density_units,jfif_x_density: header.jfif_x_density,jfif_y_density: header.jfif_y_density,jfif_thumbnail: header.jfif_thumbnail,other_segments: header.other_segments } }))
    }
}

/// 📐️ A block's reconstructed samples per axis with their cosine tables.
pub(crate) struct Transform {
    pub(crate) width: usize,
    pub(crate) height: usize,
    across: [[f64; 8]; 8],
    down: [[f64; 8]; 8],
}

impl Transform {
    fn new(width: usize, height: usize) -> Self {
        let table = |size: usize| std::array::from_fn(|x| std::array::from_fn(|u| ((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI / (2 * size) as f64).cos()));
        Self { width, height, across: table(width), down: table(height) }
    }
}

/// 🧱️ Inverse-transforms one dequantized block to the transform's samples at `origin` of a `stride` wide plane; a reduced
/// axis is the inverse of its lowest frequencies.
pub(crate) fn store_block(plane: &mut [u8], stride: usize, origin: (usize, usize), natural: &[f64; 64], transform: &Transform) {
    let (width, height) = (transform.width, transform.height);
    let spatial = if width == 8 && height == 8 {
        idct_8x8(natural)
    } else {
        let weight = |frequency: usize| if frequency == 0 { std::f64::consts::FRAC_1_SQRT_2 } else { 1.0 };
        let mut out = [0f64; 64];
        for y in 0..height {
            for x in 0..width {
                let mut sum = 0.0;
                for v in 0..height {
                    for u in 0..width {
                        sum += weight(u) * weight(v) * natural[v * 8 + u] * transform.across[x][u] * transform.down[y][v];
                    }
                }
                out[y * 8 + x] = 0.25 * sum;
            }
        }
        out
    };
    for r in 0..height {
        for c in 0..width {
            plane[(origin.1 + r) * stride + origin.0 + c] = (spatial[r * 8 + c] + 128.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}
//#endregion Decode

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
