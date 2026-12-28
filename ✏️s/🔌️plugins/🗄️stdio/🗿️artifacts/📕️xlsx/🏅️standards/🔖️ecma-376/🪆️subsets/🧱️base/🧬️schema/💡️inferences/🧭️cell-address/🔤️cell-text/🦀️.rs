//! 🔍️ Bounded navigation of authored SpreadsheetML search text.

use super::{WorksheetAttributeCursor, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, XlsxSnapshot, XmlNode, SPREADSHEETML_NAMESPACES};
use super::shared_string_index::SharedStringIndexCursor;
use super::shared_string_table::{SharedStringTableCursor, SharedStringTableStatus};
use super::worksheet_cells::WorksheetCellPosition;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::CellTextDecoder;

/// 🚦️ Reports a yielded scalar, a storage requirement, or traversal progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetCellTextStatus {
    Progress,
    Character(char),
    NeedPathBytes(usize),
    Complete,
}

use WorksheetCellTextStatus as Status;

#[derive(Clone, Copy, Debug, Default)]
enum Phase {
    #[default]
    CellType,
    SharedIndex,
    SharedEntry,
    Inline,
    Scalar,
    Shared,
    Complete,
}

/// 📖️ Reads one physical cell from an unchanged worksheet and workbook snapshot.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetCellTextCursor {
    phase: Phase,
    attribute: WorksheetAttributeCursor,
    shared_index: SharedStringIndexCursor,
    shared_entry: SharedStringTableCursor,
    text: TextCursor,
}

impl WorksheetCellTextCursor {
    /// 🔄️ Starts another cell in the same unchanged workbook, retaining its table location.
    pub fn reset_cell(&mut self) {
        *self = Self { shared_entry: self.shared_entry, ..Self::default() };
    }

    /// ⏭️ Consumes up to `grant` work units and emits at most one Unicode scalar.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, workbook: &[u8], worksheet: &XmlNode, cell: WorksheetCellPosition, path_storage: &mut [u8], grant: usize) -> Result<(usize, Status), &'static str> {
        if matches!(self.phase, Phase::Complete) { return Ok((0, Status::Complete)); }
        if grant == 0 { return Ok((0, Status::Progress)); }
        if matches!(self.phase, Phase::SharedEntry) {
            let Some(index) = self.shared_index.index() else { return Err("worksheet shared-string index is invalid"); };
            let (work, status) = self.shared_entry.advance(snapshot, workbook, index, path_storage, grant)?;
            return match status {
                SharedStringTableStatus::NeedBytes(required) => Ok((work, Status::NeedPathBytes(required))),
                SharedStringTableStatus::Progress => Ok((work, Status::Progress)),
                SharedStringTableStatus::Complete => {
                    self.text = TextCursor::new(Container::Rich);
                    self.phase = Phase::Shared;
                    Ok((work, Status::Progress))
                }
            };
        }
        let (work, status) = if matches!(self.phase, Phase::Shared) {
            let root = self.shared_entry.root(snapshot).ok_or("worksheet shared-string table is missing")?;
            let entry = self.shared_entry.entry(snapshot).ok_or("worksheet shared-string index is outside the table")?;
            self.text.advance(&[root, entry], grant)?
        } else {
            let [data, row, column] = cell.path;
            let data = child(worksheet, data).ok_or("worksheet text data is missing")?;
            let row = child(data, row).ok_or("worksheet text row is missing")?;
            let node = child(row, column).ok_or("worksheet text cell is missing")?;
            let scope = [worksheet, data, row, node];
            match self.phase {
                Phase::CellType => {
                    let (work, done) = self.attribute.advance_for(&scope, "t", &[""], grant)?;
                    if done {
                        self.phase = match self.attribute.value(node) {
                            Some("s") => Phase::SharedIndex,
                            Some("inlineStr") => {
                                self.text = TextCursor::new(Container::InlineCell);
                                Phase::Inline
                            }
                            Some("str") => {
                                self.text = TextCursor::new(Container::EscapedValueCell);
                                Phase::Scalar
                            }
                            Some("n" | "b" | "e" | "d") | None => {
                                self.text = TextCursor::new(Container::ValueCell);
                                Phase::Scalar
                            }
                            _ => Phase::Complete,
                        };
                    }
                    (work, Status::Progress)
                }
                Phase::SharedIndex => {
                    let (work, done) = self.shared_index.advance(&scope, grant)?;
                    if done {
                        let index = self.shared_index.index().ok_or("worksheet shared-string index is invalid")?;
                        self.shared_entry.retarget(index);
                        self.phase = Phase::SharedEntry;
                    }
                    (work, Status::Progress)
                }
                Phase::Inline | Phase::Scalar => self.text.advance(&scope, grant)?,
                Phase::SharedEntry | Phase::Shared | Phase::Complete => unreachable!(),
            }
        };
        if status == Status::Complete { self.phase = Phase::Complete; }
        Ok((work, status))
    }
}

#[derive(Clone, Copy, Debug, Default)]
enum Container {
    #[default]
    ValueCell,
    EscapedValueCell,
    InlineCell,
    Rich,
    Run,
    Text,
    EscapedText,
}

