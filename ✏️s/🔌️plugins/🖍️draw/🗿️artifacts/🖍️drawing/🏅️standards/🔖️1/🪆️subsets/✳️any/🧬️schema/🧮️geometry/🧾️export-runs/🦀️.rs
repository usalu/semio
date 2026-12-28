//! 🧾️ What one export request runs: the refusals of its options, the serializer runs of its typed scales, their pixel limits and progress texts; twin of `🟦️.ts`.

use super::export_scales::{parse_scales, ScaleRefusal, EXPORT_SCALE_CAPACITY, EXPORT_SCALE_LIMIT};

/// 📏️ Largest file, or bundle of files, one export hands out: what the segmented download carries after base64.
pub const EXPORT_DOWNLOAD_BYTES: usize = 25_165_824;
/// 📐️ Longest side of a raster export. PNG and JPEG are painted and written in bands, so they have no pixel limit of their own; the written bytes are limited while they are written.
pub const EXPORT_SIDE_LIMIT: u64 = 16_384;
/// 🧠️ Working memory one raster encoder may need.
pub const EXPORT_WORKING_BYTES: u64 = 201_326_592;
const ENCODER_PIXELS: u64 = 16_777_216;
/// 🌫️ Largest RGBA8 image, with the reach of its effects around it, that blur and shadow are painted in as one piece.
pub const EXPORT_EFFECT_BYTES: f64 = 16_777_216.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportRefusal {
    QualityRange,
    QualityFormat,
    DitherFormat,
    ScalesFormat,
    ScalesConflict,
    Scales(ScaleRefusal),
    ScalesClipboard,
    RasterSize,
}

impl ExportRefusal {
    /// 🏷️ The fault code a notice table translates.
    pub fn code(self) -> &'static str {
        match self {
            Self::QualityRange => "drawing.export.quality-range",
            Self::QualityFormat => "drawing.export.quality-format",
            Self::DitherFormat => "drawing.export.dither-format",
            Self::ScalesFormat => "drawing.export.scales-format",
            Self::ScalesConflict => "drawing.export.scales-conflict",
            Self::Scales(ScaleRefusal::Empty) => "drawing.export.scales-empty",
            Self::Scales(ScaleRefusal::Syntax) => "drawing.export.scales-syntax",
            Self::Scales(ScaleRefusal::Range) => "drawing.export.scales-range",
            Self::Scales(ScaleRefusal::TooMany) => "drawing.export.scales-many",
            Self::ScalesClipboard => "drawing.export.scales-clipboard",
            Self::RasterSize => "drawing.export.raster-size",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExportRequest<'a> {
    pub format: &'a str,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub scale: Option<f64>,
    pub scales: Option<&'a str>,
    pub quality: Option<u32>,
    pub dither: bool,
    pub clipboard: bool,
}

/// 🗂️ The runs of one request, held inline.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExportPlan {
    scales: [f64; EXPORT_SCALE_CAPACITY],
    typed: usize,
    single: Option<f64>,
}

impl ExportPlan {
    pub fn runs(&self) -> usize {
        self.typed.max(1)
    }

    /// 🔍️ The scale the serializer of run `run` receives; the largest runs first, so that a refusal comes before any file is finished.
    pub fn scale(&self, run: usize) -> Option<f64> {
        if self.typed == 0 { self.single.filter(|_| run == 0) } else { self.scales[..self.typed].get(run).copied() }
    }

    /// 🏷️ The scale that names the file of run `run`; only typed scales do.
    pub fn name_scale(&self, run: usize) -> Option<f64> {
        (run < self.typed).then(|| self.scales[run])
    }
}

pub fn raster_format(format: &str) -> bool {
    matches!(format, "png" | "jpg" | "webp" | "gif")
}

/// 📐️ Whether the encoder of a raster format takes this size.
pub fn raster_fits(format: &str, width: u64, height: u64) -> bool {
    if width == 0 || height == 0 || width > EXPORT_SIDE_LIMIT || height > EXPORT_SIDE_LIMIT {
        return false;
    }
    let pixels = width * height;
    match format {
        "png" | "jpg" => true,
        "webp" => pixels <= ENCODER_PIXELS && pixels * 13 + 2_097_152 <= EXPORT_WORKING_BYTES,
        "gif" => pixels <= ENCODER_PIXELS && pixels * 4 + 8_388_608 <= EXPORT_WORKING_BYTES,
        _ => false,
    }
}

