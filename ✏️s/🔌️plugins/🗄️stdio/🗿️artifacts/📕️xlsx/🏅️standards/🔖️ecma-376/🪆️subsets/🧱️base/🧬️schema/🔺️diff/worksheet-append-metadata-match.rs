//! 📑 Matches an authored append's sparse workbook metadata against its original source.

use super::{worksheet_insert_link::match_bytes, XlsxDiff};
use crate::standards::v_ecma_376::subsets::base::schema::{
    snapshot::{AppendMetadataCursor, AppendMetadataKind, AppendMetadataStep},
    vocabulary::{
        sheet_id::{SheetIdCursor, SheetIdStatus}, sheet_metadata::SheetIndexText, SML_NS,
        SML_NS_STRICT,
    },
};
use semio_s_artifact_stdio_xml::schema::{
    diff::{XmlAttributesDiff, XmlChildModified, XmlElementDiff, XmlNodeDiff},
    snapshot::{XmlAttr, XmlNode},
};

#[derive(Clone, Copy, Debug, Default)]
enum Stage {
    #[default]
    Source,
    Order,
    Value,
}

#[derive(Clone, Copy, Debug)]
struct Field {
    container: usize,
    item: usize,
    attribute: usize,
    value: usize,
}

impl Field {
    fn item_key(self) -> (usize, usize) { (self.container, self.item) }
}

/// 🧾 Proves that the candidate changes exactly the workbook indexes affected by an append.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetAppendMetadataCursor {
    stage: Stage,
    source: Option<(usize, usize, usize, bool)>,
    scan: AppendMetadataCursor,
    active: Option<(usize, usize)>,
    pending: Option<Field>,
    container_row: usize,
    item_row: usize,
    attribute_row: usize,
    order_row: usize,
    order_offset: usize,
    order_started: bool,
    number: SheetIdCursor,
    ready: bool,
}

