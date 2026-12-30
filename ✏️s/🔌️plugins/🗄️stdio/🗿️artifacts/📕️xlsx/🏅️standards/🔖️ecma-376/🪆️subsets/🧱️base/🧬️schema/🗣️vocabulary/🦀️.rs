//! 🗣️ SpreadsheetML namespaces, relationships and logical XML traversal.

#[path = "🏷️qualified-names/🦀️.rs"]
mod qualified_names;
pub use qualified_names::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};


pub use semio_s_artifact_stdio_xlsx_base_scratch_growth::native_validation;

#[path = "📦️part-path/🦀️.rs"]
mod part_path;
pub use part_path::CanonicalPartPathCursor;

#[path = "🧭️revision/🦀️.rs"]
pub mod revision;

pub use semio_s_artifact_stdio_xlsx_base_rectangle_overlap as rectangle_overlap;

#[path = "worksheet-title.rs"]
mod worksheet_title;
pub use worksheet_title::{WorksheetTitleCursor, WorksheetTitleStep};

#[path = "📅️iso-date/🦀️.rs"]
pub mod iso_date;

#[path = "sheet-id.rs"]
pub mod sheet_id;

#[path = "worksheet-part-ordinal.rs"]
mod worksheet_part_ordinal;
pub use worksheet_part_ordinal::{WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus, STEM_TEXT as WORKSHEET_TARGET_STEM, SUFFIX_TEXT as WORKSHEET_TARGET_SUFFIX};

#[path = "worksheet-part-selection.rs"]
mod worksheet_part_selection;
pub use worksheet_part_selection::{WorksheetPartCollisionCursor, WorksheetPartNameAllocator, WorksheetRelationshipTarget};

#[path = "worksheet-relationship-slot.rs"]
mod worksheet_relationship_slot;
pub use worksheet_relationship_slot::{authored_worksheet_relationship_attributes, authored_worksheet_relationship_attributes_for_prefix, WorksheetRelationshipAllocator, WorksheetRelationshipChoice, WorksheetRelationshipDialect};

#[path = "📑️sheet-metadata/🦀️.rs"]
pub mod sheet_metadata;

#[path = "🧮️formula/🦀️.rs"]
pub mod formula;

#[path = "formula-classifier.rs"]
mod formula_classifier;
pub use formula_classifier::{FormulaCellKind, FormulaScan};

#[path = "🔤️shared-string-reference/🦀️.rs"]
mod shared_string_reference;
pub use shared_string_reference::shift_shared_string_references;

#[path = "🔤️escaped-text/🦀️.rs"]
mod escaped_text;
pub use escaped_text::{CellTextDecoder, decode_cell_text, encode_cell_text};

/// 📎️ Appends decoded text from one SpreadsheetML text element, including fragmented XML text.
pub fn append_escaped_cell_text(children: &[semio_s_artifact_stdio_xml::schema::snapshot::XmlNode], output: &mut String) {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    let mut fragments = children.iter().filter_map(|node| match node {
        XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()),
        _ => None,
    });
    let Some(first) = fragments.next() else { return };
    if let Some(second) = fragments.next() {
        let mut joined = String::from(first);
        joined.push_str(second);
        joined.extend(fragments);
        output.push_str(&decode_cell_text(&joined));
    } else {
        output.push_str(&decode_cell_text(first));
    }
}

/// 📖️ Reads visible SpreadsheetML string text from direct text and rich-text runs, excluding phonetic annotations.
pub fn rich_string_text(node: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, parent_scope: &[(String, String)], namespace: &str) -> Result<String, String> {
    let mut output = String::new();
    visit_rich_string(node, parent_scope, namespace, Some(&mut output))?;
    Ok(output)
}

/// 🔎️ Checks rich-string XML using the same namespace traversal as text projection.
pub fn validate_rich_string(node: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, parent_scope: &[(String, String)], namespace: &str) -> Result<(), String> {
    visit_rich_string(node, parent_scope, namespace, None)
}

