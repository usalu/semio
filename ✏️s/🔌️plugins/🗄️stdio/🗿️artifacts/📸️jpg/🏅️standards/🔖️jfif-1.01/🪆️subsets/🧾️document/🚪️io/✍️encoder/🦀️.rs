//! ✍️ Encoder of the JPEG codec: the JFIF APP0 writer, the frame components and the baseline encoder, one-shot and MCU by MCU, with its Huffman table writer. See [`super`].

use super::*;

//#region Encode
/// 🏷️ Builds a real `APP0`/`JFIF\0` segment (ITU-T T.871 §) from `snap.jfif_*`, including an
/// embedded thumbnail when present.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn encode_jfif_app0(snap: &JpgSnapshot) -> Vec<u8> {
    let thumb = snap.image.jfif_thumbnail.as_ref();
    let (tw, th, tdata): (u8, u8, &[u8]) = match thumb {
        Some(t) => (t.width, t.height, &t.rgb_data),
        None => (0, 0, &[]),
    };
    let len = 2 + 5 + 2 + 1 + 2 + 2 + 1 + 1 + tdata.len();
    let mut out = vec![0xFFu8, 0xE0, (len >> 8) as u8, (len & 0xFF) as u8];
    out.extend_from_slice(b"JFIF\0");
    out.push(snap.image.jfif_version.0);
    out.push(snap.image.jfif_version.1);
    out.push(snap.image.jfif_density_units.to_u8());
    out.push((snap.image.jfif_x_density >> 8) as u8);
    out.push((snap.image.jfif_x_density & 0xFF) as u8);
    out.push((snap.image.jfif_y_density >> 8) as u8);
    out.push((snap.image.jfif_y_density & 0xFF) as u8);
    out.push(tw);
    out.push(th);
    out.extend_from_slice(tdata);
    out
}

/// 📐️ Resolves explicit native export component identities and sampling factors.
/// Empty options select the encoder's 4:2:0 default. Table selectors are allocated for the
/// encoder's luma/chroma tables; native sampling must divide the maximum component extent.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn frame_components_of(options: &JpgEncodeOptions) -> Result<Vec<JpgFrameComponent>, JpgError> {
    let declared = options.components.iter().map(|component|JpgFrameComponent{id:component.id,h_sampling:component.h_sampling,v_sampling:component.v_sampling,quant_table_id:0}).collect::<Vec<_>>();
    if declared.is_empty() {
        return Ok(vec![
            JpgFrameComponent { id: 1, h_sampling: 2, v_sampling: 2, quant_table_id: 0 },
            JpgFrameComponent { id: 2, h_sampling: 1, v_sampling: 1, quant_table_id: 1 },
            JpgFrameComponent { id: 3, h_sampling: 1, v_sampling: 1, quant_table_id: 1 },
        ]);
    }
    if declared.len() != 1 && declared.len() != 3 {
        return Err(JpgError::Unsupported(format!("this encoder writes a single-component grayscale frame or a three-component Y/Cb/Cr frame; the export request declares {}", declared.len())));
    }
    for component in &declared {
        if !(1..=4).contains(&component.h_sampling) || !(1..=4).contains(&component.v_sampling) {
            return Err(JpgError::Unsupported(format!("T.81 B.2.2 confines a component's sampling factors to 1..=4; component {} declares {}x{}", component.id, component.h_sampling, component.v_sampling)));
        }
    }
    let hmax = declared.iter().map(|component| component.h_sampling).max().unwrap_or(1);
    let vmax = declared.iter().map(|component| component.v_sampling).max().unwrap_or(1);
    for component in &declared {
        if hmax % component.h_sampling != 0 || vmax % component.v_sampling != 0 {
            return Err(JpgError::Unsupported(format!("component {}'s {}x{} sampling does not divide the frame maximum {hmax}x{vmax}, so its plane has no integral resolution", component.id, component.h_sampling, component.v_sampling)));
        }
    }
    Ok(declared.into_iter().enumerate().map(|(index, component)| JpgFrameComponent { quant_table_id: if index == 0 { 0 } else { 1 }, ..component }).collect())
}

/// 🖨️ Encodes owned RGBA pixels and JFIF/APP/COM metadata as baseline JPEG.
/// Explicit IO options select physical quality and component sampling. Fresh DQT/DHT and SOF0
/// records are derived from those options; entropy observations never enter authored content.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_jpg(snap: &JpgSnapshot, options:&JpgEncodeOptions) -> Result<Vec<u8>, JpgError> {
    if snap.image.width == 0 || snap.image.height == 0 {
        return Err(JpgError::Malformed("empty image".into()));
    }
    if snap.image.pixels.len() != (snap.image.width as usize) * (snap.image.height as usize) * 4 {
        return Err(JpgError::Malformed("pixels length mismatch".into()));
    }
    if snap.image.pixels.chunks_exact(4).any(|pixel|pixel[3]!=255){return Err(JpgError::Unsupported("JPEG raster output cannot represent transparent alpha samples".into()));}
    let mut encoder = JpgBoundedEncoder::new(snap, options)?;
    while !encoder.advance(&snap.image.pixels, usize::MAX)? {}
    Ok(encoder.finish())
}

