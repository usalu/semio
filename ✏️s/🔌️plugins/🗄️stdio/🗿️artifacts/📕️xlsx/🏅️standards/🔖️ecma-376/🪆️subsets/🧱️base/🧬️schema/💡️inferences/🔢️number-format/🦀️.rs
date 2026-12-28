//! 🔢 Workbook-local SpreadsheetML number format projection and supported presentation.
use semio_ui_locale::Locale;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{xlsx_visible_cells, xlsx_worksheet_address};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{element_matches,expanded_element_name,namespace_scope,namespace_scope_for,SML_NS,SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{resolve_relationship_target,OpcTargetMode};
use std::collections::{BTreeMap, BTreeSet};

#[path = "display.rs"]
mod display;
pub use display::format_standard_number;
#[path = "🎨️inherited-style/🦀️.rs"]
pub mod inherited_style;
#[path = "cell-protection.rs"]
mod cell_protection;
pub use cell_protection::first_locked_worksheet_cell;
#[path = "cell-value.rs"]
mod cell_value;
pub use cell_value::{parse_xlsx_cell_value,render_xlsx_cell_presentation,render_xlsx_cell_value,xlsx_canonical_cell_text};

/// 📅 The date epoch declared by the workbook.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum XlsxDateSystem { Calendar1900, Calendar1904 }

/// 🔢 A cell's resolved style and authored or built-in number format.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct XlsxCellNumberFormat {
    pub style_index:usize,pub format_id:u32,pub format_code:Option<String>,pub base_style_index:Option<usize>,pub apply_number_format:Option<bool>,pub date_system:Option<XlsxDateSystem>,
}

/// 📚 Parsed workbook styles, resolved once for the current visible window.
pub struct XlsxNumberFormats { formats:Vec<XlsxCellNumberFormat> }
impl XlsxNumberFormats {
    /// 📍 Returns a format only for an existing workbook-local style index.
    pub fn get(&self, index: usize) -> Result<&XlsxCellNumberFormat, String> {
        self.formats.binary_search_by_key(&index, |format| format.style_index)
            .map(|position| &self.formats[position])
            .map_err(|_| format!("number format style index {index} is absent"))
    }
}

fn attribute<'a>(node:&'a XmlNode,name:&str)->Result<Option<&'a str>,String>{
    let XmlNode::Element{attrs,..}=node else{return Err("number format element missing".into())};
    let mut found=attrs.iter().filter(|attribute|attribute.name==name);let first=found.next().map(|attribute|attribute.value.as_str());
    if found.next().is_some(){return Err(format!("duplicate number format attribute {name}"))}Ok(first)
}
fn child_elements<'a>(parent:&'a XmlNode,scope:&[(String,String)],namespace:&str,name:&str)->Result<Vec<&'a XmlNode>,String>{
    let XmlNode::Element{children,..}=parent else{return Err("number format parent is not an element".into())};let mut result=Vec::new();
    for child in children {
        if element_matches(child, &namespace_scope_for(scope, child), &[namespace], name)? {
            result.push(child);
        }
    }
    Ok(result)
}
fn unique_child<'a>(parent:&'a XmlNode,scope:&[(String,String)],namespace:&str,name:&str)->Result<Option<&'a XmlNode>,String>{let mut children=child_elements(parent,scope,namespace,name)?;if children.len()>1{return Err(format!("duplicate {name} element"))}Ok(children.pop())}
fn unsigned<T:std::str::FromStr>(node:&XmlNode,name:&str)->Result<Option<T>,String>{attribute(node,name)?.map(|value|value.parse().map_err(|_|format!("invalid {name}"))).transpose()}
fn boolean(node:&XmlNode,name:&str)->Result<Option<bool>,String>{match attribute(node,name)?.map(|value|value.trim_matches([' ', '\t', '\r', '\n'])){None=>Ok(None),Some("0"|"false")=>Ok(Some(false)),Some("1"|"true")=>Ok(Some(true)),Some(_)=>Err(format!("invalid {name}"))}}
fn built_in(id:u32)->Option<&'static str>{match id{0=>Some("General"),1=>Some("0"),2=>Some("0.00"),3=>Some("#,##0"),4=>Some("#,##0.00"),9=>Some("0%"),10=>Some("0.00%"),12=>Some("# ?/?"),13=>Some("# ??/??"),14=>Some("mm-dd-yy"),15=>Some("d-mmm-yy"),16=>Some("d-mmm"),17=>Some("mmm-yy"),18=>Some("h:mm AM/PM"),19=>Some("h:mm:ss AM/PM"),20=>Some("h:mm"),21=>Some("h:mm:ss"),22=>Some("m/d/yy h:mm"),45=>Some("mm:ss"),46=>Some("[h]:mm:ss"),47=>Some("mmss.0"),_=>None}}
fn document_root<'a>(snapshot:&'a XlsxSnapshot,path:&str)->Result<&'a XmlNode,String>{snapshot.xml_part(path).and_then(|part|part.document.root.as_ref()).ok_or_else(||format!("missing XML part {path}"))}
fn document_scope(root:&XmlNode,expected:&str)->Result<(Vec<(String,String)>,String),String>{
    let scope=namespace_scope(&[],root);let XmlNode::Element{name,..}=root else{return Err(format!("missing {expected} root"))};let (namespace,local)=expanded_element_name(name,&scope)?;
    if local!=expected||![SML_NS,SML_NS_STRICT].contains(&namespace.as_str()){return Err(format!("invalid {expected} namespace"))}Ok((scope,namespace))
}
fn style_document<'a>(snapshot: &'a XlsxSnapshot, workbook: &str) -> Result<Option<&'a XmlNode>, String> {
    let mut relationships = snapshot.opc.relationships_for(workbook).iter().filter(|relation| matches!(
        relation.rel_type.as_str(),
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" | "http://purl.oclc.org/ooxml/officeDocument/relationships/styles"
    ));
    let Some(relationship) = relationships.next() else { return Ok(None); };
    if relationships.next().is_some() || relationship.target_mode != OpcTargetMode::Internal {
        return Err("invalid workbook styles relationship".into());
    }
    let path = resolve_relationship_target(workbook, &relationship.target);
    document_root(snapshot, &path).map(Some)
}

