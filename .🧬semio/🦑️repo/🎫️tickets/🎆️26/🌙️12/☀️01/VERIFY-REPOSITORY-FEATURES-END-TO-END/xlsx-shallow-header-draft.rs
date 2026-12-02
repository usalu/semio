//! 🏷️ Ticket-only shallow XML element-header staging draft.

/// 🌿️ A borrowed unchanged header or an owned header without child copies.
pub enum StagedElementHeader<'a> { Borrowed(&'a XmlNode), Edited(XmlNode) }

impl StagedElementHeader<'_> {
    /// 📍️ Borrows the effective header; child traversal stays with the original view coordinate.
    pub fn header(&self) -> &XmlNode { match self { Self::Borrowed(node) => node, Self::Edited(node) => node } }
}

/// 🏗️ Stages a name/attribute change while leaving child validation and traversal with the caller.
pub fn stage_element_header<'a>(header: &'a XmlNode, diff: &XmlElementDiff) -> MutationApplyResult<StagedElementHeader<'a>> {
    let XmlNode::Element { name, attrs, .. } = header else { return Err(MutationApplyError::new("mutation.apply.kind-mismatch", "element diff targets a non-element node")) };
    if let Some(attributes) = &diff.attributes { validate_xml_attrs(attrs, attributes)?; }
    let attributes_empty = diff.attributes.as_ref().is_none_or(|value| value.removed.is_empty() && value.modified.is_empty() && value.added.is_empty() && value.order.is_empty());
    if diff.name.is_none() && attributes_empty { return Ok(StagedElementHeader::Borrowed(header)); }
    let attrs = diff.attributes.as_ref().map_or_else(|| attrs.clone(), |attributes| apply_attrs_diff(attrs, attributes));
    Ok(StagedElementHeader::Edited(XmlNode::Element { name: diff.name.clone().unwrap_or_else(|| name.clone()), attrs, children: Vec::new() }))
}
