//! 🖼️ BitmapSnapshot — the classic overlapping-model wave function collapse PROBLEM: an INPUT
//! bitmap (palette + owned row-major palette indices), an OUTPUT specification (size and
//! periodicity), the OVERLAPPING MODEL parameters (pattern size `N`, D4 symmetry expansion,
//! periodic input, optional ground colour), and per-pixel PINS the solve must respect. The solved
//! output bitmap, the contradiction verdict and the entropy map are never stored here: they are an
//! INFERENCE (`../💡️inferences/🦀️.rs`) over this spec, exactly as the assembly artifact's own
//! solve is — only the PROBLEM is authored, the SOLUTION is derived.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Ids
pub const WFC_BITMAP_DOCUMENT_SCHEMA: &str = "s.wfc.bitmap";

/// 📥️ The formats a bitmap opens: a picture as its sample, or a whole document.
pub const WFC_BITMAP_IMPORT_STDIO_KINDS: &[&str] = &["stdio.bmp", "stdio.gif", "stdio.jpg", "stdio.json", "stdio.png", "stdio.tiff", "stdio.txt"];

/// 📤️ The formats a bitmap writes: the solved output as a picture, or the whole document.
pub const WFC_BITMAP_EXPORT_STDIO_KINDS: &[&str] = &["stdio.bmp", "stdio.gif", "stdio.jpg", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.tiff", "stdio.txt"];

/// 🎨️ The largest palette a document may carry — one byte per pixel is the whole point of the
/// owned index buffer, so index 255 is the ceiling and 256 entries the count.
pub const BITMAP_MAX_PALETTE: usize = 256;

/// 🖼️ The largest input/output edge length. `512 × 512` is one quarter of a mebibyte of indices,
/// which is what a single `set-input-pixels` region write may carry before the guest's contiguous
/// allocation ceiling (64 KiB, project memory `guest-contiguous-request-ceiling`) is the binding
/// constraint rather than this one.
pub const BITMAP_MAX_EDGE: u32 = 512;
//#endregion 🔖️Ids



//#region 🔖️Color
/// 🎨️ One straight-alpha sRGB palette entry, 0–255 per channel — integers, not floats, so a
/// committed fixture never depends on a float print convention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapColor {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}

impl BitmapColor {
    pub const fn opaque(r: u32, g: u32, b: u32) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// 🎨️ The `[r, g, b, a]` 0..1 float quadruple the canvas host's own `fill.color` record takes.
    pub fn to_unit_rgba(self) -> [f64; 4] {
        [f64::from(self.r) / 255.0, f64::from(self.g) / 255.0, f64::from(self.b) / 255.0, f64::from(self.a) / 255.0]
    }
}
//#endregion 🔖️Color

//#region 🔖️Input
/// 🖼️ Authored row-major palette indices, exactly one owned octet per pixel.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase")]
pub struct BitmapInput {
    pub width: u32,
    pub height: u32,
    pub palette: Vec<BitmapColor>,
    #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")]
    pub pixels: Vec<u8>,
}

impl Default for BitmapInput {
    fn default() -> Self {
        Self { width: 1, height: 1, palette: vec![BitmapColor::opaque(0, 0, 0)], pixels: vec![0] }
    }
}

impl BitmapInput {
    /// 🖼️ The owned index buffer borrowed in place, or `None` when its length does not match exactly
    /// `width * height` bytes.
    pub fn indices(&self) -> Option<&[u8]> {
        (self.pixels.len() == (self.width as usize) * (self.height as usize)).then_some(self.pixels.as_slice())
    }

    /// 💧️ The palette index under cell `(x, y)`, `None` outside the sample or for a buffer that does not decode.
    pub fn cell(&self, x: u32, y: u32) -> Option<u8> {
        (x < self.width && y < self.height).then(|| self.indices()).flatten().map(|buffer| buffer[y as usize * self.width as usize + x as usize])
    }

    /// 🪣️ Floods the 4-connected region of equal indices around `(x, y)` with `color`: `None` outside the sample, `Some(None)` when
    /// the region already holds `color`, else the bounding box `(x, y, width, height)` with its repainted row-major pixels.
    pub fn flood_region(&self, x: u32, y: u32, color: u8) -> Option<Option<(u32, u32, u32, u32, Vec<u8>)>> {
        let from = self.cell(x, y)?;
        if from == color {
            return Some(None);
        }
        let buffer = self.indices()?;
        let width = self.width as usize;
        let mut filled = vec![false; buffer.len()];
        let mut stack = vec![y as usize * width + x as usize];
        filled[stack[0]] = true;
        let (mut left, mut top, mut right, mut bottom) = (x, y, x, y);
        while let Some(at) = stack.pop() {
            let (cx, cy) = ((at % width) as u32, (at / width) as u32);
            (left, right, top, bottom) = (left.min(cx), right.max(cx), top.min(cy), bottom.max(cy));
            let neighbours = [(cx > 0).then(|| at - 1), (cx + 1 < self.width).then(|| at + 1), (cy > 0).then(|| at - width), (cy + 1 < self.height).then(|| at + width)];
            for next in neighbours.into_iter().flatten() {
                if !filled[next] && buffer[next] == from {
                    filled[next] = true;
                    stack.push(next);
                }
            }
        }
        let (region_width, region_height) = (right - left + 1, bottom - top + 1);
        let mut pixels = Vec::with_capacity(region_width as usize * region_height as usize);
        for row in top..=bottom {
            for column in left..=right {
                let at = row as usize * width + column as usize;
                pixels.push(if filled[at] { color } else { buffer[at] });
            }
        }
        Some(Some((left, top, region_width, region_height, pixels)))
    }
}
//#endregion 🔖️Input

//#region 🔖️Output
/// 🧩️ What the solve must produce — a size and whether the output torus wraps. The pixels
/// themselves are inferred, never persisted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase")]
pub struct BitmapOutputSpec {
    pub width: u32,
    pub height: u32,
    pub periodic: bool,
}

impl Default for BitmapOutputSpec {
    fn default() -> Self {
        Self { width: 1, height: 1, periodic: false }
    }
}
//#endregion 🔖️Output

//#region 🔖️Model
/// ⚙️ Overlapping-model parameters. `symmetry` is the classic `1..=8` D4 expansion count: the first
/// `symmetry` elements of `Transform2d::ALL` are applied to every extracted window before
/// deduplication, so `1` learns the sample verbatim and `8` learns it under the full dihedral
/// group. `ground`, when set, is a palette index every bottom-row output cell is forced to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase")]
pub struct BitmapOverlappingModel {
    pub pattern_size: u32,
    pub symmetry: u32,
    pub periodic_input: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<u32>,
}

impl Default for BitmapOverlappingModel {
    fn default() -> Self {
        Self { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None }
    }
}

/// ⚙️ The inclusive pattern-size window this artifact admits — `N = 1` learns single pixels (no
/// overlap information at all) and `N > 5` explodes the pattern universe past what a bounded
/// inference step budget can compile.
pub const BITMAP_PATTERN_SIZE_RANGE: (u32, u32) = (2, 5);

/// ⚙️ The inclusive D4 expansion count.
pub const BITMAP_SYMMETRY_RANGE: (u32, u32) = (1, 8);
//#endregion 🔖️Model

//#region 🔖️Pinned
/// 📌️ One output cell pre-assigned to a palette colour — a hard domain restriction the solve must
/// respect, never something the solve writes back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapPinnedPixel {
    pub x: u32,
    pub y: u32,
    pub color: u32,
}