fn visit_rich_string(node: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, parent_scope: &[(String, String)], namespace: &str, mut output: Option<&mut String>) -> Result<(), String> {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    let scope = namespace_scope(parent_scope, node);
    let XmlNode::Element { children, .. } = node else { return Ok(()) };
    for child in children {
        let XmlNode::Element { name, children, .. } = child else { continue };
        let child_scope = namespace_scope(&scope, child);
        let (uri, local) = expanded_element_name(name, &child_scope)?;
        if uri == namespace && local == "t" {
            if let Some(output) = output.as_deref_mut() { append_escaped_cell_text(children, output); }
        }
        else if uri == namespace && local == "r" {
            for text in children {
                if element_matches(text, &namespace_scope(&child_scope, text), &[namespace], "t")? {
                    if let (Some(output), XmlNode::Element { children, .. }) = (output.as_deref_mut(), text) { append_escaped_cell_text(children, output); }
                }
            }
        }
    }
    Ok(())
}

//#region 🔖️Constants
pub const SML_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
pub const SML_NS_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
pub const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
pub const R_NS_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships";
pub const WORKBOOK_PART: &str = "xl/workbook.xml";
pub const SHARED_STRINGS_PART: &str = "xl/sharedStrings.xml";
pub const WORKBOOK_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml";

/// 🏷️ Matches the registered Workbook part media type by its case-insensitive name.
pub fn workbook_media_type_matches(content_type: &str) -> bool {
    content_type.split(';').next().is_some_and(|name| name.eq_ignore_ascii_case(WORKBOOK_CONTENT_TYPE))
}
pub const WORKSHEET_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml";
pub const SHARED_STRINGS_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml";
pub const REL_TYPE_WORKSHEET: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet";
pub const REL_TYPE_SHARED_STRINGS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings";
/// 🏅️ ISO/IEC 29500-1 Strict's officeDocument relationship TYPE for the package-root -> workbook
/// pointer (Strict's Annex replaces every `schemas.openxmlformats.org` relationship-type URI with
/// a `purl.oclc.org/ooxml` equivalent, not just the content markup namespaces -- ticket
/// 26/08/11/ARTIFACT-STANDARD-SUBSETS-REAL-VOCABULARIES W3's `🔒️strict` subset). Recognized here
/// (decode/sniff, additively, alongside the Transitional URI above) so a genuinely Strict-shaped
/// package can be decoded at all -- without this, `decode_xlsx` would reject every real Strict
/// document with `MissingWorkbookRelationship` before the `🔒️strict` subset analyzer ever ran.
pub const REL_TYPE_OFFICE_DOCUMENT_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument";
/// 🏅️ Strict's `sharedStrings` relationship TYPE, same rationale as above -- without recognizing
/// it, any Strict document using shared strings would hard-fail decode with an out-of-range
/// shared-string index (the shared-strings part would never be found).
pub const REL_TYPE_SHARED_STRINGS_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/sharedStrings";
/// 🏅️ Strict's `worksheet` relationship TYPE — the workbook-owned pointer that gives a part its worksheet role in a Strict
/// package, same rationale as the two Strict relationship types above.
pub const REL_TYPE_WORKSHEET_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/worksheet";

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn attr(name: &str, value: &str) -> semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr {
    semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr { name: name.into(), value: value.into() }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn attr_val<'a>(attrs: &'a [semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr], name: &str) -> Option<&'a str> {
    attrs.iter().find(|a| a.name == name).map(|a| a.value.as_str())
}

/// 🧭️ Extends an inherited namespace scope with declarations authored on one XML element.
pub fn namespace_scope(parent: &[(String, String)], node: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode) -> Vec<(String, String)> {
    let mut scope = parent.to_vec();
    let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { attrs, .. } = node else { return scope };
    for attribute in attrs {
        let prefix = if attribute.name == "xmlns" { Some("") } else { attribute.name.strip_prefix("xmlns:") };
        if let Some(prefix) = prefix {
            if let Some(binding) = scope.iter_mut().find(|(bound, _)| bound == prefix) {
                binding.1.clone_from(&attribute.value);
            } else {
                scope.push((prefix.into(), attribute.value.clone()));
            }
        }
    }
    scope
}

