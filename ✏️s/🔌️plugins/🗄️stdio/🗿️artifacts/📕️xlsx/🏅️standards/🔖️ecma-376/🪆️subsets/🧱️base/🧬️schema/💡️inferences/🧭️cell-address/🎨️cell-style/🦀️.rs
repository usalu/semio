//! 🎨️ Bounded observation of the authored style of a physical worksheet cell.

use super::{WorksheetAttributeCursor, XmlNode, worksheet_cells::WorksheetCellPosition};

/// 🧾️ Distinguishes a missing cell, an implicit style, an explicit style, and invalid authored references.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthoredCellStyle {
    MissingCell,
    Absent,
    Explicit(u32),
    Malformed,
    OutOfRange(u32),
}

/// 🚦️ Reports a yielded observation or bounded progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellStyleStatus { Progress, Complete(AuthoredCellStyle) }

/// 🔎️ Observes only the authored cell attribute, without resolving inherited formatting.
/// The caller supplies the original revision, physical cell position from `WorksheetCellCursor`,
/// and number of cell format records; all must remain unchanged across turns.
#[derive(Clone, Copy, Debug, Default)]
pub struct CellStyleCursor {
    source: Option<(usize, Option<WorksheetCellPosition>, [u8; 32], usize)>,
    attribute: WorksheetAttributeCursor,
    phase: u8,
    offset: usize,
    digits: u32,
    lexical: u8,
    result: Option<AuthoredCellStyle>,
}

impl CellStyleCursor {
    fn scope<'a>(root: &'a XmlNode, position: WorksheetCellPosition) -> Result<[&'a XmlNode; 4], &'static str> {
        fn child(node: &XmlNode, index: usize) -> Option<&XmlNode> {
            let XmlNode::Element { children, .. } = node else { return None };
            children.get(index)
        }
        let [data, row, cell] = position.path;
        let data = child(root, data).ok_or("worksheet style data changed")?;
        let row = child(data, row).ok_or("worksheet style row changed")?;
        let cell = child(row, cell).ok_or("worksheet style cell changed")?;
        Ok([root, data, row, cell])
    }

    fn bind(&mut self, root: &XmlNode, position: Option<WorksheetCellPosition>, revision: [u8; 32], style_count: usize) -> Result<(), &'static str> {
        let source = (root as *const XmlNode as usize, position, revision, style_count);
        match self.source {
            Some(original) if original != source => Err("worksheet style source changed"),
            Some(_) => Ok(()),
            None => { self.source = Some(source); Ok(()) }
        }
    }

    /// ⏭️ Examines at most `grant` XML-name, namespace, or style-value bytes.
    pub fn advance(&mut self, root: &XmlNode, position: Option<WorksheetCellPosition>, revision: [u8; 32], style_count: usize, grant: usize) -> Result<(usize, CellStyleStatus), &'static str> {
        if self.source.is_some_and(|original| original != (root as *const XmlNode as usize, position, revision, style_count)) { return Err("worksheet style source changed"); }
        if let Some(result) = self.result { return Ok((0, CellStyleStatus::Complete(result))); }
        if grant == 0 { return Ok((0, CellStyleStatus::Progress)); }
        self.bind(root, position, revision, style_count)?;
        let Some(position) = position else { self.result = Some(AuthoredCellStyle::MissingCell); return Ok((1, CellStyleStatus::Complete(AuthoredCellStyle::MissingCell))); };
        let scope = Self::scope(root, position)?;
        let mut used = 0;
        if self.phase == 0 {
            let (work, done) = self.attribute.advance_for(&scope, "s", &[""], grant)?;
            used += work;
            if !done || used == grant { return Ok((used, CellStyleStatus::Progress)); }
            self.phase = 1;
        }
        let Some(raw) = self.attribute.value(scope[3]) else {
            self.result = Some(AuthoredCellStyle::Absent);
            return Ok((used + 1, CellStyleStatus::Complete(AuthoredCellStyle::Absent)));
        };
        while used < grant && self.offset < raw.len() {
            let byte = raw.as_bytes()[self.offset];
            self.offset += 1;
            used += 1;
            let space = matches!(byte, b' ' | b'\t' | b'\r' | b'\n');
            if self.lexical == 0 && space { continue; }
            if self.lexical == 0 && byte == b'+' { self.lexical = 1; continue; }
            if byte.is_ascii_digit() && self.lexical != 3 {
                self.lexical = 2;
                let Some(value) = self.digits.checked_mul(10).and_then(|n| n.checked_add(u32::from(byte - b'0'))) else {
                    self.result = Some(AuthoredCellStyle::Malformed);
                    return Ok((used, CellStyleStatus::Complete(AuthoredCellStyle::Malformed)));
                };
                self.digits = value;
                continue;
            }
            if space && matches!(self.lexical, 2 | 3) { self.lexical = 3; continue; }
            self.result = Some(AuthoredCellStyle::Malformed);
            return Ok((used, CellStyleStatus::Complete(AuthoredCellStyle::Malformed)));
        }
        if self.offset < raw.len() || used == grant { return Ok((used, CellStyleStatus::Progress)); }
        let result = if !matches!(self.lexical, 2 | 3) { AuthoredCellStyle::Malformed }
            else if self.digits as usize >= style_count { AuthoredCellStyle::OutOfRange(self.digits) }
            else { AuthoredCellStyle::Explicit(self.digits) };
        self.result = Some(result);
        Ok((used + 1, CellStyleStatus::Complete(result)))
    }

    /// 📎️ Borrows the authored spelling after completion without allocating or normalizing it.
    pub fn raw_style<'a>(&self, root: &'a XmlNode, position: Option<WorksheetCellPosition>, revision: [u8; 32], style_count: usize) -> Result<Option<&'a str>, &'static str> {
        if self.source != Some((root as *const XmlNode as usize, position, revision, style_count)) { return Err("worksheet style source changed"); }
        if self.result.is_none() { return Err("worksheet style observation is incomplete"); }
        let Some(position) = position else { return Ok(None) };
        Ok(self.attribute.value(Self::scope(root, position)?[3]))
    }
}