/// 🧵️ A baseline JPEG written a bounded number of minimum coded units at a time: [`Self::new`] writes the
/// headers, every [`Self::advance`] appends scan data, [`Self::finish`] closes the stream. The pixels stay
/// with the caller; alpha is not read.
#[derive(semio_framework_value::RetireOwned)]
pub struct JpgBoundedEncoder {
    bytes: Vec<u8>,
    pending: u32,
    pending_bits: u32,
    predictors: Vec<i32>,
    components: Vec<u8>,
    next: usize,
    width: u32,
    height: u32,
    quality: u8,
}

impl JpgBoundedEncoder {
    /// 🌱️ Validates everything but the pixels and writes the headers for an image of `snap`'s size and metadata.
    pub fn new(snap: &JpgSnapshot, options: &JpgEncodeOptions) -> Result<Self, JpgError> {
        if snap.image.width == 0 || snap.image.height == 0 {
            return Err(JpgError::Malformed("empty image".into()));
        }
        if let Some(thumbnail)=&snap.image.jfif_thumbnail{
            if thumbnail.rgb_data.len()!=usize::from(thumbnail.width)*usize::from(thumbnail.height)*3||thumbnail.rgb_data.len()>u16::MAX as usize-16{return Err(JpgError::Malformed("JFIF thumbnail exceeds its exact RGB extent or APP0 segment width".into()));}
        }
        if snap.image.other_segments.iter().any(|segment|!matches!(segment.marker,0xe0..=0xef|0xfe)||segment.data.len()>u16::MAX as usize-2||segment.marker==0xe0&&segment.data.starts_with(b"JFIF\0")){return Err(JpgError::Malformed("opaque metadata requires bounded APP/COM content outside the owned JFIF header".into()));}
        if snap.image.width > u16::MAX as u32 || snap.image.height > u16::MAX as u32 {
            return Err(JpgError::Unsupported("image dimensions exceed JPEG's 16-bit SOF0 width/height field".into()));
        }
        let (width, height): (u16, u16) = (snap.image.width as u16, snap.image.height as u16);
        if !(1..=100).contains(&options.quality) {return Err(JpgError::Malformed("JPEG export quality must be 1..=100".into()));}
        let quality = i32::from(options.quality);
        let comps = frame_components_of(options)?;
        let frame = JpgFrameHeader { precision: 8, width, height, components: comps.clone() };

        let luma_q = quant_zigzag(&scale_quality(&STD_LUMA_Q, quality));
        let chroma_q = quant_zigzag(&scale_quality(&STD_CHROMA_Q, quality));
        let mut out = Vec::new();
        out.extend_from_slice(&[0xFF, 0xD8]);
        out.extend_from_slice(&encode_jfif_app0(snap));
        for seg in &snap.image.other_segments {
            out.push(0xFF);
            out.push(seg.marker);
            let len = seg.data.len() + 2;
            out.push((len >> 8) as u8);
            out.push((len & 0xFF) as u8);
            out.extend_from_slice(&seg.data);
        }

        let mut dqt0 = vec![0xFFu8, 0xDB, 0x00, 0x43, 0x00];
        dqt0.extend(luma_q.iter().map(|&v| v as u8));
        out.extend_from_slice(&dqt0);
        let mut dqt1 = vec![0xFFu8, 0xDB, 0x00, 0x43, 0x01];
        dqt1.extend(chroma_q.iter().map(|&v| v as u8));
        out.extend_from_slice(&dqt1);

        let mut sof = vec![0xFFu8, 0xC0];
        let sof_len = 8 + 3 * frame.components.len();
        sof.push((sof_len >> 8) as u8);
        sof.push((sof_len & 0xFF) as u8);
        sof.push(frame.precision);
        sof.push((frame.height >> 8) as u8);
        sof.push((frame.height & 0xFF) as u8);
        sof.push((frame.width >> 8) as u8);
        sof.push((frame.width & 0xFF) as u8);
        sof.push(frame.components.len() as u8);
        for c in frame.components.iter() {
            sof.push(c.id);
            sof.push((c.h_sampling << 4) | c.v_sampling);
            sof.push(c.quant_table_id);
        }
        out.extend_from_slice(&sof);

        write_dht(&mut out, 0, 0, &DC_LUMA_BITS, &dc_luma_values());
        write_dht(&mut out, 1, 0, &AC_LUMA_BITS, &ac_luma_values());
        write_dht(&mut out, 0, 1, &DC_CHROMA_BITS, &dc_chroma_values());
        write_dht(&mut out, 1, 1, &AC_CHROMA_BITS, &ac_chroma_values());

        let scan_comps: Vec<JpgScanComponent> = comps.iter().enumerate().map(|(index, component)| JpgScanComponent { id: component.id, dc_table_id: if index == 0 { 0 } else { 1 }, ac_table_id: if index == 0 { 0 } else { 1 } }).collect();
        let mut sos = vec![0xFFu8, 0xDA];
        let sos_len = 6 + 2 * scan_comps.len();
        sos.push((sos_len >> 8) as u8);
        sos.push((sos_len & 0xFF) as u8);
        sos.push(scan_comps.len() as u8);
        for c in scan_comps.iter() {
            sos.push(c.id);
            sos.push((c.dc_table_id << 4) | c.ac_table_id);
        }
        sos.push(0);
        sos.push(63);
        sos.push(0);
        out.extend_from_slice(&sos);
        let components = comps.iter().flat_map(|component| [component.id, component.h_sampling, component.v_sampling]).collect();
        Ok(Self { bytes: out, pending: 0, pending_bits: 0, predictors: vec![0; comps.len()], components, next: 0, width: snap.image.width, height: snap.image.height, quality: options.quality })
    }