/// 📌️ The canonical id-key of one pin — pins carry no author-visible id, so the diff machinery
/// keys them by their own coordinates, which is exactly what makes a pin point-invertible.
pub fn pin_key(x: u32, y: u32) -> String {
    format!("{x}:{y}")
}
//#endregion 🔖️Pinned

//#region 🔖️Restricted
/// 🚧️ One palette colour a partially collapsed output cell may still take. A cell with rows takes only those colours; rows are unique and ordered by row, column, then colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapRestrictedPixel {
    pub x: u32,
    pub y: u32,
    pub color: u32,
}

/// 📍️ The address of one output cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapPixel {
    pub x: u32,
    pub y: u32,
}

/// 🚧️ The colours the cell at `(x, y)` is restricted to; empty when it is unrestricted.
pub fn restricted_colors(restricted: &[BitmapRestrictedPixel], x: u32, y: u32) -> impl Iterator<Item = u32> + '_ {
    let start = restricted.partition_point(|row| (row.y, row.x) < (y, x));
    restricted[start..].iter().take_while(move |row| (row.y, row.x) == (y, x)).map(|row| row.color)
}

/// 🚧️ The restriction rows after the cells `cells` take exactly the colours `allowed` names for them; a cell without rows is released.
pub fn restricted_with(restricted: &[BitmapRestrictedPixel], cells: &[BitmapPixel], allowed: &[BitmapRestrictedPixel]) -> Vec<BitmapRestrictedPixel> {
    let addressed: std::collections::BTreeSet<(u32, u32)> = cells.iter().map(|cell| (cell.y, cell.x)).collect();
    let mut next: Vec<BitmapRestrictedPixel> = restricted.iter().filter(|row| !addressed.contains(&(row.y, row.x))).chain(allowed).copied().collect();
    next.sort_unstable_by_key(|row| (row.y, row.x, row.color));
    next
}