/// 🪢 Borrows the inherited namespace scope when the element declares no bindings.
pub fn namespace_scope_for<'a>(parent: &'a [(String, String)], node: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode) -> std::borrow::Cow<'a, [(String, String)]> {
    if let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { attrs, .. } = node {
        if attrs.iter().any(|attribute| attribute.name == "xmlns" || attribute.name.starts_with("xmlns:")) {
            return std::borrow::Cow::Owned(namespace_scope(parent, node));
        }
    }
    std::borrow::Cow::Borrowed(parent)
}

/// 🧭️ Resolves an element qualified name; the default namespace applies to unprefixed elements.
pub fn expanded_element_name(name: &str, scope: &[(String, String)]) -> Result<(String, String), String> {
    borrowed_element_name(name, scope).map(|(namespace, local)| (namespace.into(), local.into()))
}

fn borrowed_element_name<'n, 's>(name: &'n str, scope: &'s [(String, String)]) -> Result<(&'s str, &'n str), String> {
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));
    let namespace = if prefix.is_empty() {
        scope.iter().rev().find(|(bound, _)| bound.is_empty()).map_or("", |(_, value)| value.as_str())
    } else {
        scope.iter().rev().find(|(bound, _)| bound == prefix).map(|(_, value)| value.as_str()).ok_or_else(|| format!("unbound XML namespace prefix in element {name}"))?
    };
    Ok((namespace, local))
}

/// 🧭️ Resolves an attribute qualified name; the default namespace never applies to attributes.
pub fn expanded_attribute_name(name: &str, scope: &[(String, String)]) -> Result<(String, String), String> {
    borrowed_attribute_name(name, scope).map(|(namespace, local)| (namespace.into(), local.into()))
}

fn borrowed_attribute_name<'n, 's>(name: &'n str, scope: &'s [(String, String)]) -> Result<(&'s str, &'n str), String> {
    let Some((prefix, local)) = name.split_once(':') else { return Ok(("", name)) };
    let namespace =
        if prefix == "xml" { "http://www.w3.org/XML/1998/namespace" } else if prefix == "xmlns" { "http://www.w3.org/2000/xmlns/" } else { scope.iter().rev().find(|(bound, _)| bound == prefix).map(|(_, value)| value.as_str()).ok_or_else(|| format!("unbound XML namespace prefix in attribute {name}"))? };
    Ok((namespace, local))
}

/// 🧭️ Matches an element by exact namespace URI and local name.
pub fn element_matches(node: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, scope: &[(String, String)], namespaces: &[&str], local: &str) -> Result<bool, String> {
    let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { name, .. } = node else { return Ok(false) };
    let (namespace, name) = borrowed_element_name(name, scope)?;
    Ok(name == local && namespaces.contains(&namespace))
}