/// 🔭️ The largest scale in hundredths, up to the typed limit, whose image of `world` the format takes.
pub fn largest_fitting_scale(format: &str, world: [f64; 2]) -> Option<f64> {
    let side = |length: f64, scale: f64| (length * scale - 1e-9).ceil().max(1.0) as u64;
    let fits = |hundredths: u32| {
        let scale = f64::from(hundredths) / 100.0;
        raster_fits(format, side(world[0], scale), side(world[1], scale))
    };
    let (mut low, mut high) = (0, EXPORT_SCALE_LIMIT as u32 * 100);
    while low < high {
        let middle = (low + high).div_ceil(2);
        if fits(middle) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    (low > 0).then(|| f64::from(low) / 100.0)
}

/// 🌫️ Whether an image whose effects reach `spread` pixels beyond their content is painted in one piece.
pub fn effects_fit(width: u32, height: u32, spread: f64) -> bool {
    spread <= 0.0 || (f64::from(width) + 2.0 * spread) * (f64::from(height) + 2.0 * spread) * 4.0 <= EXPORT_EFFECT_BYTES
}

/// 🌫️ The largest scale in hundredths, below `scale`, at which the effects of an image refused at `scale` fit. `depth` is how many effect scopes are nested; each may round its reach up by three pixels.
pub fn largest_effect_scale(width: u32, height: u32, scale: f64, spread: f64, depth: u32) -> Option<f64> {
    if !(scale > 0.0) || !scale.is_finite() || !(spread >= 0.0) || !spread.is_finite() {
        return None;
    }
    let fits = |hundredths: u32| {
        let ratio = f64::from(hundredths) / 100.0 / scale;
        let side = |length: u32| (f64::from(length) * ratio).ceil().max(1.0) as u32;
        effects_fit(side(width), side(height), spread * ratio + 3.0 * f64::from(depth))
    };
    let (mut low, mut high) = (0, (scale.min(EXPORT_SCALE_LIMIT) * 100.0).floor() as u32);
    while low < high {
        let middle = (low + high).div_ceil(2);
        if fits(middle) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    (low > 0).then(|| f64::from(low) / 100.0)
}

/// 🧾️ Refuses options a format does not take and reads the typed scales.
pub fn plan_export(request: &ExportRequest<'_>) -> Result<ExportPlan, ExportRefusal> {
    if let Some(quality) = request.quality {
        if !(1..=100).contains(&quality) {
            return Err(ExportRefusal::QualityRange);
        }
        if request.format != "jpg" {
            return Err(ExportRefusal::QualityFormat);
        }
    }
    if request.dither && request.format != "gif" {
        return Err(ExportRefusal::DitherFormat);
    }
    let mut plan = ExportPlan { single: request.scale, ..Default::default() };
    let Some(text) = request.scales else { return Ok(plan) };
    if !raster_format(request.format) {
        return Err(ExportRefusal::ScalesFormat);
    }
    if request.scale.is_some() || request.width.is_some() || request.height.is_some() {
        return Err(ExportRefusal::ScalesConflict);
    }
    let scales = parse_scales(text).map_err(ExportRefusal::Scales)?;
    if request.clipboard && scales.len() > 1 {
        return Err(ExportRefusal::ScalesClipboard);
    }
    plan.scales[..scales.len()].copy_from_slice(&scales);
    plan.scales[..scales.len()].reverse();
    plan.typed = scales.len();
    Ok(plan)
}

/// 🚦️ Checks every run against the encoder before the first one starts. `world` is the exported extent in document units.
pub fn check_sizes(request: &ExportRequest<'_>, plan: &ExportPlan, world: [f64; 2]) -> Result<(), ExportRefusal> {
    if !raster_format(request.format) {
        return Ok(());
    }
    for run in 0..plan.runs() {
        let scale = plan.scale(run).unwrap_or(1.0);
        let side = |given: Option<u32>, length: f64| given.map_or_else(|| (length * scale - 1e-9).ceil().max(1.0) as u64, u64::from);
        if !raster_fits(request.format, side(request.width, world[0]), side(request.height, world[1])) {
            return Err(ExportRefusal::RasterSize);
        }
    }
    Ok(())
}

/// 📢️ The progress text of run `run` (from 0) of `runs`, empty for a single run.
pub fn run_preview(run: usize, runs: usize) -> &'static [u8] {
    if runs < 2 || runs > EXPORT_SCALE_CAPACITY || run >= runs {
        return b"";
    }
    RUN_PREVIEWS[runs * (runs - 1) / 2 - 1 + run]
}

/// 🗳️ What the export section of the inspector holds, kept as `name:value` panel settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSettings<'a> {
    pub format: &'a str,
    pub quality: u32,
    pub scales: &'a str,
    pub dither: bool,
}

pub const EXPORT_SETTING_PREFIX: &str = "export";
pub const EXPORT_PANEL_FORMATS: [&str; 11] = ["png", "jpg", "webp", "gif", "svg", "pdf", "eps", "dxf", "dwg", "txt", "json"];
pub const EXPORT_DEFAULT_QUALITY: u32 = 90;

