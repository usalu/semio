//! 🔣️ Borrowed canonical JSON tree for authored text layout.
use super::{DrawingNamedFamily, DrawingSourceTextSize, DrawingTextAffine, DrawingTextFamily, DrawingTextLayout};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonText, ArtifactCanonicalJsonTree};
use semio_framework_value::{ValueError, ValueRefusalKind};

fn missing() -> ValueError { ValueError::new(ValueRefusalKind::InvalidValue, "text layout tree ordinal is absent") }

impl ArtifactCanonicalJsonTree for DrawingTextFamily {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(ArtifactCanonicalJsonNode::String(self.as_str())) }
}

impl ArtifactCanonicalJsonTree for DrawingNamedFamily {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(ArtifactCanonicalJsonNode::String(self.as_str())) }
}

impl ArtifactCanonicalJsonTree for DrawingSourceTextSize {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> {
        Ok(match self.as_unitless() { Some(value) => ArtifactCanonicalJsonNode::F64(value), None => ArtifactCanonicalJsonNode::String(self.as_expression().expect("source expression")) })
    }
}

impl ArtifactCanonicalJsonTree for DrawingTextAffine {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(ArtifactCanonicalJsonNode::Array(6)) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> {
        match ordinal { 0 => Ok(&self.a), 1 => Ok(&self.b), 2 => Ok(&self.c), 3 => Ok(&self.d), 4 => Ok(&self.e), 5 => Ok(&self.f), _ => Err(missing()) }
    }
}

impl ArtifactCanonicalJsonTree for DrawingTextLayout {
    fn canonical_tree_node(&self) -> Result<ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(ArtifactCanonicalJsonNode::Object(6)) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<ArtifactCanonicalJsonText<'_>, ValueError> {
        ["content", "family", "x", "y", "size", "transform"].get(ordinal).copied().map(Into::into).ok_or_else(missing)
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> {
        match ordinal { 0 => Ok(&self.content), 1 => Ok(&self.family), 2 => Ok(&self.x), 3 => Ok(&self.y), 4 => Ok(&self.size), 5 => Ok(&self.transform), _ => Err(missing()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_affine_has_six_ordered_numeric_children() {
        let value = DrawingTextAffine { a: 2.0, b: 0.0, c: 1.0, d: 3.0, e: 5.0, f: 6.0 };
        assert!(matches!(value.canonical_tree_node().unwrap(), ArtifactCanonicalJsonNode::Array(6)));
        for (index, expected) in value.as_array().into_iter().enumerate() {
            assert!(matches!(value.canonical_tree_child(index).unwrap().canonical_tree_node().unwrap(), ArtifactCanonicalJsonNode::F64(actual) if actual == expected));
        }
        assert!(value.canonical_tree_child(6).is_err());
    }
    #[test]
    fn canonical_source_metadata_omits_absent_values() {
        use super::super::DrawingSourceTextMetadata;
        let value = DrawingSourceTextMetadata { family: Some(DrawingNamedFamily::new("Helvetica, serif".into()).unwrap()), size: Some(DrawingSourceTextSize::expression("125%".into()).unwrap()), transform: None };
        assert!(matches!(value.canonical_tree_node().unwrap(), ArtifactCanonicalJsonNode::Object(2)));
        assert!(matches!(value.canonical_tree_child(0).unwrap().canonical_tree_node().unwrap(), ArtifactCanonicalJsonNode::String("Helvetica, serif")));
        assert!(matches!(value.canonical_tree_child(1).unwrap().canonical_tree_node().unwrap(), ArtifactCanonicalJsonNode::String("125%")));
    }
}
