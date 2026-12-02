//! 📐 Streams validated worksheet array ranges into recalculation without allocating.

/// 📦 A validated group in worksheet document order; `bounds` must take constant work.
pub trait Group {
    fn bounds(&self) -> [u32; 4];
}

/// 📋 The caller supplies immutable worksheet data through constant-work indexed access.
pub trait Workbook {
    type Group: Group;
    fn sheet_count(&self) -> usize;
    fn sheet(&self, index: usize) -> Option<(&str, bool, &[Self::Group])>;
}

/// 📤 One piece of an array range. Name bytes between Start and End form UTF-8.
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Start { bounds: [u32; 4], name_bytes: usize },
    NameByte(u8),
    End,
}

/// 🧭 Retains only positions; input and emitted storage remain with the caller.
#[derive(Default)]
pub struct ArrayRangeProjectionCursor {
    sheet: usize,
    group: usize,
    byte: usize,
    phase: u8,
    done: bool,
}

impl ArrayRangeProjectionCursor {
    /// ⏭ Performs at most one bounded transition; zero fuel leaves all state untouched.
    pub fn advance<W: Workbook>(&mut self, input: &W, fuel: usize) -> Result<(usize, Option<Event>, bool), &'static str> {
        if self.done { return Ok((0, None, true)); }
        if fuel == 0 { return Ok((0, None, false)); }
        if self.sheet == input.sheet_count() {
            self.done = true;
            return Ok((1, None, true));
        }
        let (name, occupied, groups) = input.sheet(self.sheet).ok_or("workbook projection changed")?;
        if !occupied || self.group == groups.len() {
            if self.phase != 0 { return Err("workbook projection changed"); }
            self.sheet += 1;
            self.group = 0;
            return Ok((1, None, false));
        }
        let group = groups.get(self.group).ok_or("workbook projection changed")?;
        let event = match self.phase {
            0 => {
                self.phase = 1;
                Event::Start { bounds: group.bounds(), name_bytes: name.len() }
            }
            1 if self.byte < name.len() => {
                let byte = name.as_bytes()[self.byte];
                self.byte += 1;
                Event::NameByte(byte)
            }
            1 if self.byte == name.len() => {
                self.phase = 0;
                self.byte = 0;
                self.group += 1;
                Event::End
            }
            _ => return Err("workbook projection changed"),
        };
        Ok((1, Some(event), false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    impl Group for [u32; 4] { fn bounds(&self) -> [u32; 4] { *self } }
    struct Sheets(Vec<(&'static str, bool, Vec<[u32; 4]>)>);
    impl Workbook for Sheets {
        type Group = [u32; 4];
        fn sheet_count(&self) -> usize { self.0.len() }
        fn sheet(&self, i: usize) -> Option<(&str, bool, &[[u32; 4]])> { self.0.get(i).map(|(n, o, g)| (*n, *o, g.as_slice())) }
    }
    #[test]
    fn one_unit_streams_document_order_and_unicode() {
        let input = Sheets(vec![("empty", false, vec![[1,0,1,1]]), ("Ä", true, vec![[2,1,3,2], [4,0,4,0]]), ("other", true, vec![])]);
        let mut c = ArrayRangeProjectionCursor::default();
        assert_eq!(c.advance(&input, 0), Ok((0, None, false)));
        let mut events = Vec::new();
        loop {
            let (work, event, done) = c.advance(&input, 1).unwrap();
            assert_eq!(work, 1);
            if let Some(event) = event { events.push(event); }
            if done { break; }
        }
        assert_eq!(events, vec![Event::Start { bounds: [2,1,3,2], name_bytes: 2 }, Event::NameByte(0xc3), Event::NameByte(0x84), Event::End, Event::Start { bounds: [4,0,4,0], name_bytes: 2 }, Event::NameByte(0xc3), Event::NameByte(0x84), Event::End]);
        assert_eq!(c.advance(&input, 1), Ok((0, None, true)));
    }
}