impl Container {
    fn accepts(self, local: &str) -> Option<Container> {
        match (self, local) {
            (Self::ValueCell, "v") => Some(Self::Text),
            (Self::EscapedValueCell, "v") | (Self::Rich | Self::Run, "t") => Some(Self::EscapedText),
            (Self::InlineCell, "is") => Some(Self::Rich),
            (Self::Rich, "r") => Some(Self::Run),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    kind: Container,
    index: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct TextCursor {
    frames: [Frame; 4],
    depth: usize,
    offset: usize,
    decoder: CellTextDecoder,
    dialect: Option<&'static str>,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
}

impl TextCursor {
    fn new(container: Container) -> Self {
        let mut cursor = Self::default();
        cursor.frames[0].kind = container;
        cursor
    }

    fn advance(&mut self, ancestors: &[&XmlNode], grant: usize) -> Result<(usize, Status), &'static str> {
        let original = ancestors[0];
        let mut used = 0;
        if self.dialect.is_none() {
            let Some(XmlNode::Element { name, .. }) = ancestors.last() else { return Err("worksheet text root is missing"); };
            let (work, done) = self.name.advance(name, grant);
            used += work;
            if !done || used == grant { return Ok((used, Status::Progress)); }
            let (prefix, _) = self.name.parts(name).ok_or("worksheet text root name changed")?;
            let ancestor = |index| ancestors.get(index).copied();
            let (work, done) = self.namespace.advance_in(ancestors.len(), &ancestor, prefix, grant - used);
            used += work;
            if !done || used == grant { return Ok((used, Status::Progress)); }
            let uri = self.namespace.namespace_in(&ancestor).ok_or("worksheet text root namespace is missing")?;
            self.dialect = SPREADSHEETML_NAMESPACES.into_iter().find(|&namespace| namespace == uri);
            if self.dialect.is_none() { return Err("worksheet text root is outside SpreadsheetML"); }
            self.reset_element();
            used += 1;
        }
        while used < grant {
            let mut scope = [original; 8];
            scope[..ancestors.len()].copy_from_slice(ancestors);
            let mut parent = ancestors[ancestors.len() - 1];
            for index in 0..self.depth {
                parent = child(parent, self.frames[index].index).ok_or("worksheet text ancestor changed")?;
                scope[ancestors.len() + index] = parent;
            }
            let frame = self.frames[self.depth];
            let escaped = matches!(frame.kind, Container::EscapedText);
            let node = child(parent, frame.index);
            if escaped {
                if let Some(value) = self.decoder.pop(node.is_none()) {
                    return Ok((used + 1, Status::Character(value)));
                }
            }
            let Some(node) = node else {
                if self.depth == 0 { return Ok((used, Status::Complete)); }
                self.depth -= 1;
                self.next();
                used += 1;
                continue;
            };
            if matches!(frame.kind, Container::Text | Container::EscapedText) {
                if let XmlNode::Text { text } | XmlNode::CData { text } = node {
                    let rest = text.get(self.offset..).ok_or("worksheet text node changed")?;
                    if let Some(value) = rest.chars().next() {
                        self.offset += value.len_utf8();
                        used += 1;
                        if !escaped { return Ok((used, Status::Character(value))); }
                        self.decoder.push(value);
                        continue;
                    }
                }
                self.next();
                used += 1;
                continue;
            }
            let XmlNode::Element { name, .. } = node else {
                self.next();
                used += 1;
                continue;
            };
            let (work, done) = self.name.advance(name, grant - used);
            used += work;
            if !done || used == grant { break; }
            let (prefix, local) = self.name.parts(name).ok_or("worksheet text element name changed")?;
            let Some(kind) = frame.kind.accepts(local) else {
                self.next();
                used += 1;
                continue;
            };
            let depth = ancestors.len() + self.depth;
            scope[depth] = node;
            let scope = &scope[..=depth];
            let ancestor = |index| scope.get(index).copied();
            let (work, done) = self.namespace.advance_in(scope.len(), &ancestor, prefix, grant - used);
            used += work;
            if !done || used == grant { break; }
            let namespace = self.namespace.namespace_in(&ancestor);
            if !prefix.is_empty() && namespace.is_none() { return Err("unbound XML namespace prefix in worksheet text"); }
            if namespace == self.dialect {
                self.depth += 1;
                self.frames[self.depth] = Frame { kind, index: 0 };
                if matches!(kind, Container::EscapedText) { self.decoder = CellTextDecoder::default(); }
                self.reset_element();
            } else {
                self.next();
            }
            used += 1;
        }
        Ok((used, Status::Progress))
    }

    fn next(&mut self) {
        self.frames[self.depth].index += 1;
        self.reset_element();
    }

    fn reset_element(&mut self) {
        self.offset = 0;
        self.name = WorksheetQualifiedNameCursor::default();
        self.namespace = WorksheetNamespaceCursor::default();
    }
}

fn child(node: &XmlNode, index: usize) -> Option<&XmlNode> {
    let XmlNode::Element { children, .. } = node else { return None; };
    children.get(index)
}
