//! 📣️ Retains a bounded diagnostic projection while counting all observed severities.

/// 🧾️ One diagnostic retained in the Cargo capture summary.
#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub level: String,
    pub code: Option<String>,
    pub message: String,
}

#[derive(Clone, Copy)]
pub(super) struct DiagnosticLimits {
    pub bytes: usize,
    pub rows: usize,
}

#[derive(Default)]
pub(super) struct DiagnosticProjection {
    pub errors: u64,
    pub warnings: u64,
    pub rows: Vec<Diagnostic>,
    pub truncated: bool,
    bytes: usize,
}

impl DiagnosticProjection {
    pub fn observe(&mut self, level: &str, code: Option<&str>, message: &str, limits: DiagnosticLimits) {
        match level {
            "error" | "error: internal compiler error" => self.errors += 1,
            "warning" => self.warnings += 1,
            _ => {}
        }
        let level = if level.is_empty() { "unknown" } else { level };
        let bytes = level.len() + code.map_or(0, str::len) + message.len();
        if self.rows.len() >= limits.rows || bytes > limits.bytes.saturating_sub(self.bytes) {
            self.truncated = true;
            return;
        }
        self.bytes += bytes;
        self.rows.push(Diagnostic {
            level: level.to_owned(),
            code: code.map(str::to_owned),
            message: message.to_owned(),
        });
    }
}