/// 📚 Resolves the styles relationship and all indexed cell formats without changing the snapshot.
pub fn prepare_number_formats(snapshot: &XlsxSnapshot) -> Result<XlsxNumberFormats, String> {
    prepare_number_formats_matching(snapshot, |_| true)
}

/// 🪟 Validates workbook styles and resolves only the requested cell formats.
pub fn prepare_number_formats_for(snapshot: &XlsxSnapshot, indices: impl IntoIterator<Item = usize>) -> Result<XlsxNumberFormats, String> {
    let requested: BTreeSet<_> = indices.into_iter().collect();
    prepare_number_formats_matching(snapshot, |index| requested.contains(&index))
}

fn prepare_number_formats_matching(snapshot: &XlsxSnapshot, includes: impl Fn(usize) -> bool) -> Result<XlsxNumberFormats, String> {
    let workbook=snapshot.workbook_part_path().ok_or_else(||"missing workbook relationship".to_string())?;let root=document_root(snapshot,&workbook)?;document_scope(root,"workbook")?;let date_system=semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_date_1904(snapshot).map_err(|error|format!("{error:?}"))?.map(|flag|if flag{XlsxDateSystem::Calendar1904}else{XlsxDateSystem::Calendar1900});
    let Some(root) = style_document(snapshot, &workbook)? else {
        let formats = includes(0).then(|| XlsxCellNumberFormat {
            style_index: 0, format_id: 0, format_code: Some("General".into()),
            base_style_index: None, apply_number_format: None, date_system,
        }).into_iter().collect();
        return Ok(XlsxNumberFormats { formats });
    };
    let (scope, namespace) = document_scope(root, "styleSheet")?;
    let mut custom=BTreeMap::<u32, &str>::new();
    if let Some(formats)=unique_child(root,&scope,&namespace,"numFmts")?{let inner=namespace_scope(&scope,formats);for format in child_elements(formats,&inner,&namespace,"numFmt")?{let id=unsigned::<u32>(format,"numFmtId")?.ok_or("number format id missing")?;let code=attribute(format,"formatCode")?.ok_or("number format code missing")?;if custom.insert(id,code).is_some(){return Err("duplicate number format id".into())}}}
    let mut base=Vec::new();
    if let Some(styles)=unique_child(root,&scope,&namespace,"cellStyleXfs")?{let inner=namespace_scope(&scope,styles);for style in child_elements(styles,&inner,&namespace,"xf")?{base.push(unsigned::<u32>(style,"numFmtId")?.unwrap_or(0));}}
    let Some(styles)=unique_child(root,&scope,&namespace,"cellXfs")? else{return Err("cellXfs is missing".into())};let inner=namespace_scope(&scope,styles);let mut formats=Vec::new();
    let styles = child_elements(styles, &inner, &namespace, "xf")?;
    if styles.is_empty() { return Err("cellXfs has no formats".into()); }
    for (style_index, style) in styles.into_iter().enumerate() {
        let parent=unsigned::<usize>(style,"xfId")?;let inherited=parent.map(|index|base.get(index).copied().ok_or_else(||format!("base style index {index} is absent"))).transpose()?;
        let apply=boolean(style,"applyNumberFormat")?;let own=unsigned::<u32>(style,"numFmtId")?;
        let id=if apply==Some(false){inherited.or(own).unwrap_or(0)}else{own.or(inherited).unwrap_or(0)};
        if includes(style_index) {
            let code = custom.get(&id).copied().or_else(|| built_in(id)).map(str::to_owned);
            formats.push(XlsxCellNumberFormat { style_index, format_id: id, format_code: code, base_style_index: parent, apply_number_format: apply, date_system });
        }
    }
    Ok(XlsxNumberFormats { formats })
}

/// 📍 Projects the selected existing cell's format without modifying the source document.
pub fn project_cell_number_format(snapshot: &XlsxSnapshot, sheet: &str, row: u32, column: u32) -> Result<Option<XlsxCellNumberFormat>, String> {
    let row_start = row.checked_sub(1).ok_or("worksheet row must be one-based")? as usize;
    let column_start = usize::try_from(column).map_err(|_| "column overflow")?;
    let column_end = column_start.checked_add(1).ok_or("column overflow")?;
    let worksheet = xlsx_worksheet_address(snapshot, sheet)?;
    let cells = xlsx_visible_cells(snapshot, &worksheet, row_start..row_start + 1, column_start..column_end)?;
    let Some(cell) = cells.get(&(row, column)) else { return Ok(None); };
    let root = document_root(snapshot, &worksheet.part_path)?;
    let columns = inherited_style::columns(root, column_start..column_end);
    let index = inherited_style::cell(root, cell.node_path, column, &columns)?;
    Ok(Some(prepare_number_formats_for(snapshot, [index])?.get(index)?.clone()))
}
