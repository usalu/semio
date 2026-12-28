//! 🖼️ The encoder of one raster export run as a resumable job. Every format takes the image band by band and leaves its file in slices of at most
//! [`RASTER_SLICE_BYTES`]: PNG and JPEG write rows as they are read, WebP and GIF copy the bands into pages of at most one mebibyte first. Every
//! step is bounded; [`RasterCodec::retire_step`] frees one buffer at a time. Twin of `🟦️.ts`, which leaves PNG to its caller's writer.

use semio_framework_pixels::gif_encoding::GifEncodeJob;
use semio_framework_pixels::gif_quantize::{GifQuantizeJob, GifQuantizeOptions, GifQuantizeRefusal};
use semio_framework_pixels::jpeg_encoding::JpegRowEncoder;
use semio_framework_pixels::pages::PAGE_BYTES;
use semio_framework_pixels::png_encoding::PngRowEncoder;
use semio_framework_pixels::webp_encoding::{WebpEncodeJob, WebpRefusal, WebpTransform};

pub const RASTER_PIXELS_PER_TURN: usize = 16_384;
/// 🍰️ Most bytes one step appends to the caller's output.
pub const RASTER_SLICE_BYTES: usize = JpegRowEncoder::MAXIMUM_APPEND_BYTES;
const MATTE: [u8; 3] = [255; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterCodecRefusal {
    Size,
    Output,
    Encoder,
}

impl RasterCodecRefusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::Size => "drawing.export.raster-size",
            Self::Output => "drawing.export.download-size",
            Self::Encoder => "drawing.export.encoder",
        }
    }
}

/// ⚖️ Most bytes the next step copies, allocates and releases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RasterDemand {
    pub copied: usize,
    pub allocated: usize,
    pub released: usize,
}

enum Job {
    Png(PngRowEncoder, Vec<u8>),
    Jpeg(JpegRowEncoder, Vec<u8>),
    Webp(WebpEncodeJob),
    Quantize(GifQuantizeJob),
    Gif(GifEncodeJob),
}

pub struct RasterCodec {
    job: Job,
    width: usize,
    height: usize,
    page: Vec<u8>,
    taken: usize,
}

/// ✂️ The rows of `band` a paging encoder takes next, once it holds `received`: at most one mebibyte and whole units of eight; `None` when they lie outside the band.
fn piece(band: &[u8], first_row: u32, received: u32, width: usize) -> Option<&[u8]> {
    let stride = width * 4;
    let rest = band.get((received.checked_sub(first_row)? as usize) * stride..)?;
    let rows = (PAGE_BYTES / stride / 8 * 8).max(8);
    (!rest.is_empty()).then(|| &rest[..rest.len().min(rows * stride)])
}

impl RasterCodec {
    pub fn new(format: &str, width: u32, height: u32, quality: u8, dither: bool) -> Result<Self, RasterCodecRefusal> {
        let job = match format {
            "png" => PngRowEncoder::new(width, height).map(|job| Job::Png(job, Vec::with_capacity(PngRowEncoder::MAXIMUM_APPEND_BYTES))).map_err(|_| RasterCodecRefusal::Size),
            "jpg" => JpegRowEncoder::new(width, height, quality, MATTE)
                .map(|job| Job::Jpeg(job, Vec::with_capacity(JpegRowEncoder::MAXIMUM_APPEND_BYTES)))
                .map_err(|error| if error == "jpeg-extent" { RasterCodecRefusal::Size } else { RasterCodecRefusal::Encoder }),
            "webp" => WebpEncodeJob::new(width, height, WebpTransform::Auto).map(Job::Webp).map_err(|error| if error == WebpRefusal::Extent { RasterCodecRefusal::Size } else { RasterCodecRefusal::Encoder }),
            "gif" => GifQuantizeJob::new(width, height, GifQuantizeOptions { dither, matte: MATTE, ..Default::default() })
                .map(Job::Quantize)
                .map_err(|error| if error == GifQuantizeRefusal::Extent { RasterCodecRefusal::Size } else { RasterCodecRefusal::Encoder }),
            _ => Err(RasterCodecRefusal::Encoder),
        }?;
        Ok(Self { job, width: width as usize, height: height as usize, page: Vec::new(), taken: 0 })
    }

    /// 🌱️ Most bytes [`RasterCodec::new`] allocates: the GIF quantiser opens with its four histogram tables, a row writer with one page.
    pub fn birth_bytes(format: &str) -> usize {
        if format == "gif" { 5 * PAGE_BYTES } else { RASTER_SLICE_BYTES }
    }

    /// 🔢️ The first image row still to be read; a caller's band is used up once this passes its end.
    pub fn next_row(&self) -> u32 {
        match &self.job {
            Job::Png(job, _) => (job.progress().0 / (self.width as u64 * 4 + 1)) as u32,
            Job::Jpeg(job, _) => (job.progress().0 / self.width.div_ceil(8) as u64) as u32 * 8,
            Job::Webp(job) => job.received_rows(),
            Job::Quantize(job) => job.received_rows(),
            Job::Gif(_) => self.height as u32,
        }
    }

    /// 📏️ Bytes of one packed RGBA8 row.
    pub fn stride(&self) -> usize {
        self.width * 4
    }