/// 🧮️ Finds the physical attribute by exact namespace URI and local name.
pub fn attribute_index(node: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, scope: &[(String, String)], namespaces: &[&str], local: &str) -> Result<Option<usize>, String> {
    let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { attrs, .. } = node else { return Ok(None) };
    for (index, attribute) in attrs.iter().enumerate() {
        let (namespace, name) = borrowed_attribute_name(&attribute.name, scope)?;
        if name == local && namespaces.contains(&namespace) {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

/// 🧭️ Reads an attribute by exact namespace URI and local name.
pub fn attribute_value<'a>(node: &'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode, scope: &[(String, String)], namespaces: &[&str], local: &str) -> Result<Option<&'a str>, String> {
    let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { attrs, .. } = node else { return Ok(None) };
    Ok(attribute_index(node, scope, namespaces, local)?.map(|index| attrs[index].value.as_str()))
}

/// 🔒️ Reads workbook structural protection using the workbook namespace and XML boolean lexical forms.
pub fn workbook_structure_locked(root: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode) -> Result<bool, String> {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    let XmlNode::Element { name, children, .. } = root else { return Err("workbook root is not an element".into()) };
    let scope = namespace_scope(&[], root);
    let (namespace, local) = expanded_element_name(name, &scope)?;
    if local != "workbook" || ![SML_NS, SML_NS_STRICT].contains(&namespace.as_str()) { return Err("invalid workbook root".into()); }
    let mut locked = None;
    for child in children {
        let child_scope = namespace_scope_for(&scope, child);
        if !element_matches(child, &child_scope, &[namespace.as_str()], "workbookProtection")? { continue; }
        if locked.is_some() { return Err("duplicate workbook protection".into()); }
        locked = Some(match attribute_value(child, &child_scope, &[""], "lockStructure")?.map(|value| value.trim_matches([' ', '\t', '\r', '\n'])) {
            None | Some("false" | "0") => false,
            Some("true" | "1") => true,
            Some(_) => return Err("invalid workbook structural protection boolean".into()),
        });
    }
    Ok(locked.unwrap_or(false))
}

/// 🔒️ Reads the worksheet's cell-protection switch from its SpreadsheetML namespace.
pub fn worksheet_cells_protected(root: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode) -> Result<bool, String> {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    let XmlNode::Element { name, children, .. } = root else { return Err("worksheet root is not an element".into()) };
    let scope = namespace_scope(&[], root);
    let (namespace, local) = expanded_element_name(name, &scope)?;
    if local != "worksheet" || ![SML_NS, SML_NS_STRICT].contains(&namespace.as_str()) { return Err("invalid worksheet root".into()); }
    let mut protected = None;
    for child in children {
        let child_scope = namespace_scope_for(&scope, child);
        if !element_matches(child, &child_scope, &[namespace.as_str()], "sheetProtection")? { continue; }
        if protected.is_some() { return Err("duplicate worksheet protection".into()); }
        protected = Some(match attribute_value(child, &child_scope, &[""], "sheet")?.map(|value| value.trim_matches([' ', '\t', '\r', '\n'])) {
            None | Some("false" | "0") => false,
            Some("true" | "1") => true,
            Some(_) => return Err("invalid worksheet protection boolean".into()),
        });
    }
    Ok(protected.unwrap_or(false))
}

/// 🔗️ The namespaces a workbook part binds where it uses them: the namespace of its root element, the distinct namespace URIs of every prefixed `id` attribute (the relationship ids such as `<sheet r:id>`), and its unprefixed `conformance` attribute.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkbookNamespaces {
    pub main: String,
    pub relationship_ids: Vec<String>,
    pub conformance: Option<String>,
}

/// 🧭️ Resolves the prefixes of a workbook root through the namespace bindings in scope at each element that uses them, so a prefix declared on a descendant (`<sheet xmlns:r=…>`) binds exactly like one declared on the root; an undeclared prefix is refused.
pub fn workbook_namespaces(root: &semio_s_artifact_stdio_xml::schema::snapshot::XmlNode) -> Result<WorkbookNamespaces, String> {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    let XmlNode::Element { name, attrs, .. } = root else { return Err("workbook root is not an element".into()) };
    let root_scope = namespace_scope(&[], root);
    let (main, _) = expanded_element_name(name, &root_scope)?;
    let mut relationship_ids = Vec::new();
    let mut pending = vec![(root, root_scope)];
    while let Some((node, scope)) = pending.pop() {
        let XmlNode::Element { attrs, children, .. } = node else { continue };
        for attribute in attrs.iter().filter(|attribute| attribute.name.contains(':') && !attribute.name.starts_with("xmlns:")) {
            let (namespace, local) = expanded_attribute_name(&attribute.name, &scope)?;
            if local == "id" && !relationship_ids.contains(&namespace) {
                relationship_ids.push(namespace);
            }
        }
        for child in children.iter().rev() {
            pending.push((child, namespace_scope(&scope, child)));
        }
    }
    let conformance = attrs.iter().find(|attribute| attribute.name == "conformance").map(|attribute| attribute.value.clone());
    Ok(WorkbookNamespaces { main, relationship_ids, conformance })
}
//#endregion 🔖️Constants

//#region 🔖️ColumnLetters
/// 🔤️ 0-indexed column number -> spreadsheet column letters (`0 -> "A"`, `25 -> "Z"`, `26 -> "AA"`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn column_letter(index: u32) -> String {
    column_letter_in(index, &mut [0; 7]).to_owned()
}

fn column_letter_in(mut index: u32, letters: &mut [u8; 7]) -> &str {
    let mut next = letters.len();
    loop {
        next -= 1;
        letters[next] = b'A' + (index % 26) as u8;
        if index < 26 { break; }
        index = index / 26 - 1;
    }
    std::str::from_utf8(&letters[next..]).expect("ASCII column")
}