/// 🗜️ The word of a rectangle pixel an edit leaves alone.
pub const PIXEL_KEEP: u16 = u16::MAX;
/// 📍️ The pin word of a pixel that loses its pin; every smaller word is a palette index.
pub const PIXEL_UNPIN: u16 = u16::MAX - 1;

/// ▭️ The output rectangle a packed edit speaks about, row-major.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitmapPixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl BitmapPixelRect {
    pub fn area(self) -> usize {
        (self.width as usize).saturating_mul(self.height as usize)
    }

    /// 📍️ The pixel of word `at`.
    pub fn pixel(self, at: usize) -> (u32, u32) {
        (self.x + at as u32 % self.width.max(1), self.y + at as u32 / self.width.max(1))
    }

    /// 🔲️ Whether the rectangle has pixels and its edges are numbers; it may reach past an output that has shrunk.
    pub fn well_formed(self) -> bool {
        self.width > 0 && self.height > 0 && self.x.checked_add(self.width).is_some() && self.y.checked_add(self.height).is_some()
    }

    /// 🧮️ The smallest rectangle around `pixels`.
    pub fn around(pixels: impl IntoIterator<Item = (u32, u32)>) -> Option<Self> {
        let mut bounds: Option<(u32, u32, u32, u32)> = None;
        for (x, y) in pixels {
            bounds = Some(bounds.map_or((x, y, x, y), |(left, top, right, bottom)| (left.min(x), top.min(y), right.max(x), bottom.max(y))));
        }
        bounds.map(|(left, top, right, bottom)| Self { x: left, y: top, width: right - left + 1, height: bottom - top + 1 })
    }
}

const BASE64_DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 📏️ The characters `bytes` bytes take.
pub fn packed_len(bytes: usize) -> usize {
    bytes.div_ceil(3) * 4
}

/// 🔢️ The bytes a packed text holds; `None` when its length is not that of padded base64.
pub fn packed_bytes(text: &str) -> Option<usize> {
    if text.len() % 4 != 0 {
        return None;
    }
    Some(text.len() / 4 * 3 - text.bytes().rev().take(2).take_while(|digit| *digit == b'=').count())
}

/// 📥️ Byte `at` of a packed text, read without unpacking the rest.
pub fn packed_byte(text: &str, at: usize) -> Option<u8> {
    if at >= packed_bytes(text)? {
        return None;
    }
    let group = text.as_bytes().get(at / 3 * 4..at / 3 * 4 + 4)?;
    let mut bits = 0u32;
    for digit in group {
        let value = if *digit == b'=' { 0 } else { BASE64_DIGITS.iter().position(|known| known == digit)? as u32 };
        bits = bits << 6 | value;
    }
    Some((bits >> (16 - 8 * (at % 3))) as u8)
}

/// 🔬️ The narrow spellings of `PIXEL_KEEP` and `PIXEL_UNPIN`.
const NARROW_KEEP: u8 = u8::MAX;
const NARROW_UNPIN: u8 = u8::MAX - 1;

/// 📏️ The bytes each of the `area` words of `text` takes: one while every word fits a byte, else two.
pub fn packed_stride(text: &str, area: usize) -> Option<usize> {
    let bytes = packed_bytes(text)?;
    if area == 0 {
        None
    } else if bytes == area {
        Some(1)
    } else {
        (bytes == area.saturating_mul(2)).then_some(2)
    }
}

/// 📥️ Word `at` of the `area` packed words.
pub fn packed_word(text: &str, at: usize, area: usize) -> Option<u16> {
    if at >= area {
        return None;
    }
    Some(match packed_stride(text, area)? {
        1 => match packed_byte(text, at)? {
            NARROW_KEEP => PIXEL_KEEP,
            NARROW_UNPIN => PIXEL_UNPIN,
            byte => u16::from(byte),
        },
        _ => u16::from_le_bytes([packed_byte(text, at * 2)?, packed_byte(text, at * 2 + 1)?]),
    })
}

