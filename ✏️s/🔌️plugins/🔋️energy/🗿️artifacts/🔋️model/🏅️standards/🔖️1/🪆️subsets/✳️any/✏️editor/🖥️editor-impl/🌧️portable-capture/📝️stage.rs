//! 📝️ Bounded UTF-8 staging across the picked file's original byte pages.

use semio_framework_value::{ValueError, ValueRefusalKind};

const CAPACITY: usize = 4096;

/// 🧺️ A stable append source and up to three bytes of an unfinished UTF-8 scalar.
pub(super) struct Stage {
    bytes: [u8; CAPACITY],
    len: usize,
    prefix: usize,
    prepared: bool,
}

impl Default for Stage {
    fn default() -> Self {
        Self { bytes: [0; CAPACITY], len: 0, prefix: 0, prepared: false }
    }
}

impl Stage {
    /// 📥️ Lends the writable tail until its byte count is recorded.
    pub(super) fn fill(&mut self) -> &mut [u8] {
        if self.prepared { return &mut []; }
        &mut self.bytes[self.len..]
    }

    /// 📏️ Records exactly the bytes the reader placed in the writable tail.
    pub(super) fn record(&mut self, count: usize) -> Result<(), ValueError> {
        if self.prepared || count > CAPACITY - self.len {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "portable weather staging exceeds its writable tail"));
        }
        self.len += count;
        Ok(())
    }

    /// 🔤️ Admits a complete UTF-8 prefix while retaining any incomplete terminal scalar.
    pub(super) fn prepare(&mut self, eof: bool) -> Result<(), ValueError> {
        if self.prepared {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "portable weather staging is already prepared"));
        }
        self.prefix = match std::str::from_utf8(&self.bytes[..self.len]) {
            Ok(_) => self.len,
            Err(error) if error.error_len().is_none() && !eof => error.valid_up_to(),
            Err(_) => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "portable weather is not complete UTF-8")),
        };
        self.prepared = true;
        Ok(())
    }

    /// 📄️ Lends the admitted prefix until the matching append is fully retired.
    pub(super) fn text(&self) -> &str {
        if !self.prepared { return ""; }
        std::str::from_utf8(&self.bytes[..self.prefix]).expect("the staged prefix was validated")
    }

    /// ♻️ Returns the incomplete scalar to the start after append retirement.
    pub(super) fn finish_append(&mut self) {
        if !self.prepared { return; }
        self.bytes.copy_within(self.prefix..self.len, 0);
        self.len -= self.prefix;
        self.prefix = 0;
        self.prepared = false;
    }
}

#[cfg(test)]
#[path = "🧪️stage.rs"]
mod tests;