/// 🔤️ Inverse of `column_letter`: spreadsheet column letters -> 0-indexed column number
/// (`"A" -> 0`, `"Z" -> 25`, `"AA" -> 26`). `None` on empty or non-alphabetic input.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn column_index(letters: &str) -> Option<u32> {
    if letters.is_empty() || !letters.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut idx: u32 = 0;
    for c in letters.chars() {
        idx = idx.checked_mul(26)?.checked_add(c.to_ascii_uppercase() as u32 - 'A' as u32 + 1)?;
    }
    Some(idx - 1)
}

/// 🔤️ Splits an A1-style cell reference (`"B2"`) into its column-letter prefix (`"B"`) — only the
/// column part is needed by the decoder, since row is already known from the enclosing `<row r>`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn column_letters_of(reference: &str) -> &str {
    reference.trim_end_matches(|c: char| c.is_ascii_digit())
}
//#endregion 🔖️ColumnLetters

pub const XLSX_MAX_ROW: u32 = 1_048_576;
pub const XLSX_MAX_COLUMN: u32 = 16_383;

/// 🧭️ Specifies which sheetData coordinate is carried forward between siblings.
#[derive(Clone, Copy)]
pub enum WorksheetAxis {
    Rows,
    Columns(u32),
}

impl WorksheetAxis {
    /// 📍️ Interprets an explicit reference or the next position on this axis.
    pub fn coordinate(self, reference: Option<&str>, previous: Option<u32>) -> Result<u32, String> {
        let Some(reference) = reference else {
            let first = u32::from(matches!(self, Self::Rows));
            let position = match previous {
                Some(position) => position.checked_add(1).ok_or("SpreadsheetML coordinate overflow")?,
                None => first,
            };
            return self.validate(position);
        };
        let mut cursor = WorksheetCoordinateCursor::default();
        while !cursor.advance(self, reference, usize::MAX).1 {}
        cursor.position(self, reference)
    }

    /// 📍️ Checks the next implicit coordinate without allocating a diagnostic.
    pub fn implicit_static(self, previous: Option<u32>) -> Result<u32, &'static str> {
        let first = u32::from(matches!(self, Self::Rows));
        let position = match previous { Some(value) => value.checked_add(1).ok_or("SpreadsheetML coordinate overflow")?, None => first };
        self.validate_static(position)
    }

    fn validate_static(self, position: u32) -> Result<u32, &'static str> {
        let (first, maximum) = match self { Self::Rows => (1, XLSX_MAX_ROW), Self::Columns(_) => (0, XLSX_MAX_COLUMN) };
        if !(first..=maximum).contains(&position) { return Err("SpreadsheetML coordinate out of range"); }
        Ok(position)
    }

    fn validate(self, position: u32) -> Result<u32, String> {
        let (first, maximum) = match self { Self::Rows => (1, XLSX_MAX_ROW), Self::Columns(_) => (0, XLSX_MAX_COLUMN) };
        self.validate_static(position).map_err(|_| format!("SpreadsheetML coordinate {position} is outside {first}..={maximum}"))
    }
}

/// 🔢️ Retains byte positions while parsing a worksheet's explicit row or cell reference.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetCoordinateCursor {
    offset: usize,
    column: u32,
    row: u32,
    digits: bool,
    row_overflow: bool,
    invalid_reference: bool,
}

impl WorksheetCoordinateCursor {
    /// ⏭️ Inspects at most the granted bytes of the same axis and reference.
    pub fn advance(&mut self, axis: WorksheetAxis, reference: &str, grant: usize) -> (usize, bool) {
        let start = self.offset;
        let end = start + grant.min(reference.len() - start);
        for &byte in &reference.as_bytes()[start..end] {
            if self.invalid_reference { break; }
            self.offset += 1;
            match axis {
                WorksheetAxis::Rows if self.offset == 1 && byte == b'+' => {},
                WorksheetAxis::Columns(_) if !self.digits && byte.is_ascii_alphabetic() => {
                    let digit = u32::from(byte.to_ascii_uppercase() - b'A' + 1);
                    match self.column.checked_mul(26).and_then(|value| value.checked_add(digit)) {
                        Some(value) => self.column = value,
                        None => self.invalid_reference = true,
                    }
                }
                _ if byte.is_ascii_digit() && (matches!(axis, WorksheetAxis::Rows) || self.column != 0) => {
                    self.digits = true;
                    if let Some(value) = self.row.checked_mul(10).and_then(|value| value.checked_add(u32::from(byte - b'0'))) {
                        self.row = value;
                    } else { self.row_overflow = true; }
                }
                _ => self.invalid_reference = true,
            }
        }
        (self.offset - start, self.offset == reference.len() || self.invalid_reference)
    }

