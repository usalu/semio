//! 🧮️ Borrowed comparison of worksheet content outside an array rectangle.

use super::*;
struct OutsideNode<'a> {
    node: &'a XmlNode,
    reference: Option<String>,
    children: Option<Vec<OutsideNode<'a>>>,
}

impl<'a> OutsideNode<'a> {
    fn raw(node: &'a XmlNode) -> Self { Self { node, reference: None, children: None } }

    fn matches(&self, other: &Self) -> bool {
        let (XmlNode::Element { name: left_name, attrs: left_attrs, children: left_children }, XmlNode::Element { name: right_name, attrs: right_attrs, children: right_children }) = (self.node, other.node) else { return self.node == other.node };
        let attrs_match = match (self.reference.as_deref(), other.reference.as_deref()) {
            (None, None) => left_attrs == right_attrs,
            (left, right) => attributes(left_attrs, left).eq(attributes(right_attrs, right)),
        };
        if left_name != right_name || !attrs_match { return false; }
        match (&self.children, &other.children) {
            (None, None) => left_children == right_children,
            (left, right) => {
                let left_len = left.as_ref().map_or(left_children.len(), Vec::len);
                let right_len = right.as_ref().map_or(right_children.len(), Vec::len);
                left_len == right_len && (0..left_len).all(|i| {
                    let raw_left = OutsideNode::raw(&left_children[i]);
                    let raw_right = OutsideNode::raw(&right_children[i]);
                    left.as_ref().map_or(&raw_left, |nodes| &nodes[i]).matches(right.as_ref().map_or(&raw_right, |nodes| &nodes[i]))
                })
            }
        }
    }
}

fn attributes<'a>(attrs: &'a [XmlAttr], reference: Option<&'a str>) -> impl Iterator<Item = (&'a str, &'a str)> {
    let replace = reference.and_then(|_| attrs.iter().position(|attr| attr.name == "r"));
    attrs.iter().enumerate().map(move |(index, attr)| {
        let value = if replace == Some(index) { reference.unwrap() } else { attr.value.as_str() };
        (attr.name.as_str(), value)
    }).chain(reference.filter(|_| replace.is_none()).map(|value| ("r", value)))
}

fn outside_array_view<'a>(sheet: &'a XmlNode, scope: &[(String, String)], namespace: &str, bounds: (u32, u32, u32, u32)) -> Result<OutsideNode<'a>, String> {
    let XmlNode::Element { children: rows, .. } = sheet else { return Err("array worksheet is not sheetData".into()) };
    let positions: Vec<_> = positioned_worksheet_children(rows, scope, namespace, WorksheetAxis::Rows).map(|row| row.map(|row| (row.index, row.position, row.scope))).collect::<Result<_, _>>()?;
    let mut result: Vec<_> = rows.iter().map(|node| Some(OutsideNode::raw(node))).collect();
    let (first_row, first_col, last_row, last_col) = bounds;
    for (index, row_number, row_scope) in positions.into_iter().rev() {
        if !(first_row..=last_row).contains(&row_number) { continue; }
        let XmlNode::Element { attrs, children, .. } = &rows[index] else { unreachable!() };
        let cells: Vec<_> = positioned_worksheet_children(children, &row_scope, namespace, WorksheetAxis::Columns(row_number)).map(|cell| cell.map(|cell| (cell.index, cell.position))).collect::<Result<_, _>>()?;
        let mut kept: Vec<_> = children.iter().map(|node| Some(OutsideNode::raw(node))).collect();
        for (cell_index, column) in cells.into_iter().rev() {
            if (first_col..=last_col).contains(&column) { kept[cell_index] = None; }
            else {
                kept[cell_index].as_mut().expect("positioned cell").reference = Some(format!("{}{row_number}", column_letter(column)));
            }
        }
        let kept: Vec<_> = kept.into_iter().flatten().collect();
        if kept.is_empty() && attrs.len() == 1 && attrs[0].name == "r" && attrs[0].value == row_number.to_string() { result[index] = None; }
        else { result[index].as_mut().expect("positioned row").children = Some(kept); }
    }
    Ok(OutsideNode { node: sheet, reference: None, children: Some(result.into_iter().flatten().collect()) })
}

/// 🧮️ Compares the exact outside-array transformations without cloning either worksheet.
pub(super) fn outside_array_matches(left: &XmlNode, right: &XmlNode, scope: &[(String, String)], namespace: &str, bounds: (u32, u32, u32, u32)) -> Result<bool, String> {
    let left = outside_array_view(left, scope, namespace, bounds)?;
    let right = outside_array_view(right, scope, namespace, bounds)?;
    Ok(left.matches(&right))
}