impl WorksheetAppendMetadataCursor {
    /// ⏭ Checks candidate metadata against the unchanged workbook and its verified original sheet count.
    pub fn advance(&mut self, root: &XmlNode, namespace: &str, sheet_count: usize, diff: &XlsxDiff, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        let strict = match namespace {
            SML_NS => false,
            SML_NS_STRICT => true,
            _ => return Err("invalid workbook namespace"),
        };
        let source = (std::ptr::from_ref(root) as usize, std::ptr::from_ref(diff) as usize, sheet_count, strict);
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet append metadata source changed");
        }
        if maximum_work == 0 || self.ready {
            return Ok((0, self.ready));
        }
        let shape = diff.worksheet_insert_shape().ok_or("worksheet insertion has unexpected edits")?;
        self.source = Some(source);
        let mut remaining = maximum_work;
        while remaining != 0 {
            self.stage = match self.stage {
                Stage::Source => {
                    let (used, step) = self.scan.advance(root, namespace, sheet_count, remaining)?;
                    remaining -= used;
                    match step {
                        AppendMetadataStep::Pending => break,
                        AppendMetadataStep::Complete => {
                            self.finish(shape.metadata)?;
                            self.ready = true;
                            return Ok((maximum_work - remaining, true));
                        }
                        AppendMetadataStep::Field { container, item, attribute, kind, value }
                            if kind != AppendMetadataKind::DefinedName && value >= sheet_count =>
                        {
                            self.begin_field(shape.metadata, Field { container, item, attribute, value })?
                        }
                        AppendMetadataStep::Field { .. } => Stage::Source,
                    }
                }
                Stage::Order => {
                    let field = self.pending.ok_or("worksheet append metadata field is missing")?;
                    let actual = original_attributes(root, field)?;
                    let (_, authored) = self.candidate_item(shape.metadata)?;
                    if authored.order.len() != actual.len() {
                        return Err("worksheet append changes the workbook attribute order");
                    }
                    if self.order_row == actual.len() {
                        self.stage = Stage::Value;
                        continue;
                    }
                    if !self.order_started {
                        remaining -= 1;
                        self.order_started = true;
                    }
                    if match_bytes(
                        authored.order[self.order_row].as_bytes(),
                        actual[self.order_row].name.as_bytes(),
                        b"",
                        &mut self.order_offset,
                        &mut remaining,
                        "worksheet append changes the workbook attribute order",
                    )? {
                        self.order_row += 1;
                        self.order_offset = 0;
                        self.order_started = false;
                    }
                    Stage::Order
                }
                Stage::Value => {
                    let field = self.pending.ok_or("worksheet append metadata field is missing")?;
                    let original = original_attributes(root, field)?.get(field.attribute).ok_or("original workbook attribute is missing")?;
                    let (_, item) = self.candidate_item(shape.metadata)?;
                    let authored = item.modified.get(self.attribute_row).ok_or("worksheet append omits a workbook metadata change")?;
                    if authored.name != original.name {
                        return Err("worksheet append changes a different workbook attribute");
                    }
                    let (used, status) = self.number.advance(&authored.value, remaining);
                    remaining -= used;
                    let parsed = match status {
                        SheetIdStatus::Pending => break,
                        SheetIdStatus::Invalid => return Err("invalid authored workbook sheet index"),
                        SheetIdStatus::Value(value) => usize::try_from(value).map_err(|_| "invalid authored workbook sheet index")?,
                    };
                    let next = field.value.checked_add(1).ok_or("workbook sheet index overflow")?;
                    let spelling = SheetIndexText::from_parsed(&original.value, field.value, next);
                    if !spelling.matches_parsed(&authored.value, parsed) {
                        return Err("worksheet append authored the wrong workbook sheet index");
                    }
                    self.attribute_row += 1;
                    self.number = SheetIdCursor::default();
                    self.pending = None;
                    Stage::Source
                }
            };
        }
        Ok((maximum_work - remaining, false))
    }

    fn begin_field(&mut self, metadata: &[XmlChildModified], field: Field) -> Result<Stage, &'static str> {
        let changed_item = self.active != Some(field.item_key());
        if changed_item {
            if let Some((container, _)) = self.active {
                let (items, attributes) = self.candidate_item(metadata)?;
                if self.attribute_row != attributes.modified.len() {
                    return Err("worksheet append includes an unrelated workbook attribute");
                }
                if container == field.container {
                    self.item_row += 1;
                } else {
                    if self.item_row + 1 != items { return Err("worksheet append includes an unrelated workbook view"); }
                    self.container_row += 1;
                    self.item_row = 0;
                }
            }
            self.active = Some(field.item_key());
            self.attribute_row = 0;
            self.order_row = 0;
            self.order_offset = 0;
            self.order_started = false;
        }
        self.pending = Some(field);
        Ok(if changed_item { Stage::Order } else { Stage::Value })
    }

    fn candidate_item<'a>(&self, metadata: &'a [XmlChildModified]) -> Result<(usize, &'a XmlAttributesDiff), &'static str> {
        let (container, item) = self.active.ok_or("worksheet append metadata item is missing")?;
        let outer = metadata.get(self.container_row).ok_or("worksheet append omits a workbook metadata container")?;
        if outer.index != container { return Err("worksheet append changes a different workbook metadata container"); }
        let XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(children) }) = &outer.diff
            else { return Err("worksheet append metadata must change existing workbook views"); };
        if !children.removed.is_empty() || !children.added.is_empty() { return Err("worksheet append adds or removes workbook views"); }
        let inner = children.modified.get(self.item_row).ok_or("worksheet append omits a workbook view")?;
        if inner.index != item { return Err("worksheet append changes a different workbook view"); }
        let XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: Some(attributes), children: None }) = &inner.diff
            else { return Err("worksheet append view edit must change existing attributes"); };
        if !attributes.removed.is_empty() || !attributes.added.is_empty() { return Err("worksheet append adds or removes workbook view attributes"); }
        Ok((children.modified.len(), attributes))
    }

    fn finish(&self, metadata: &[XmlChildModified]) -> Result<(), &'static str> {
        if self.active.is_none() {
            return if metadata.is_empty() { Ok(()) } else { Err("worksheet append includes unrelated workbook metadata") };
        }
        let (items, attributes) = self.candidate_item(metadata)?;
        if self.container_row + 1 != metadata.len() || self.item_row + 1 != items || self.attribute_row != attributes.modified.len() {
            return Err("worksheet append includes unrelated workbook metadata");
        }
        Ok(())
    }
}

fn original_attributes(root: &XmlNode, field: Field) -> Result<&[XmlAttr], &'static str> {
    let XmlNode::Element { children, .. } = root else { return Err("original workbook root is missing") };
    let Some(XmlNode::Element { children, .. }) = children.get(field.container) else { return Err("original workbook metadata is missing") };
    let Some(XmlNode::Element { attrs, .. }) = children.get(field.item) else { return Err("original workbook view is missing") };
    Ok(attrs)
}