fn setting(name: &str, value: &str) -> bool {
    match name {
        "exportFormat" => EXPORT_PANEL_FORMATS.contains(&value),
        "exportQuality" => value.bytes().all(|byte| byte.is_ascii_digit()) && value.parse::<u32>().is_ok_and(|quality| (1..=100).contains(&quality)),
        "exportScales" => parse_scales(value).is_ok(),
        "exportDither" => value == "true" || value == "false",
        _ => false,
    }
}

/// 📖️ The settings named by `ids`; an unknown or invalid one is ignored.
pub fn export_settings<'a>(ids: impl IntoIterator<Item = &'a str>) -> ExportSettings<'a> {
    let mut settings = ExportSettings { format: "png", quality: EXPORT_DEFAULT_QUALITY, scales: "1", dither: false };
    for (name, value) in ids.into_iter().filter_map(|id| id.split_once(':')).filter(|(name, value)| setting(name, value)) {
        match name {
            "exportFormat" => settings.format = value,
            "exportQuality" => settings.quality = value.parse().unwrap_or(EXPORT_DEFAULT_QUALITY),
            "exportScales" => settings.scales = value,
            _ => settings.dither = value == "true",
        }
    }
    settings
}

/// 💾️ `settings` with `name` set to `value`; `None` refuses the value.
pub fn choose_export_setting(settings: &[String], name: &str, value: &str) -> Option<Vec<String>> {
    let value = value.trim();
    setting(name, value).then(|| settings.iter().filter(|id| id.split_once(':').is_none_or(|(held, _)| held != name)).cloned().chain([format!("{name}:{value}")]).collect())
}

const RUN_PREVIEWS: [&[u8]; 35] = [
    br#"{"en":"Export 1 of 2","de":"Export 1 von 2"}"#,
    br#"{"en":"Export 2 of 2","de":"Export 2 von 2"}"#,
    br#"{"en":"Export 1 of 3","de":"Export 1 von 3"}"#,
    br#"{"en":"Export 2 of 3","de":"Export 2 von 3"}"#,
    br#"{"en":"Export 3 of 3","de":"Export 3 von 3"}"#,
    br#"{"en":"Export 1 of 4","de":"Export 1 von 4"}"#,
    br#"{"en":"Export 2 of 4","de":"Export 2 von 4"}"#,
    br#"{"en":"Export 3 of 4","de":"Export 3 von 4"}"#,
    br#"{"en":"Export 4 of 4","de":"Export 4 von 4"}"#,
    br#"{"en":"Export 1 of 5","de":"Export 1 von 5"}"#,
    br#"{"en":"Export 2 of 5","de":"Export 2 von 5"}"#,
    br#"{"en":"Export 3 of 5","de":"Export 3 von 5"}"#,
    br#"{"en":"Export 4 of 5","de":"Export 4 von 5"}"#,
    br#"{"en":"Export 5 of 5","de":"Export 5 von 5"}"#,
    br#"{"en":"Export 1 of 6","de":"Export 1 von 6"}"#,
    br#"{"en":"Export 2 of 6","de":"Export 2 von 6"}"#,
    br#"{"en":"Export 3 of 6","de":"Export 3 von 6"}"#,
    br#"{"en":"Export 4 of 6","de":"Export 4 von 6"}"#,
    br#"{"en":"Export 5 of 6","de":"Export 5 von 6"}"#,
    br#"{"en":"Export 6 of 6","de":"Export 6 von 6"}"#,
    br#"{"en":"Export 1 of 7","de":"Export 1 von 7"}"#,
    br#"{"en":"Export 2 of 7","de":"Export 2 von 7"}"#,
    br#"{"en":"Export 3 of 7","de":"Export 3 von 7"}"#,
    br#"{"en":"Export 4 of 7","de":"Export 4 von 7"}"#,
    br#"{"en":"Export 5 of 7","de":"Export 5 von 7"}"#,
    br#"{"en":"Export 6 of 7","de":"Export 6 von 7"}"#,
    br#"{"en":"Export 7 of 7","de":"Export 7 von 7"}"#,
    br#"{"en":"Export 1 of 8","de":"Export 1 von 8"}"#,
    br#"{"en":"Export 2 of 8","de":"Export 2 von 8"}"#,
    br#"{"en":"Export 3 of 8","de":"Export 3 von 8"}"#,
    br#"{"en":"Export 4 of 8","de":"Export 4 von 8"}"#,
    br#"{"en":"Export 5 of 8","de":"Export 5 von 8"}"#,
    br#"{"en":"Export 6 of 8","de":"Export 6 von 8"}"#,
    br#"{"en":"Export 7 of 8","de":"Export 7 von 8"}"#,
    br#"{"en":"Export 8 of 8","de":"Export 8 von 8"}"#,
];

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