/// 🗜️ Whether `word` fits one byte.
pub fn narrow_word(word: u16) -> bool {
    word < u16::from(NARROW_UNPIN) || word >= PIXEL_UNPIN
}

/// 📤️ Appends bytes to a packed text one at a time, so that a caller with a reserved string never allocates.
#[derive(Clone, Copy, Debug, Default)]
pub struct BitmapPacker {
    held: [u8; 3],
    len: u8,
}

impl BitmapPacker {
    pub fn push(&mut self, text: &mut String, byte: u8) {
        self.held[usize::from(self.len)] = byte;
        self.len += 1;
        if self.len == 3 {
            self.flush(text);
        }
    }

    pub fn push_word(&mut self, text: &mut String, word: u16, stride: usize) {
        match stride {
            1 => self.push(text, match word {
                PIXEL_KEEP => NARROW_KEEP,
                PIXEL_UNPIN => NARROW_UNPIN,
                word => word as u8,
            }),
            _ => {
                for byte in word.to_le_bytes() {
                    self.push(text, byte);
                }
            }
        }
    }

    /// 🏁️ Writes the last, padded group.
    pub fn finish(&mut self, text: &mut String) {
        if self.len > 0 {
            self.flush(text);
        }
    }

    fn flush(&mut self, text: &mut String) {
        let len = usize::from(self.len);
        self.held[len..].fill(0);
        let bits = u32::from(self.held[0]) << 16 | u32::from(self.held[1]) << 8 | u32::from(self.held[2]);
        for digit in 0..4 {
            text.push(if digit <= len { char::from(BASE64_DIGITS[(bits >> (18 - 6 * digit) & 63) as usize]) } else { '=' });
        }
        self.len = 0;
    }
}

/// 📤️ Packs `words`, one byte each when all of them fit.
pub fn pack_words(words: &[u16]) -> String {
    let stride = if words.iter().all(|word| narrow_word(*word)) { 1 } else { 2 };
    let mut text = String::with_capacity(packed_len(words.len() * stride));
    let mut packer = BitmapPacker::default();
    for word in words {
        packer.push_word(&mut text, *word, stride);
    }
    packer.finish(&mut text);
    text
}

/// 📤️ Packs `bytes`.
pub fn pack_bytes(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(packed_len(bytes.len()));
    let mut packer = BitmapPacker::default();
    for byte in bytes {
        packer.push(&mut text, *byte);
    }
    packer.finish(&mut text);
    text
}

/// 📍️ The pin word of a pixel's pin after an edit.
pub fn pin_word(color: Option<u32>) -> u16 {
    color.map_or(PIXEL_UNPIN, |color| color as u16)
}

/// 🎨️ The colours of one packed allowed-colour set.
pub fn packed_colors(set: &str) -> impl Iterator<Item = u32> + '_ {
    (0..packed_bytes(set).unwrap_or(0)).map_while(|at| packed_byte(set, at).map(u32::from))
}

/// 📤️ The word of `colors` in `sets`, adding the set unless one of the last few already is it.
pub fn set_word(sets: &mut Vec<String>, colors: impl Iterator<Item = u32>) -> u16 {
    let set = pack_bytes(&colors.map(|color| color as u8).collect::<Vec<_>>());
    let at = sets.iter().enumerate().rev().take(SETS_SEARCHED).find(|(_, held)| **held == set).map(|(at, _)| at);
    at.unwrap_or_else(|| {
        sets.push(set);
        sets.len() - 1
    }) as u16
}

/// 🔎️ How far back a new allowed-colour set looks for its twin.
pub const SETS_SEARCHED: usize = 8;

/// 🎯️ Whether `(x, y)` can still take the pin word `word`: the pixel is on the output, the colour is in the palette and no restriction
/// excludes it. A packed edit skips the pixels that cannot, because it may be replayed over another user's later edits.
pub fn takes_pin(snapshot: &BitmapSnapshot, x: u32, y: u32, word: u16) -> bool {
    if x >= snapshot.output.width || y >= snapshot.output.height {
        return false;
    }
    if word == PIXEL_UNPIN {
        return true;
    }
    let mut allowed = restricted_colors(&snapshot.restricted, x, y).peekable();
    usize::from(word) < snapshot.input.palette.len() && (allowed.peek().is_none() || allowed.any(|color| color == u32::from(word)))
}