    /// 📍️ Returns the checked position with an allocation-free diagnostic category.
    pub fn position_static(&self, axis: WorksheetAxis, reference: &str) -> Result<u32, &'static str> {
        if self.offset != reference.len() && !self.invalid_reference { return Err("worksheet coordinate parse incomplete"); }
        let invalid_row = !self.digits || self.row_overflow;
        let position = match axis {
            WorksheetAxis::Rows if invalid_row || self.invalid_reference => return Err("invalid SpreadsheetML row reference"),
            WorksheetAxis::Rows => self.row,
            WorksheetAxis::Columns(_) if self.column == 0 || self.invalid_reference => return Err("invalid SpreadsheetML cell reference"),
            WorksheetAxis::Columns(row) if invalid_row || self.row != row => return Err("SpreadsheetML cell does not belong to row"),
            WorksheetAxis::Columns(_) => self.column - 1,
        };
        axis.validate_static(position)
    }

    /// 📍️ Returns the checked position or the worksheet diagnostic after parsing completes.
    pub fn position(&self, axis: WorksheetAxis, reference: &str) -> Result<u32, String> {
        self.position_static(axis, reference).map_err(|reason| match reason {
            "invalid SpreadsheetML row reference" => format!("invalid SpreadsheetML row reference {reference:?}"),
            "invalid SpreadsheetML cell reference" => format!("invalid SpreadsheetML cell reference {reference:?}"),
            "SpreadsheetML cell does not belong to row" => match axis { WorksheetAxis::Columns(row) => format!("SpreadsheetML cell {reference:?} does not belong to row {row}"), _ => reason.into() },
            "SpreadsheetML coordinate out of range" => {
                let position = match axis { WorksheetAxis::Rows => self.row, WorksheetAxis::Columns(_) => self.column - 1 };
                let (first, maximum) = match axis { WorksheetAxis::Rows => (1, XLSX_MAX_ROW), WorksheetAxis::Columns(_) => (0, XLSX_MAX_COLUMN) };
                format!("SpreadsheetML coordinate {position} is outside {first}..={maximum}")
            }
            _ => reason.into(),
        })
    }
}

/// 🧩️ Carries the logical coordinate together with the unchanged XML child index and scope.
pub struct PositionedWorksheetChild<'a, 'scope> {
    pub index: usize,
    pub node: &'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode,
    pub scope: std::borrow::Cow<'scope, [(String, String)]>,
    pub position: u32,
    pub explicit: bool,
}

/// 📍️ Advances a worksheet axis to the given physical child and leaves the successor available.
pub fn worksheet_child_at<'a, 'scope>(
    children: &mut impl Iterator<Item = Result<PositionedWorksheetChild<'a, 'scope>, String>>,
    index: usize,
) -> Result<PositionedWorksheetChild<'a, 'scope>, String> {
    for child in children {
        let child = child?;
        if child.index == index {
            return Ok(child);
        }
        if child.index > index {
            break;
        }
    }
    Err("XLSX cell address does not name a worksheet coordinate".into())
}

/// 🧮️ Resolves row or cell coordinates in document order. Only matching SpreadsheetML elements advance the axis.
/// See [Microsoft's optional cell reference semantics](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/2fd4e47f-0965-4c60-95bd-cff980b6c325).
pub fn positioned_worksheet_children<'a: 'scope, 'scope>(
    children: &'a [semio_s_artifact_stdio_xml::schema::snapshot::XmlNode],
    parent_scope: &'scope [(String, String)],
    namespace: &'scope str,
    axis: WorksheetAxis,
) -> impl Iterator<Item = Result<PositionedWorksheetChild<'a, 'scope>, String>> + 'scope {
    positioned_worksheet_children_from(children, parent_scope, namespace, axis, (0, None))
}

