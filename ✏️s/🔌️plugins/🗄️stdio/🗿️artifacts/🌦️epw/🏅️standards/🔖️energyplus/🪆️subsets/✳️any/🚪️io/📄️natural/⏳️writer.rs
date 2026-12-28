//! ⏳️ Resumable canonical EPW emission, one bounded UTF-8 token fragment per turn.
use super::{EpwSnapshot, EPW_RECORD_FIELD_COUNT};
use std::fmt::{self, Write};

/// 🌦️ Owned emission position bound to one retained immutable snapshot address.
pub struct EpwWriterPosition {
    source: usize,
    line: usize,
    token: usize,
    offset: usize,
    periods: String,
    frequency: String,
}

impl EpwWriterPosition {
    /// 🌱️ Starts emission without copying any authored field.
    pub fn new(snapshot: &EpwSnapshot) -> Self {
        Self { source: snapshot as *const EpwSnapshot as usize, line: 0, token: 0, offset: 0, periods: snapshot.data_periods.periods.len().to_string(), frequency: snapshot.data_periods.records_per_hour.to_string() }
    }

    /// 🏁️ Reports completion after the final CRLF.
    pub fn is_done(&self, snapshot: &EpwSnapshot) -> Result<bool, fmt::Error> {
        self.verify(snapshot)?;
        Ok(self.line >= 8 && self.line - 8 >= snapshot.records.len())
    }

    /// 🌱️ Reports whether no canonical token has been emitted.
    pub fn is_start(&self, snapshot: &EpwSnapshot) -> Result<bool, fmt::Error> {
        self.verify(snapshot)?;
        Ok(self.line == 0 && self.token == 0 && self.offset == 0)
    }

    fn verify(&self, snapshot: &EpwSnapshot) -> fmt::Result {
        if self.source == snapshot as *const EpwSnapshot as usize { Ok(()) } else { Err(fmt::Error) }
    }

    fn fields(&self, snapshot: &EpwSnapshot) -> usize {
        match self.line { 0 => 10, 1..=6 => 1, 7 => 3 + snapshot.data_periods.periods.len() * 4, _ => EPW_RECORD_FIELD_COUNT }
    }

    fn field<'a>(&'a self, s: &'a EpwSnapshot, index: usize) -> &'a str {
        match self.line {
            0 => ["LOCATION", &s.location.city, &s.location.state_province, &s.location.country, &s.location.source, &s.location.wmo, &s.location.latitude, &s.location.longitude, &s.location.time_zone, &s.location.elevation][index],
            1 => &s.design_conditions, 2 => &s.typical_extreme_periods, 3 => &s.ground_temperatures,
            4 => &s.holidays_dst, 5 => &s.comments_1, 6 => &s.comments_2,
            7 => match index {
                0 => "DATA PERIODS", 1 => &self.periods, 2 => &self.frequency,
                _ => { let p = &s.data_periods.periods[(index - 3) / 4]; match (index - 3) % 4 { 0 => &p.name, 1 => &p.start_day_of_week, 2 => &p.start_date, _ => &p.end_date } }
            },
            _ => s.records[self.line - 8].field_at(index).expect("EPW field index"),
        }
    }

    /// 🔖️ Lends the current token until it is committed. Keep the snapshot immutable and at the same address for the cursor lifetime.
    pub fn token<'a>(&'a self, snapshot: &'a EpwSnapshot) -> Result<Option<&'a str>, fmt::Error> {
        if self.is_done(snapshot)? { return Ok(None); }
        let end_token = self.fields(snapshot) * 2 - 1;
        let text = if self.token == end_token { "\r\n" } else if self.token % 2 == 1 { "," } else { self.field(snapshot, self.token / 2) };
        Ok(Some(&text[self.offset..]))
    }