/// 🎨️ The colours of a packed set that are still in the palette.
pub fn surviving_colors(set: &str, palette: usize) -> impl Iterator<Item = u32> + '_ {
    packed_colors(set).take_while(move |color| (*color as usize) < palette)
}

/// 🚧️ Whether `(x, y)` can still take the set: the pixel is on the output and the set releases it or keeps a colour of the palette.
pub fn takes_set(snapshot: &BitmapSnapshot, x: u32, y: u32, set: &str) -> bool {
    x < snapshot.output.width && y < snapshot.output.height && packed_byte(set, 0).is_none_or(|color| usize::from(color) < snapshot.input.palette.len())
}

/// 📍️ Whether giving `(x, y)` the set releases its pin of `color`.
pub fn releases_pin(snapshot: &BitmapSnapshot, x: u32, y: u32, set: &str, color: u32) -> bool {
    takes_set(snapshot, x, y, set) && packed_byte(set, 0).is_some() && surviving_colors(set, snapshot.input.palette.len()).all(|allowed| allowed != color)
}

/// 🖍️ The pin word of a colour read from a payload; a colour no word can spell is one no palette holds.
pub fn color_word(color: u32) -> u16 {
    u16::try_from(color).map_or(PIXEL_UNPIN - 1, |word| word.min(PIXEL_UNPIN - 1))
}

/// 🧩️ The rectangle from the origin a complete solution covers, read from the payload alone: its last pin is the far corner.
pub fn solution_rect(pins: &[BitmapPinnedPixel]) -> Option<BitmapPixelRect> {
    let last = pins.last()?;
    let (width, height) = (last.x.checked_add(1)?, last.y.checked_add(1)?);
    ((width as usize).checked_mul(height as usize)? == pins.len()).then_some(BitmapPixelRect { x: 0, y: 0, width, height })
}
//#endregion 🔖️Restricted

//#region 🔖️Solver
/// 🎯️ Which unresolved cell the solver collapses next — the wire twin of the engine's `ObserveHeuristic`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum BitmapHeuristic {
    #[default]
    WeightedEntropy,
    Mrv,
    Scanline,
}

impl BitmapHeuristic {
    pub const ALL: [BitmapHeuristic; 3] = [BitmapHeuristic::WeightedEntropy, BitmapHeuristic::Mrv, BitmapHeuristic::Scanline];

    /// 🔤️ The wire token of this heuristic.
    pub fn label(self) -> &'static str {
        match self {
            BitmapHeuristic::WeightedEntropy => "weighted-entropy",
            BitmapHeuristic::Mrv => "mrv",
            BitmapHeuristic::Scanline => "scanline",
        }
    }

    /// 🔤️ The heuristic a wire token names.
    pub fn parse(token: &str) -> Option<BitmapHeuristic> {
        Self::ALL.into_iter().find(|heuristic| heuristic.label() == token)
    }
}

/// 🎰️ Which restart schedule the solver follows once an attempt spends its backtrack budget — the wire twin of the engine's `RestartSchedule`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum BitmapRestartKind {
    #[default]
    Never,
    Fixed,
    Geometric,
    Luby,
}

impl BitmapRestartKind {
    pub const ALL: [BitmapRestartKind; 4] = [BitmapRestartKind::Never, BitmapRestartKind::Fixed, BitmapRestartKind::Geometric, BitmapRestartKind::Luby];

    /// 🔤️ The wire token of this restart kind.
    pub fn label(self) -> &'static str {
        match self {
            BitmapRestartKind::Never => "never",
            BitmapRestartKind::Fixed => "fixed",
            BitmapRestartKind::Geometric => "geometric",
            BitmapRestartKind::Luby => "luby",
        }
    }

    /// 🔤️ The restart kind a wire token names.
    pub fn parse(token: &str) -> Option<BitmapRestartKind> {
        Self::ALL.into_iter().find(|kind| kind.label() == token)
    }
}

/// 🎰️ The restart schedule: `never` carries neither `base` nor `factor`; `fixed` and `luby` carry a `base >= 1` and no
/// `factor`; `geometric` carries a `base >= 1` and a finite `factor > 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapRestart {
    pub kind: BitmapRestartKind,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

/// ⚙️ The persisted solver settings — PERSISTED, authored only via `change-solver`, never ambient: the solve
/// inference's `DepHash` caching is sound only because `compute` is a pure function of snapshot content. The default
/// reproduces the engine's `WfcJobConfig::default()`: weighted entropy, unlimited backtracks, no restarts, one attempt.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapSolver {
    pub heuristic: BitmapHeuristic,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_backtracks: Option<u64>,
    pub restart: BitmapRestart,
    pub max_attempts: u32,
}