    /// ⏭️ Appends up to `budget` minimum coded units of `pixels` (RGBA, row major); `true` once all are written.
    pub fn advance(&mut self, pixels: &[u8], budget: usize) -> Result<bool, JpgError> {
        let (width, height) = (self.width as usize, self.height as usize);
        if pixels.len() != width * height * 4 {
            return Err(JpgError::Malformed("pixels length mismatch".into()));
        }
        let comps = self.components.as_chunks::<3>().0;
        let hmax = comps.iter().map(|component| component[1] as usize).max().unwrap_or(1);
        let vmax = comps.iter().map(|component| component[2] as usize).max().unwrap_or(1);
        let (mcus_x, mcus_y) = (width.div_ceil(8 * hmax), height.div_ceil(8 * vmax));
        let quality = i32::from(self.quality);
        let luma_q = quant_zigzag(&scale_quality(&STD_LUMA_Q, quality));
        let chroma_q = quant_zigzag(&scale_quality(&STD_CHROMA_Q, quality));
        let dc_luma = build_huffman(&DC_LUMA_BITS, &dc_luma_values())?;
        let ac_luma = build_huffman(&AC_LUMA_BITS, &ac_luma_values())?;
        let dc_chroma = build_huffman(&DC_CHROMA_BITS, &dc_chroma_values())?;
        let ac_chroma = build_huffman(&AC_CHROMA_BITS, &ac_chroma_values())?;
        let mut bw = BitWriter::new();
        (bw.bytes, bw.acc, bw.nbits) = (std::mem::take(&mut self.bytes), self.pending, self.pending_bits);
        let end = (mcus_x * mcus_y).min(self.next.saturating_add(budget.max(1)));
        for mcu in self.next..end {
            let (mx, my) = (mcu % mcus_x, mcu / mcus_x);
            for (index, component) in comps.iter().enumerate() {
                let (h, v) = (component[1] as usize, component[2] as usize);
                let (fx, fy) = (hmax / h, vmax / v);
                let (table_q, dc_table, ac_table) = if index == 0 { (&luma_q, &dc_luma, &ac_luma) } else { (&chroma_q, &dc_chroma, &ac_chroma) };
                for by in 0..v {
                    for bx in 0..h {
                        let ox = (mx * h + bx) * 8;
                        let oy = (my * v + by) * 8;
                        let mut block = [0f64; 64];
                        for r in 0..8 {
                            for c in 0..8 {
                                let mut sum = 0f64;
                                for dy in 0..fy {
                                    for dx in 0..fx {
                                        let at = (((oy + r) * fy + dy).min(height - 1) * width + ((ox + c) * fx + dx).min(width - 1)) * 4;
                                        let (yy, cb, cr) = rgb_to_ycbcr(pixels[at], pixels[at + 1], pixels[at + 2]);
                                        sum += [yy, cb, cr][index];
                                    }
                                }
                                block[r * 8 + c] = sum / (fx * fy) as f64 - 128.0;
                            }
                        }
                        let coeff = fdct_8x8(&block);
                        let mut zz = [0i32; 64];
                        for z in 0..64 {
                            zz[z] = (coeff[ZIGZAG_TO_NATURAL[z]] / table_q[z] as f64).round() as i32;
                        }
                        encode_block(&mut bw, &zz, &mut self.predictors[index], dc_table, ac_table)?;
                    }
                }
            }
        }
        self.next = end;
        (self.bytes, self.pending, self.pending_bits) = (bw.bytes, bw.acc, bw.nbits);
        Ok(end == mcus_x * mcus_y)
    }

    /// 🏁️ The complete stream; call once [`Self::advance`] answered `true`.
    pub fn finish(self) -> Vec<u8> {
        let mut bw = BitWriter::new();
        (bw.bytes, bw.acc, bw.nbits) = (self.bytes, self.pending, self.pending_bits);
        bw.flush();
        let mut out = bw.bytes;
        out.extend_from_slice(&[0xFF, 0xD9]);
        out
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn write_dht(out: &mut Vec<u8>, class: u8, id: u8, bits: &[u8; 16], values: &[u8]) {
    out.push(0xFF);
    out.push(0xC4);
    let len = 2 + 1 + 16 + values.len();
    out.push((len >> 8) as u8);
    out.push((len & 0xFF) as u8);
    out.push((class << 4) | id);
    out.extend_from_slice(bits);
    out.extend_from_slice(values);
}
//#endregion Encode
