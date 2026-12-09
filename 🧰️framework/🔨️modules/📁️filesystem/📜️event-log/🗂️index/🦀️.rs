//! 🗂️ The rebuildable index: records folded from the events, their bytes left in the log. See [`super`].

use super::frame::{Op, Placed};
use super::LogError;
use std::collections::BTreeMap;
use std::ops::Bound;

#[derive(Clone, Copy, Debug)]
struct Extent {
    at: u64,
    len: u32,
}

/// 🧾️ The flags, the auxiliary number and the byte length of one record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    pub flags: u8,
    pub aux: u64,
    pub len: u64,
}

#[derive(Debug, Default)]
pub(crate) struct Record {
    pub flags: u8,
    pub aux: u64,
    pub len: u64,
    extents: Vec<Extent>,
}

impl Record {
    pub fn entry(&self) -> Entry {
        Entry { flags: self.flags, aux: self.aux, len: self.len }
    }

    pub fn spans(&self, offset: u64, length: u64) -> Result<Vec<(u64, usize)>, LogError> {
        let end = offset.checked_add(length).filter(|end| *end <= self.len).ok_or(LogError::Range)?;
        let mut spans = Vec::new();
        let mut start = 0_u64;
        for extent in &self.extents {
            let stop = start + u64::from(extent.len);
            if stop > offset && start < end {
                let from = offset.max(start) - start;
                let to = end.min(stop) - start;
                spans.push((extent.at + from, (to - from) as usize));
            }
            start = stop;
            if start >= end {
                break;
            }
        }
        Ok(spans)
    }

    pub fn all_spans(&self) -> impl Iterator<Item = (u64, usize)> + '_ {
        self.extents.iter().map(|extent| (extent.at, extent.len as usize))
    }
}

#[derive(Debug, Default)]
pub(crate) struct Index {
    map: BTreeMap<(u8, Vec<u8>), Record>,
    pub live: u64,
}

impl Index {
    pub fn apply(&mut self, op: Op, table: u8, key: &[u8], flags: u8, aux: u64, value: Placed, file_at: u64) -> Result<(), LogError> {
        let extent = Extent { at: file_at + value.at, len: value.len };
        let slot = (table, key.to_vec());
        match op {
            Op::Set => {
                let old = self.map.insert(slot, Record { flags, aux, len: u64::from(value.len), extents: vec![extent] });
                self.live = self.live - old.map_or(0, |old| old.len) + u64::from(value.len);
            }
            Op::Add => {
                let record = self.map.entry(slot).or_insert_with(|| Record { flags, aux, ..Record::default() });
                record.len += u64::from(value.len);
                if value.len > 0 {
                    record.extents.push(extent);
                }
                self.live += u64::from(value.len);
            }
            Op::Cut => {
                let record = self.map.get_mut(&slot).ok_or_else(|| LogError::Corrupt("cut of an absent record".into()))?;
                if aux > record.len {
                    return Err(LogError::Corrupt("cut beyond the record".into()));
                }
                self.live -= record.len - aux;
                record.len = aux;
                let mut kept = 0_u64;
                record.extents.retain_mut(|extent| {
                    let room = aux - kept;
                    if room == 0 {
                        return false;
                    }
                    extent.len = u64::from(extent.len).min(room) as u32;
                    kept += u64::from(extent.len);
                    true
                });
            }
            Op::Mark => {
                let record = self.map.get_mut(&slot).ok_or_else(|| LogError::Corrupt("mark of an absent record".into()))?;
                record.flags = flags;
                record.aux = aux;
            }
            Op::Remove => {
                self.live -= self.map.remove(&slot).map_or(0, |old| old.len);
            }
            Op::Seal => {}
        }
        Ok(())
    }

    pub fn get(&self, table: u8, key: &[u8]) -> Option<&Record> {
        self.map.get(&(table, key.to_vec()))
    }

    pub fn prefixed<'a>(&'a self, table: u8, prefix: &'a [u8]) -> impl Iterator<Item = (&'a [u8], &'a Record)> + 'a {
        self.map
            .range((Bound::Included((table, prefix.to_vec())), Bound::Unbounded))
            .take_while(move |((found, key), _)| *found == table && key.starts_with(prefix))
            .map(|((_, key), record)| (key.as_slice(), record))
    }

    pub fn after(&self, table: u8, prefix: &[u8], after: Option<&[u8]>) -> Option<(&[u8], &Record)> {
        let start = match after {
            Some(key) => Bound::Excluded((table, key.to_vec())),
            None => Bound::Included((table, prefix.to_vec())),
        };
        self.map.range((start, Bound::Unbounded)).next().filter(|((found, key), _)| *found == table && key.starts_with(prefix)).map(|((_, key), record)| (key.as_slice(), record))
    }

    pub fn latest(&self, table: u8, prefix: &[u8]) -> Option<(&[u8], &Record)> {
        let mut upper = prefix.to_vec();
        while upper.last() == Some(&0xff) {
            upper.pop();
        }
        let end = match upper.last_mut() {
            Some(last) => {
                *last += 1;
                Bound::Excluded((table, upper))
            }
            None => Bound::Excluded((table.wrapping_add(1), Vec::new())),
        };
        let end = if table == u8::MAX && prefix.iter().all(|byte| *byte == 0xff) { Bound::Unbounded } else { end };
        self.map.range((Bound::Included((table, prefix.to_vec())), end)).next_back().map(|((_, key), record)| (key.as_slice(), record))
    }

    pub fn records(&self) -> impl Iterator<Item = (u8, &[u8], &Record)> {
        self.map.iter().map(|((table, key), record)| (*table, key.as_slice(), record))
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.live = 0;
    }
}
