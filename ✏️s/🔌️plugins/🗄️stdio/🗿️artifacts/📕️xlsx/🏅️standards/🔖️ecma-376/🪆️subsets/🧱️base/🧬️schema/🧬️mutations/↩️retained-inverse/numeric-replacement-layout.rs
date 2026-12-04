//! 📐 Source-bound geometry for canonical direct-cell SetCell reconstruction.

use semio_framework_value::{ValueError, retained_clone::RetainedCloneRef};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

type Identity = (u64, usize, usize, usize);

#[derive(Clone, Copy)]
pub(super) enum DirectCellContent { Number, Boolean(&'static str), Empty }

/// 🧱 Describes the exact original attributes and names used by direct-cell reconstruction.
pub struct NumericReplacementLayout {
    original: Identity,
    value: Identity,
    attributes: usize,
    remove_type: Option<usize>,
    write_type: Option<usize>,
    type_changes: bool,
    content: DirectCellContent,
    qualified_prefix_bytes: usize,
}

impl NumericReplacementLayout {
    pub(super) fn select(
        original: RetainedCloneRef<'_, XmlNode>, value: RetainedCloneRef<'_, XlsxCellValue>, type_index: Option<usize>,
    ) -> Result<Self, ValueError> {
        let XmlNode::Element { name, attrs, children } = original.get() else { return Err(fault()); };
        let content = match value.get() {
            XlsxCellValue::Number(number) if number.is_finite() => DirectCellContent::Number,
            XlsxCellValue::Boolean(flag) => DirectCellContent::Boolean(if *flag { "1" } else { "0" }),
            XlsxCellValue::Empty => DirectCellContent::Empty,
            _ => return Err(fault()),
        };
        if !matches!(children.as_slice(), [] | [XmlNode::Element { .. }])
            || type_index.is_some_and(|index| !attrs.get(index).is_some_and(|attr| attr.name == "t" && matches!(attr.value.as_str(), "n" | "b" | "s")))
        { return Err(fault()); }
        let (remove_type, write_type, type_changes) = match content {
            DirectCellContent::Boolean(_) => (
                None, Some(type_index.unwrap_or(attrs.len())),
                type_index.is_none_or(|index| attrs[index].value != "b"),
            ),
            _ => (type_index, None, type_index.is_some()),
        };
        let attributes = attrs.len() - usize::from(remove_type.is_some())
            + usize::from(write_type == Some(attrs.len()));
        let qualified_prefix_bytes = if name == "c" { 0 }
            else if name.ends_with(":c") { name.len() - 1 }
            else { return Err(fault()); };
        Ok(Self {
            original: original.reference_identity(), value: value.reference_identity(),
            attributes, remove_type, write_type, type_changes, content, qualified_prefix_bytes,
        })
    }

    /// 🛡 Verifies the exact old XML node and typed direct-cell mutation before a staging turn.
    pub fn matches(&self, original: RetainedCloneRef<'_, XmlNode>, value: RetainedCloneRef<'_, XlsxCellValue>) -> bool {
        self.original == original.reference_identity() && self.value == value.reference_identity()
    }

    pub(super) fn content(&self) -> DirectCellContent { self.content }
    pub(super) fn type_changes(&self) -> bool { self.type_changes }
    pub(super) fn writes_type_at(&self, index: usize) -> bool { self.write_type == Some(index) }

    /// 📏 Reports the retained attributes in their rebuilt order.
    pub fn attribute_count(&self) -> usize { self.attributes }

    /// ↪ Returns the original attribute at the given rebuilt attribute position.
    pub fn original_attribute(&self, index: usize) -> Option<usize> {
        (index < self.attributes && !self.writes_type_at(index)).then(|| index + usize::from(self.remove_type.is_some_and(|removed| removed <= index)))
    }

    /// 🏷 Returns the byte length of the original namespace prefix, including its colon.
    pub fn qualified_prefix_bytes(&self) -> usize { self.qualified_prefix_bytes }
}

fn fault() -> ValueError { ValueError::invariant("original SetCell is outside the canonical numeric replacement shape") }