fn positioned_worksheet_children_from<'a: 'scope, 'scope>(
    children: &'a [semio_s_artifact_stdio_xml::schema::snapshot::XmlNode],
    parent_scope: &'scope [(String, String)],
    namespace: &'scope str,
    axis: WorksheetAxis,
    (start, mut previous): (usize, Option<u32>),
) -> impl Iterator<Item = Result<PositionedWorksheetChild<'a, 'scope>, String>> + 'scope {
    let local = match axis { WorksheetAxis::Rows => "row", WorksheetAxis::Columns(_) => "c" };
    children.iter().enumerate().skip(start).filter_map(move |(index, node)| {
        let scope = namespace_scope_for(parent_scope, node);
        match element_matches(node, &scope, &[namespace], local) {
            Ok(false) => return None,
            Err(error) => return Some(Err(error)),
            Ok(true) => {}
        }
        Some((|| {
            let reference = attribute_value(node, &scope, &[""], "r")?;
            let position = axis.coordinate(reference, previous)?;
            let child = PositionedWorksheetChild { index, node, scope, position, explicit: reference.is_some() };
            previous = Some(position);
            Ok(child)
        })())
    })
}


/// 🧭️ Positions every row and visits cells only in selected rows; callers validate excluded rows separately.
pub fn visit_worksheet_cells<'a, E>(
    root: &'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode,
    error: impl Fn(String) -> E,
    mut include_row: impl FnMut(u32) -> bool,
    visit: impl for<'scope> FnMut([usize; 3], u32, PositionedWorksheetChild<'a, 'scope>, &str) -> Result<(), E>,
) -> Result<bool, E> {
    visit_worksheet_cells_from(root, error, (0, None), |_, row| std::ops::ControlFlow::Continue(include_row(row)), visit)
}

/// ⏩️ Resumes at a validated physical row checkpoint and lets the visitor stop at its logical window boundary.
pub fn visit_worksheet_cells_from<'a, E>(
    root: &'a semio_s_artifact_stdio_xml::schema::snapshot::XmlNode,
    error: impl Fn(String) -> E,
    start: (usize, Option<u32>),
    mut include_row: impl FnMut(usize, u32) -> std::ops::ControlFlow<(), bool>,
    mut visit: impl for<'scope> FnMut([usize; 3], u32, PositionedWorksheetChild<'a, 'scope>, &str) -> Result<(), E>,
) -> Result<bool, E> {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    use std::ops::ControlFlow;
    let root_scope = namespace_scope(&[], root);
    let XmlNode::Element { name, children, .. } = root else { return Err(error("worksheet root is not an element".into())) };
    let (namespace, _) = expanded_element_name(name, &root_scope).map_err(&error)?;
    for (sheet_data_index, child) in children.iter().enumerate() {
        let scope = namespace_scope_for(&root_scope, child);
        if !element_matches(child, &scope, &[namespace.as_str()], "sheetData").map_err(&error)? { continue; }
        let XmlNode::Element { children: rows, .. } = child else { unreachable!() };
        for row in positioned_worksheet_children_from(rows, &scope, &namespace, WorksheetAxis::Rows, start) {
            let row = row.map_err(&error)?;
            match include_row(row.index, row.position) {
                ControlFlow::Break(()) => break,
                ControlFlow::Continue(false) => continue,
                ControlFlow::Continue(true) => {}
            }
            let XmlNode::Element { children: row_children, .. } = row.node else { unreachable!() };
            for cell in positioned_worksheet_children(row_children, &row.scope, &namespace, WorksheetAxis::Columns(row.position)) {
                let cell = cell.map_err(&error)?;
                visit([sheet_data_index, row.index, cell.index], row.position, cell, &namespace)?;
            }
        }
        return Ok(true);
    }
    Ok(false)
}

#[path = "🧮️array-anchor/🦀️.rs"]
pub mod array_anchor;
#[path = "array-anchor-lexemes.rs"]
pub mod array_anchor_lexemes;
#[path = "array-anchor-backing.rs"]
pub mod array_anchor_backing;
#[path = "array-anchor-funding.rs"]
pub mod array_anchor_funding;
#[path = "array-anchor-input.rs"]
pub mod array_anchor_input;