impl Default for BitmapSolver {
    fn default() -> Self {
        Self { heuristic: BitmapHeuristic::WeightedEntropy, max_backtracks: None, restart: BitmapRestart::default(), max_attempts: 1 }
    }
}

/// 📽️ The solver is one fixed-size copy root of the snapshot projection, exactly like a scalar: it is sealed, immutable and owns no allocation.
unsafe impl semio_framework_value::__private::snapshot_projection::ImmutableRootProjection for BitmapSolver {
    fn root_native_copy() -> Option<semio_framework_value::retained_clone::RetainedCopy<Self>> {
        Some(semio_framework_value::retained_clone::RetainedCopy::new())
    }
    fn root_projection_demand(_: semio_framework_value::RetainedCloneRef<'_, Self>) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() })
    }
    fn root_projection_work_demand(_: semio_framework_value::RetainedCloneRef<'_, Self>) -> Result<u64, semio_framework_value::ValueError> {
        Ok(1)
    }
    fn project_root_into<'r>(original: semio_framework_value::RetainedCloneRef<'_, Self>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        if output.is_some() {
            return Err(semio_framework_value::ValueError::invariant("solver projection output occupied / Die Ausgabe der Löser-Projektion ist belegt"));
        }
        let demand = Self::root_projection_demand(original)?;
        if effect.remaining_work_units()? < 1 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) {
            return Ok(reply.complete(Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))));
        }
        if !effect.performed(1)? {
            return Ok(reply.complete(Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "solver projection exceeded Work / Die Löser-Projektion hat ihr Arbeitsbudget überschritten").into())));
        }
        *output = Some(*original.get());
        Ok(reply.complete(Ok(semio_framework_value::RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
    fn recover_project_root_into<'r>(_: semio_framework_value::RetainedCloneRef<'_, Self>, _: &mut Option<Self>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, _: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::invariant("solver projection has no unrecorded callback / Die Löser-Projektion hat keinen nicht aufgezeichneten Rückruf"))
    }
}

impl BitmapSolver {
    /// 🛡️ Why these settings are refused, `None` when they are admissible: at least one attempt and restart parameters that
    /// match the kind (`fixed`/`luby` a `base >= 1`, `geometric` also a finite `factor > 1`, `never` none).
    pub fn refusal(&self) -> Option<&'static str> {
        if self.max_attempts == 0 {
            return Some("The attempt count must be at least 1. / Die Zahl der Versuche muss mindestens 1 sein.");
        }
        let BitmapRestart { kind, base, factor } = self.restart;
        match kind {
            BitmapRestartKind::Never if base.is_some() || factor.is_some() => Some("The never restart takes no base and no factor. / Der Neustart never nimmt weder Basis noch Faktor."),
            BitmapRestartKind::Fixed | BitmapRestartKind::Luby if base.is_none_or(|base| base == 0) || factor.is_some() => Some("The fixed and luby restarts take a base of at least 1 and no factor. / Die Neustarts fixed und luby nehmen eine Basis von mindestens 1 und keinen Faktor."),
            BitmapRestartKind::Geometric if base.is_none_or(|base| base == 0) || factor.is_none_or(|factor| !factor.is_finite() || factor <= 1.0) => Some("The geometric restart takes a base of at least 1 and a finite factor above 1. / Der Neustart geometric nimmt eine Basis von mindestens 1 und einen endlichen Faktor über 1."),
            _ => None,
        }
    }

    /// 🔌️ The ONE mapping from these settings to the engine's job configuration — host inference and interactive fill
    /// both read it, so a cached solve equals the interactive preview. Out-of-range values are clamped like every reader
    /// of this document (`attempts >= 1`, `base >= 1`, `factor > 1`).
    pub fn job_config(&self) -> semio_s_plugin_wfc_engine::job::WfcJobConfig {
        use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
        let base = self.restart.base.unwrap_or(1).max(1);
        let factor = self.restart.factor.filter(|factor| factor.is_finite() && *factor > 1.0).unwrap_or(2.0);
        WfcJobConfig {
            heuristic: match self.heuristic {
                BitmapHeuristic::WeightedEntropy => ObserveHeuristic::WeightedEntropy,
                BitmapHeuristic::Mrv => ObserveHeuristic::Mrv,
                BitmapHeuristic::Scanline => ObserveHeuristic::Scanline,
            },
            max_backtracks: self.max_backtracks,
            restart: match self.restart.kind {
                BitmapRestartKind::Never => RestartSchedule::Never,
                BitmapRestartKind::Fixed => RestartSchedule::Fixed(base),
                BitmapRestartKind::Geometric => RestartSchedule::Geometric { base, factor },
                BitmapRestartKind::Luby => RestartSchedule::Luby(base),
            },
            max_attempts: self.max_attempts.max(1),
            ..WfcJobConfig::default()
        }
    }
}
//#endregion 🔖️Solver

