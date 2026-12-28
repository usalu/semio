//! 🏷️ Grant-bounded worksheet name selection from a pinned borrowed stream.

const WORDS: usize = 16;
const PAGE: usize = WORDS * 64;

/// 🔗️ The original workbook and operation that own the borrowed names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameSourceBinding { pub generation: u64, pub revision: [u8; 32], pub root: usize, pub sheets: usize, pub dialect: u8 }

/// 🚦️ One bounded source-poll result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameRead { Pending, Name, Complete }

/// 📒️ A held borrowed name can be examined across turns before it is consumed.
pub trait NameReader {
    fn binding(&self) -> NameSourceBinding;
    fn current(&self) -> Result<Option<(&str, usize)>, &'static str>;
    fn advance(&mut self, grant: usize) -> Result<(usize, NameRead), &'static str>;
    fn consume(&mut self) -> bool;
    fn rewind(&mut self);
}

/// 🗣️ The supported localized default worksheet stems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameLanguage { English, German }
impl NameLanguage {
    /// 🔤️ Borrows the stem used in the visible navigator.
    pub fn stem(self) -> &'static str { match self { Self::English => "Sheet", Self::German => "Tabelle" } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Count, Mark, Choose, Complete, Cancelled }

/// 🚦️ The collector's bounded progress and final numeric suffix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameSelection { Pending, Complete(usize), Cancelled }

#[derive(Clone, Copy, Debug, Default)]
struct NameProbe { source: Option<(usize, usize, usize)>, offset: usize, prefix: usize, number: usize, digits: bool, invalid: bool, done: bool }

impl NameProbe {
    fn step(&mut self, name: &str, ordinal: usize, stem: &str) -> Result<(), &'static str> {
        let identity = (name.as_ptr() as usize, name.len(), ordinal);
        if self.source.is_some_and(|source| source != identity) { return Err("worksheet name source changed"); }
        self.source = Some(identity);
        if self.done { return Ok(()); }
        let Some(character) = name.get(self.offset..).and_then(|rest| rest.chars().next()) else { self.done = true; return Ok(()) };
        self.offset += character.len_utf8();
        for folded in character.to_lowercase() {
            if self.prefix < stem.len() {
                if !folded.is_ascii() || folded as u8 != stem.as_bytes()[self.prefix].to_ascii_lowercase() { self.invalid = true; break; }
                self.prefix += 1;
            } else if folded.is_ascii_digit() {
                if !self.digits && folded == '0' { self.invalid = true; break; }
                self.digits = true;
                match self.number.checked_mul(10).and_then(|value| value.checked_add(folded as usize - '0' as usize)) {
                    Some(number) => self.number = number,
                    None => { self.invalid = true; break; }
                }
            } else { self.invalid = true; break; }
        }
        if self.invalid || self.offset == name.len() { self.done = true; }
        Ok(())
    }
}

/// 🧮️ Counts names, then visits fixed-size suffix pages until the first available name is known.
pub struct WorksheetNameCollector {
    language: NameLanguage, binding: Option<NameSourceBinding>, phase: Phase, count: usize, seen: usize, start: usize,
    words: [u64; WORDS], word: usize, probe: NameProbe, result: usize,
}

impl WorksheetNameCollector {
    /// 🆕️ Creates an allocation-free collector without reading the workbook.
    pub fn new(language: NameLanguage) -> Self {
        Self { language, binding: None, phase: Phase::Count, count: 0, seen: 0, start: 0, words: [0; WORDS], word: 0, probe: NameProbe::default(), result: 0 }
    }

    /// 🔤️ Borrows the localized stem used with the completed suffix.
    pub fn stem(&self) -> &'static str { self.language.stem() }

    /// 🔢 Returns the count verified by the completed workbook name scan.
    pub fn worksheet_count(&self) -> Option<usize> {
        (self.phase == Phase::Complete).then_some(self.count)
    }

    /// ⛔️ Cancels without retaining or modifying the source.
    pub fn cancel(&mut self) { self.phase = Phase::Cancelled; self.probe = NameProbe::default(); }

    /// ⏭️ Performs at most `grant` source, character or bitmap work units.
    pub fn advance(&mut self, reader: &mut impl NameReader, grant: usize) -> Result<(usize, NameSelection), &'static str> {
        if self.phase == Phase::Cancelled { return Ok((0, NameSelection::Cancelled)); }
        let binding = reader.binding();
        if self.binding.is_some_and(|original| original != binding) { return Err("worksheet name workbook changed"); }
        if self.phase == Phase::Complete { return Ok((0, NameSelection::Complete(self.result))); }
        if grant == 0 { return Ok((0, NameSelection::Pending)); }
        self.binding = Some(binding);
        let mut used = 0;
        while used < grant {
            if self.phase == Phase::Choose {
                let bits = self.words[self.word];
                self.words[self.word] = 0;
                used += 1;
                if bits != u64::MAX {
                    let offset = self.word * 64 + (!bits).trailing_zeros() as usize;
                    self.result = self.start.checked_add(offset).ok_or("worksheet name suffix overflow")?;
                    self.phase = Phase::Complete;
                    return Ok((used, NameSelection::Complete(self.result)));
                }
                self.word += 1;
                if self.word == WORDS {
                    self.start = self.start.checked_add(PAGE).ok_or("worksheet name suffix overflow")?;
                    self.word = 0;
                    self.seen = 0;
                    self.phase = Phase::Mark;
                    reader.rewind();
                }
                continue;
            }
            if let Some((name, ordinal)) = reader.current()? {
                if self.phase == Phase::Count {
                    if ordinal != self.count || !reader.consume() { return Err("worksheet name order changed"); }
                    self.count = self.count.checked_add(1).ok_or("worksheet count overflow")?;
                } else if self.probe.done {
                    if ordinal != self.seen { return Err("worksheet name order changed"); }
                    if !self.probe.invalid && self.probe.digits && self.probe.prefix == self.language.stem().len() {
                        if let Some(offset) = self.probe.number.checked_sub(self.start).filter(|offset| *offset < PAGE) { self.words[offset / 64] |= 1u64 << (offset % 64); }
                    }
                    if !reader.consume() { return Err("worksheet name disappeared"); }
                    self.seen = self.seen.checked_add(1).ok_or("worksheet count overflow")?;
                    self.probe = NameProbe::default();
                } else {
                    if ordinal != self.seen { return Err("worksheet name order changed"); }
                    self.probe.step(name, ordinal, self.language.stem())?;
                }
                used += 1;
                continue;
            }
            let (work, status) = reader.advance(grant - used)?;
            if work > grant - used { return Err("worksheet name source exceeded grant"); }
            used += work;
            match status {
                NameRead::Pending if work == 0 => return Ok((used, NameSelection::Pending)),
                NameRead::Name if reader.current()?.is_none() => return Err("worksheet name source did not hold its name"),
                NameRead::Pending | NameRead::Name => {},
                NameRead::Complete if used == grant => return Ok((used, NameSelection::Pending)),
                NameRead::Complete => {
                    used += 1;
                    if self.phase == Phase::Count {
                        self.start = self.count.checked_add(1).ok_or("worksheet count overflow")?;
                        self.phase = Phase::Mark;
                        reader.rewind();
                    } else {
                        if self.seen != self.count { return Err("worksheet name count changed"); }
                        self.phase = Phase::Choose;
                    }
                }
            }
        }
        Ok((used, NameSelection::Pending))
    }
}
