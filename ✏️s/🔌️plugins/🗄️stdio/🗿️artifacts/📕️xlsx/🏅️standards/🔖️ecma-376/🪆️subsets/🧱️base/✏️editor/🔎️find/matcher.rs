//! 🔎 Bounded, fragment-preserving worksheet search primitives.

const MAX_QUERY: usize = 255;
const MAX_FOLDED: usize = MAX_QUERY * 3;

/// 🔤 A bounded literal search pattern with a linear-time prefix table.
#[derive(Clone)]
pub struct Pattern { chars: [char; MAX_FOLDED], prefix: [u16; MAX_FOLDED], len: usize, match_case: bool, whole_cell: bool }

impl Pattern {
    /// 🧩 Compiles a nonempty query, including Unicode lowercase expansions.
    pub fn new(query: &str, match_case: bool, whole_cell: bool) -> Option<Self> {
        if query.len() > MAX_QUERY * 4 || query.chars().count() > MAX_QUERY { return None; }
        let mut pattern = Self { chars: ['\0'; MAX_FOLDED], prefix: [0; MAX_FOLDED], len: 0, match_case, whole_cell };
        for character in query.chars() {
            if match_case { pattern.push(character)?; }
            else { for folded in character.to_lowercase() { pattern.push(folded)?; } }
        }
        (pattern.len > 0).then_some(pattern)
    }

    fn push(&mut self, character: char) -> Option<()> {
        if self.len == MAX_FOLDED { return None; }
        let mut matched = if self.len == 0 { 0 } else { self.prefix[self.len - 1] as usize };
        while matched > 0 && self.chars[matched] != character { matched = self.prefix[matched - 1] as usize; }
        if self.len > 0 && self.chars[matched] == character { matched += 1; }
        self.chars[self.len] = character;
        self.prefix[self.len] = matched as u16;
        self.len += 1;
        Some(())
    }
}

/// 🚶 Scans one cell's successive text fragments without retaining their bytes.
pub struct Matcher { pattern: Pattern, matched_prefix: usize, scalars: usize, pending: [char; 3], pending_len: usize, pending_at: usize, found: bool, cancelled: bool }

impl Matcher {
    /// 🌱 Starts an independent cell match.
    pub fn new(pattern: &Pattern) -> Self { Self { pattern: pattern.clone(), matched_prefix: 0, scalars: 0, pending: ['\0'; 3], pending_len: 0, pending_at: 0, found: false, cancelled: false } }

    /// 📥 Admits one source character after all prior comparison work has completed.
    pub fn push_char(&mut self, character: char) -> Result<(), &'static str> {
        if self.cancelled { return Err("search cancelled"); }
        if self.pending_at < self.pending_len { return Err("previous character is pending"); }
        self.pending_at = 0;
        self.pending_len = 0;
        if self.pattern.match_case { self.pending[0] = character; self.pending_len = 1; }
        else {
            for folded in character.to_lowercase() {
                if self.pending_len == self.pending.len() { return Err("character lowercase expansion exceeds bound"); }
                self.pending[self.pending_len] = folded;
                self.pending_len += 1;
            }
        }
        Ok(())
    }

    /// 🔍 Performs at most `grant` prefix comparisons on the pending character.
    pub fn advance_pending(&mut self, grant: usize) -> Result<usize, &'static str> {
        if self.cancelled { return Err("search cancelled"); }
        let mut used = 0;
        while used < grant && self.pending_at < self.pending_len {
            let character = self.pending[self.pending_at];
            used += 1;
            if self.matched_prefix > 0 && self.pattern.chars[self.matched_prefix] != character {
                self.matched_prefix = self.pattern.prefix[self.matched_prefix - 1] as usize;
                continue;
            }
            if self.pattern.chars[self.matched_prefix] == character { self.matched_prefix += 1; }
            self.scalars = self.scalars.saturating_add(1);
            self.pending_at += 1;
            if self.matched_prefix == self.pattern.len {
                self.found = true;
                self.matched_prefix = self.pattern.prefix[self.pattern.len - 1] as usize;
            }
        }
        Ok(used)
    }

    /// 🧾 Reports whether comparison work remains for the last admitted character.
    pub fn has_pending(&self) -> bool { self.pending_at < self.pending_len }

    /// ⏭ Consumes at most `grant` input and comparison units from a UTF-8 fragment.
    pub fn advance(&mut self, fragment: &str, offset: &mut usize, grant: usize) -> Result<usize, &'static str> {
        if self.cancelled { return Err("search cancelled"); }
        let mut used = 0;
        while used < grant {
            if self.has_pending() {
                used += self.advance_pending(grant - used)?;
            } else {
                let remaining = fragment.get(*offset..).ok_or("invalid fragment offset")?;
                let Some(character) = remaining.chars().next() else { break };
                self.push_char(character)?;
                *offset += character.len_utf8();
                used += 1;
            }
        }
        Ok(used)
    }

    /// 🛑 Cancels the match before any further fragment is consumed.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 🔄 Starts the next cell without rebuilding or copying the query.
    pub fn next_cell(&mut self) -> Result<(), &'static str> {
        if self.cancelled { return Err("search cancelled"); }
        if self.has_pending() { return Err("character comparison is pending"); }
        self.matched_prefix = 0;
        self.scalars = 0;
        self.found = false;
        Ok(())
    }

    /// ✅ Reports a match once all fragments of the cell have been consumed.
    pub fn finish(&self) -> bool { !self.cancelled && !self.has_pending() && self.found && (!self.pattern.whole_cell || self.scalars == self.pattern.len) }
}