#[path = "🗣️messages/🦀️.rs"]
pub mod messages;

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase", by_value_projection)]
#[artifact_schema(id = "s.wfc.bitmap")]
pub struct BitmapSnapshot {
    #[state(artifact)]
    pub schema: String,
    /// 🎲 Deterministic solve seed — PERSISTED, authored only via `change-seed`, never ambient: the
    /// solve inference's `DepHash` caching is sound only because `compute` is a pure function of
    /// snapshot content, seed included.
    #[state(artifact)]
    pub seed: u64,
    #[state(artifact)]
    pub solver: BitmapSolver,
    #[state(artifact)]
    pub input: BitmapInput,
    #[state(artifact)]
    pub output: BitmapOutputSpec,
    #[state(artifact)]
    pub model: BitmapOverlappingModel,
    #[state(artifact)]
    #[value(default, deserialize_with = "pins_from_value")]
    pub pinned: Vec<BitmapPinnedPixel>,
    #[state(artifact)]
    #[value(default, deserialize_with = "restrictions_from_value")]
    pub restricted: Vec<BitmapRestrictedPixel>,
}

impl Default for BitmapSnapshot {
    fn default() -> Self {
        Self {
            schema: WFC_BITMAP_DOCUMENT_SCHEMA.into(),
            seed: 0,
            solver: BitmapSolver::default(),
            input: BitmapInput::default(),
            output: BitmapOutputSpec::default(),
            model: BitmapOverlappingModel::default(),
            pinned: Vec::new(),
            restricted: Vec::new(),
        }
    }
}

impl BitmapSnapshot {
    /// 🧪️ The shared reference scene the mutation laws and tool laws of every crate start from: a 4 × 3 two-colour
    /// checker, a 6 × 4 output, an `N = 2` model, no pins. Small enough to read in a diff, structured enough that the
    /// overlapping model has real patterns to learn.
    pub fn reference_scene() -> Self {
        Self {
            schema: WFC_BITMAP_DOCUMENT_SCHEMA.into(),
            seed: 7,
            solver: BitmapSolver::default(),
            input: BitmapInput { width: 4, height: 3, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(255, 255, 255)], pixels: ([0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0]).to_vec() },
            output: BitmapOutputSpec { width: 6, height: 4, periodic: false },
            model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None },
            pinned: Vec::new(),
            restricted: Vec::new(),
        }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Addressing
pub fn pin_index(snapshot: &BitmapSnapshot, x: u32, y: u32) -> Option<usize> {
    snapshot.pinned.iter().position(|pin| pin.x == x && pin.y == y)
}

/// 🧭️ The pins of a document being read in row-major order, one per pixel, the last one listed winning; every decoder passes them through here.
pub fn ordered_pins(mut pins: Vec<BitmapPinnedPixel>) -> Vec<BitmapPinnedPixel> {
    if !pins.windows(2).all(|pair| (pair[0].y, pair[0].x) < (pair[1].y, pair[1].x)) {
        pins.reverse();
        pins.sort_by_key(|pin| (pin.y, pin.x));
        pins.dedup_by_key(|pin| (pin.y, pin.x));
    }
    pins
}

/// 🧭️ The restrictions of a document being read in row-major, then colour order, each colour named once per pixel.
pub fn ordered_restrictions(mut rows: Vec<BitmapRestrictedPixel>) -> Vec<BitmapRestrictedPixel> {
    rows.sort_unstable_by_key(|row| (row.y, row.x, row.color));
    rows.dedup();
    rows
}