    /// ⚖️ Bytes allocated by the encoder and the page being handed out; the difference across a step is what the step allocated or released.
    pub fn held_bytes(&self) -> usize {
        self.page.capacity()
            + match &self.job {
                Job::Png(_, page) | Job::Jpeg(_, page) => page.capacity(),
                Job::Webp(job) => job.held_bytes(),
                Job::Quantize(job) => job.held_bytes(),
                Job::Gif(job) => job.held_bytes(),
            }
    }

    /// 🎟️ What the next [`RasterCodec::advance`] needs at most: a paging encoder births up to two buffers or releases one.
    pub fn demand(&self) -> RasterDemand {
        match &self.job {
            Job::Png(..) | Job::Jpeg(..) => RasterDemand { copied: RASTER_SLICE_BYTES, ..Default::default() },
            Job::Webp(_) | Job::Quantize(_) if (self.next_row() as usize) < self.height => RasterDemand { copied: PAGE_BYTES, allocated: PAGE_BYTES, ..Default::default() },
            Job::Webp(_) | Job::Quantize(_) | Job::Gif(_) => RasterDemand { copied: RASTER_SLICE_BYTES, allocated: 2 * PAGE_BYTES, released: PAGE_BYTES },
        }
    }

    /// ▶️ One bounded step over `band`, the packed rows from `first_row`; `true` once the file is complete. The band is read only up to
    /// [`RasterCodec::next_row`]. At most [`RASTER_SLICE_BYTES`] are appended, so `output` grows step by step and may be drained between steps;
    /// `maximum` bounds what it holds, so a draining caller also counts the bytes it took.
    pub fn advance(&mut self, band: &[u8], first_row: u32, output: &mut Vec<u8>, maximum: usize) -> Result<bool, RasterCodecRefusal> {
        if self.taken < self.page.len() {
            let end = self.page.len().min(self.taken + RASTER_SLICE_BYTES);
            output.extend_from_slice(&self.page[self.taken..end]);
            self.taken = end;
            if end == self.page.len() {
                self.page = Vec::new();
                self.taken = 0;
            }
            return if output.len() > maximum { Err(RasterCodecRefusal::Output) } else { Ok(false) };
        }
        let (page, done) = match &mut self.job {
            Job::Png(job, page) => {
                page.clear();
                job.encode(band, first_row, page).map_err(|_| RasterCodecRefusal::Encoder)?;
                (page, job.done())
            }
            Job::Jpeg(job, page) => {
                page.clear();
                job.encode(band, first_row, page).map_err(|_| RasterCodecRefusal::Encoder)?;
                (page, job.done())
            }
            Job::Webp(job) => {
                if (job.received_rows() as usize) < self.height {
                    if let Some(rows) = piece(band, first_row, job.received_rows(), self.width) {
                        job.push_rows(rows, job.received_rows()).map_err(|_| RasterCodecRefusal::Encoder)?;
                    }
                    return Ok(false);
                }
                if !job.progress().done {
                    let done = job.advance(RASTER_PIXELS_PER_TURN).done;
                    return if done && job.output_length() > maximum { Err(RasterCodecRefusal::Output) } else { Ok(false) };
                }
                self.page = job.take_page().unwrap_or_default();
                return Ok(self.page.is_empty());
            }
            Job::Quantize(job) => {
                if (job.received_rows() as usize) < self.height {
                    if let Some(rows) = piece(band, first_row, job.received_rows(), self.width) {
                        job.push_rows(rows, job.received_rows()).map_err(|_| RasterCodecRefusal::Encoder)?;
                    }
                } else if !job.progress().done {
                    job.advance(RASTER_PIXELS_PER_TURN);
                } else {
                    let image = job.take_result().ok_or(RasterCodecRefusal::Encoder)?;
                    self.job = Job::Gif(GifEncodeJob::new(image).map_err(|_| RasterCodecRefusal::Encoder)?);
                }
                return Ok(false);
            }
            Job::Gif(job) => {
                if let Some(page) = job.take_page() {
                    self.page = page;
                    return Ok(false);
                }
                if job.progress().done {
                    return Ok(true);
                }
                job.advance(RASTER_PIXELS_PER_TURN).map_err(|_| RasterCodecRefusal::Encoder)?;
                return Ok(false);
            }
        };
        output.extend_from_slice(page);
        if output.len() > maximum { Err(RasterCodecRefusal::Output) } else { Ok(done) }
    }

    /// 🎟️ Most bytes the next [`RasterCodec::retire_step`] releases.
    pub fn retire_bytes(&self) -> usize {
        self.held_bytes().min(PAGE_BYTES)
    }

    /// 🧹️ Stops the encoder and releases one buffer; `true` once the rest is small enough to be dropped.
    pub fn retire_step(&mut self) -> bool {
        if !self.page.is_empty() {
            self.page = Vec::new();
            self.taken = 0;
            return false;
        }
        match &mut self.job {
            Job::Png(..) | Job::Jpeg(..) => true,
            Job::Webp(job) => {
                job.cancel();
                job.advance(1);
                job.released()
            }
            Job::Quantize(job) => {
                job.cancel();
                job.advance(1);
                job.released()
            }
            Job::Gif(job) => {
                job.cancel();
                let _ = job.advance(1);
                job.released()
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
