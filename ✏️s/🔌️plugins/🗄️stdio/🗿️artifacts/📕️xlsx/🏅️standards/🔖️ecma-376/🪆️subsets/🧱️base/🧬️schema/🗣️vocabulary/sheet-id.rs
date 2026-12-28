//! 🆔 Lexical decoding of an authored worksheet's numeric ID.

/// 🔢 A sheet ID decoder's current state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetIdStatus {
    #[default]
    Pending,
    Value(u64),
    Invalid,
}

/// ⏳ Decodes an unsigned decimal ID from the same immutable field without retaining its bytes.
#[derive(Clone, Copy, Debug, Default)]
pub struct SheetIdCursor {
    offset: usize,
    value: u64,
    has_digit: bool,
    status: SheetIdStatus,
}

impl SheetIdCursor {
    /// ⏭️ Reads at most the granted number of bytes, including any leading plus sign.
    pub fn advance(&mut self, field: &str, maximum_work: usize) -> (usize, SheetIdStatus) {
        if self.status != SheetIdStatus::Pending || maximum_work == 0 {
            return (0, self.status);
        }
        let Some(tail) = field.as_bytes().get(self.offset..) else {
            self.status = SheetIdStatus::Invalid;
            return (0, self.status);
        };
        let start = self.offset;
        for &byte in tail.iter().take(maximum_work) {
            self.offset += 1;
            if self.offset == 1 && byte == b'+' {
                continue;
            }
            if !byte.is_ascii_digit() {
                self.status = SheetIdStatus::Invalid;
                break;
            }
            let digit = u64::from(byte - b'0');
            let Some(value) = self.value.checked_mul(10).and_then(|value| value.checked_add(digit)) else {
                self.status = SheetIdStatus::Invalid;
                break;
            };
            self.has_digit = true;
            self.value = value;
        }
        if self.offset == field.len() && self.status == SheetIdStatus::Pending {
            self.status = if self.has_digit { SheetIdStatus::Value(self.value) } else { SheetIdStatus::Invalid };
        }
        (self.offset - start, self.status)
    }
}

/// 📚 Reads a complete sheet ID through the same grammar used by retained operations.
pub fn parse_sheet_id(field: &str) -> Result<u64, &'static str> {
    match SheetIdCursor::default().advance(field, usize::MAX).1 {
        SheetIdStatus::Value(id) => Ok(id),
        _ => Err("worksheet sheetId is not an unsigned integer"),
    }
}

const IDS_PER_WORD: usize = u64::BITS as usize;

/// 📏 Bounds the first free positive sheet ID from the number of workbook sheet elements.
pub fn sheet_id_search_limit(sheet_elements: usize) -> u64 {
    (sheet_elements as u64).saturating_add(1).min(u64::from(u32::MAX))
}

/// 📦 Returns the exact number of occupancy words for the sheet ID search.
pub fn sheet_id_occupancy_words(limit: u64) -> usize {
    ordinal_occupancy_words(limit.min(u64::from(u32::MAX)) as usize)
}

/// 📌 Records an occupied sheet ID when it falls within the available bitmap.
pub fn record_sheet_id(words: &mut [u64], id: u64) {
    if let Ok(ordinal) = usize::try_from(id) { record_ordinal(words, ordinal); }
}

/// 🔎 Returns the first free positive ID covered by this word and the workbook search bound.
pub fn first_free_sheet_id(word: usize, occupied: u64, limit: u64) -> Option<u32> {
    u32::try_from(first_free_ordinal(word, occupied, limit.min(u64::from(u32::MAX)) as usize)?).ok()
}

/// 🧮 Sizes the bitmap for positive ordinals up to this limit.
pub fn ordinal_occupancy_words(limit: usize) -> usize {
    limit.div_ceil(IDS_PER_WORD)
}

/// 🧷 Marks a positive ordinal, when it fits in the supplied bitmap.
pub fn record_ordinal(words: &mut [u64], ordinal: usize) {
    let Some(index) = ordinal.checked_sub(1) else { return };
    if let Some(word) = words.get_mut(index / IDS_PER_WORD) { *word |= 1 << (index % IDS_PER_WORD); }
}

/// 📍 Returns the first unoccupied positive ordinal covered by this word.
pub fn first_free_ordinal(word: usize, occupied: u64, limit: usize) -> Option<usize> {
    let bit = occupied.trailing_ones() as usize;
    if bit == IDS_PER_WORD { return None; }
    let ordinal = word.checked_mul(IDS_PER_WORD)?.checked_add(bit + 1)?;
    (ordinal <= limit).then_some(ordinal)
}