    /// ✅️ Commits a fully accepted token; refusal leaves the cursor unchanged.
    pub fn complete_token(&mut self, snapshot: &EpwSnapshot) -> fmt::Result {
        if self.is_done(snapshot)? { return Err(fmt::Error); }
        let end_token = self.fields(snapshot) * 2 - 1;
        self.offset = 0;
        if self.token == end_token { self.line += 1; self.token = 0; } else { self.token += 1; }
        Ok(())
    }

    /// 🫴️ Writes at most the granted bytes at a UTF-8 boundary. Retry with at least four bytes to make progress through non-ASCII text. A refusing sink must leave its input unmodified.
    pub fn advance(&mut self, snapshot: &EpwSnapshot, out: &mut impl Write, maximum_bytes: usize) -> Result<usize, fmt::Error> {
        let Some(text) = self.token(snapshot)? else { return Ok(0) };
        if maximum_bytes == 0 { return Ok(0); }
        let mut end = maximum_bytes.min(text.len());
        while !text.is_char_boundary(end) { end -= 1; }
        let complete = end == text.len();
        if end != 0 { out.write_str(&text[..end])?; }
        if complete { self.complete_token(snapshot)?; } else { self.offset += end; }
        Ok(end)
    }
}

/// 🌦️ A synchronous convenience wrapper borrowing one immutable snapshot.
pub struct EpwWriter<'a> { snapshot: &'a EpwSnapshot, position: EpwWriterPosition }
impl<'a> EpwWriter<'a> {
    /// 🌱️ Starts emission without copying authored fields.
    pub fn new(snapshot: &'a EpwSnapshot) -> Self { Self { snapshot, position: EpwWriterPosition::new(snapshot) } }
    /// 🏁️ Reports completion after the final CRLF.
    pub fn is_done(&self) -> bool { self.position.is_done(self.snapshot).expect("same EPW source") }
    /// 🫴️ Writes one bounded token fragment.
    pub fn advance(&mut self, out: &mut impl Write, maximum_bytes: usize) -> Result<usize, fmt::Error> { self.position.advance(self.snapshot, out, maximum_bytes) }
}

/// 🧺 Fixed-size staging for grouping lexical tokens before funded paged append.
pub struct EpwCaptureBuffer { bytes: [u8; 4096], len: usize }

impl Default for EpwCaptureBuffer {
    fn default() -> Self { Self { bytes: [0; 4096], len: 0 } }
}

impl EpwCaptureBuffer {
    /// 📄️ Lends the staged UTF-8. Keep this buffer at a stable address until append closes.
    pub fn text(&self) -> &str { std::str::from_utf8(&self.bytes[..self.len]).expect("EPW staging contains UTF-8") }

    /// 📏️ Whether the stage has room for another UTF-8 character.
    pub fn is_full(&self) -> bool { self.bytes.len() - self.len < 4 }

    /// 📐️ Reports the available staging bytes.
    pub fn remaining(&self) -> usize { self.bytes.len() - self.len }

    /// 🫴️ Advances one token fragment into the fixed stage.
    pub fn fill(&mut self, position: &mut EpwWriterPosition, snapshot: &EpwSnapshot) -> Result<usize, fmt::Error> {
        self.fill_bounded(position, snapshot, self.bytes.len())
    }

    /// 🎟️ Advances one token fragment within the admitted byte budget.
    pub fn fill_bounded(&mut self, position: &mut EpwWriterPosition, snapshot: &EpwSnapshot, maximum_bytes: usize) -> Result<usize, fmt::Error> {
        let remaining = self.remaining().min(maximum_bytes);
        if remaining < 4 { return Ok(0); }
        position.advance(snapshot, self, remaining)
    }

    /// ♻️ Clears the stage after the appender has completely closed.
    pub fn clear(&mut self) { self.len = 0; }
}

impl Write for EpwCaptureBuffer {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(fmt::Error)?;
        if end > self.bytes.len() { return Err(fmt::Error); }
        self.bytes[self.len..end].copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}
