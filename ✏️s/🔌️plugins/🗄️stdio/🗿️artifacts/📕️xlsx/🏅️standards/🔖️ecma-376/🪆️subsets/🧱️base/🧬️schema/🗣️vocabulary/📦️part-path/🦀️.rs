//! 📦️ Canonical worksheet package part paths.

/// 🧱️ Checks the canonical OPC part path one byte at a time.
#[derive(Debug, Default)]
pub struct CanonicalPartPathCursor {
    offset: usize,
    component: PartPathComponent,
    result: Option<bool>,
}

#[derive(Debug, Default)]
enum PartPathComponent {
    #[default]
    Empty,
    Dot,
    DotDot,
    Named,
}

impl CanonicalPartPathCursor {
    /// ✅ Reports whether the complete path is canonical.
    pub fn accepted(&self) -> bool { self.result == Some(true) }

    /// ⏭️ Consumes up to the granted number of bytes and returns a terminal decision when known.
    pub fn advance(&mut self, path: &[u8], budget: usize) -> (usize, Option<bool>) {
        use PartPathComponent as C;
        if self.result.is_some() { return (0, self.result); }
        let start = self.offset;
        let end = start.saturating_add(budget).min(path.len());
        while self.offset < end {
            let byte = path[self.offset];
            self.offset += 1;
            self.component = match (&self.component, byte) {
                (C::Named, b'/') => C::Empty,
                (_, b'/' | b'\\') => {
                    self.result = Some(false);
                    break;
                }
                (C::Empty, b'.') => C::Dot,
                (C::Dot, b'.') => C::DotDot,
                _ => C::Named,
            };
        }
        if self.result.is_none() && self.offset == path.len() {
            self.result = Some(matches!(self.component, C::Named));
        }
        (self.offset - start, self.result)
    }
}