/// 🔎️ The first pixel, row by row, that a listing pins twice or allows one colour twice; a new import is refused for it.
pub fn repeated_pixel(pins: &[BitmapPinnedPixel], restrictions: &[BitmapRestrictedPixel]) -> Option<(u32, u32)> {
    let mut pinned: Vec<(u32, u32)> = pins.iter().map(|pin| (pin.y, pin.x)).collect();
    pinned.sort_unstable();
    let mut allowed: Vec<(u32, u32, u32)> = restrictions.iter().map(|row| (row.y, row.x, row.color)).collect();
    allowed.sort_unstable();
    let pin = pinned.windows(2).find(|pair| pair[0] == pair[1]).map(|pair| pair[0]);
    let row = allowed.windows(2).find(|pair| pair[0] == pair[1]).map(|pair| (pair[0].0, pair[0].1));
    pin.into_iter().chain(row).min().map(|(y, x)| (x, y))
}

fn pins_from_value(value: semio_framework_value::DslValue) -> Result<Vec<BitmapPinnedPixel>, semio_framework_value::ValueError> {
    semio_framework_value::FromValue::from_value(value).map(ordered_pins)
}

fn restrictions_from_value(value: semio_framework_value::DslValue) -> Result<Vec<BitmapRestrictedPixel>, semio_framework_value::ValueError> {
    semio_framework_value::FromValue::from_value(value).map(ordered_restrictions)
}

/// 📌️ Where a pin at `(x, y)` belongs in the canonical row-major pin order. Pins are kept sorted
/// so `pin-pixel`'s insert and `unpin-pixel`'s remove round-trip at the same index — the
/// "retained rows must be point-invertible" law, which an append-shaped insert violates.
pub fn ordered_pin_index(pinned: &[BitmapPinnedPixel], x: u32, y: u32) -> usize {
    pinned.iter().position(|pin| (pin.y, pin.x) > (y, x)).unwrap_or(pinned.len())
}

/// 🎨️ Every palette index the input pixels, the pins or the restrictions actually reference.
pub fn used_palette_indices(snapshot: &BitmapSnapshot) -> Vec<u32> {
    let mut seen = vec![false; BITMAP_MAX_PALETTE.max(snapshot.input.palette.len())];
    for index in snapshot.input.indices().unwrap_or_default() {
        seen[usize::from(*index)] = true;
    }
    for color in snapshot.pinned.iter().map(|pin| pin.color).chain(snapshot.restricted.iter().map(|row| row.color)) {
        if let Some(slot) = seen.get_mut(color as usize) {
            *slot = true;
        }
    }
    seen.iter().enumerate().filter(|(_, used)| **used).map(|(index, _)| index as u32).collect()
}

/// 🖌️ Reads one rectangular region of palette indices out of a decoded buffer — the shape an
/// inverse `set-input-pixels` carries.
pub fn read_region(buffer: &[u8], buffer_width: u32, buffer_height: u32, x: u32, y: u32, width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || x.saturating_add(width) > buffer_width || y.saturating_add(height) > buffer_height {
        return None;
    }
    let mut out = Vec::with_capacity((width as usize) * (height as usize));
    for row in 0..height as usize {
        let source = ((y as usize + row) * buffer_width as usize) + x as usize;
        out.extend_from_slice(&buffer[source..source + width as usize]);
    }
    Some(out)
}

/// 📐️ Resizes an index buffer, keeping the overlapping top-left region and padding with index `0`.
pub fn resized_buffer(buffer: &[u8], from_width: u32, from_height: u32, to_width: u32, to_height: u32) -> Vec<u8> {
    let mut out = vec![0u8; (to_width as usize) * (to_height as usize)];
    for y in 0..from_height.min(to_height) as usize {
        for x in 0..from_width.min(to_width) as usize {
            out[y * to_width as usize + x] = buffer[y * from_width as usize + x];
        }
    }
    out
}
//#endregion 🔖️Addressing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests




pub fn write_region(buffer: &mut [u8], buffer_width: u32, buffer_height: u32, x: u32, y: u32, width: u32, height: u32, region: &[u8]) -> bool {
    if width == 0 || height == 0 {
        return false;
    }
    if x.saturating_add(width) > buffer_width || y.saturating_add(height) > buffer_height {
        return false;
    }
    if region.len() != (width as usize) * (height as usize) {
        return false;
    }
    for row in 0..height as usize {
        let destination = ((y as usize + row) * buffer_width as usize) + x as usize;
        buffer[destination..destination + width as usize].copy_from_slice(&region[row * width as usize..(row + 1) * width as usize]);
    }
    true
}

/// 🔑️ The identity of a `BitmapPinnedPixel` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for BitmapPinnedPixel {
    type Key = String;
    fn key(&self) -> String {
        pin_key(self.x, self.y)
    }
}
