"""🧪 Exercise actual sparse cell replacement discovery against ElementTree."""
from pathlib import Path
from xml.etree import ElementTree
import json
import subprocess
import shutil
import tempfile

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'xlsx-replacement-shape-cases.json').read_text())
module = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/replacement-shape.rs').resolve()
base = module.with_name('authored-insertion.rs').read_text()

def source(start, end):
    return base[base.index(start):base.index(end, base.index(start))]

common = source('fn worksheet_delta', '/// 📏 Quotes the issued XML node') + source('fn descend', 'fn changed')
header = r'''
#[derive(Clone, Debug)]
pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { value: String } }
#[derive(Clone, Debug)]
pub struct XmlAttr { name: String, value: String }
#[derive(Default)]
pub struct RetainedXmlDiff { prolog: Option<()>, epilog: Option<()>, declaration: Option<()>, doctype: Option<()>, root: Option<RetainedXmlNodeDiff> }
pub enum RetainedXmlNodeDiff { Element(ElementDiff), Replace { node: Option<XmlNode> } }
#[derive(Default)]
pub struct ElementDiff { name: Option<String>, attributes: Option<()>, children: Option<RetainedXmlChildrenDiff> }
#[derive(Default)]
pub struct RetainedXmlChildrenDiff { added: Vec<Added>, removed: Vec<usize>, modified: Vec<Modified> }
pub struct Modified { index: usize, diff: RetainedXmlNodeDiff }
pub struct Added { index: usize, item: XmlNode }
#[derive(Debug)]
pub struct ValueError;
fn changed() -> ValueError { ValueError }
'''
law = r'''
use replacement::discover_cell_replacement;
fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
fn nest(delta: RetainedXmlChildrenDiff) -> RetainedXmlNodeDiff {
    RetainedXmlNodeDiff::Element(ElementDiff { children: Some(delta), ..Default::default() })
}
fn check(before: XmlNode, index: usize, replacement: Option<XmlNode>, added_index: Option<usize>, extra: bool, removed: bool, expected: bool) {
    let root = element("worksheet", &[], vec![element("sheetData", &[], vec![before])]);
    let mut row = RetainedXmlChildrenDiff::default();
    if let Some(added_index) = added_index {
        row.added.push(Added { index: added_index, item: replacement.expect("structural replacement payload") });
        row.removed.push(index);
    } else {
        row.modified.push(Modified { index, diff: RetainedXmlNodeDiff::Replace { node: replacement } });
    }
    if extra { row.modified.push(Modified { index: index + 1, diff: RetainedXmlNodeDiff::Replace { node: None } }); }
    if removed { row.removed.push(index); }
    let sheet = RetainedXmlChildrenDiff { modified: vec![Modified { index: 0, diff: nest(row) }], ..Default::default() };
    let worksheet = RetainedXmlChildrenDiff { modified: vec![Modified { index: 0, diff: nest(sheet) }], ..Default::default() };
    let document = RetainedXmlDiff { root: Some(nest(worksheet)), ..Default::default() };
    let actual = discover_cell_replacement(&root, &document);
    if expected {
        let found = actual.unwrap();
        assert_eq!((found.sheet_data, found.row, found.cell), (0, 0, index));
        let (_, sheet, rows) = worksheet_delta(Some(&root), &document).unwrap();
        let (_, row, cells) = descend(sheet, rows).unwrap();
        let replacement = if added_index.is_some() { &row.added[0].item } else {
            let RetainedXmlNodeDiff::Replace { node: Some(replacement) } = &row.modified[0].diff else { panic!() };
            replacement
        };
        assert!(std::ptr::eq(found.original, &cells[index]));
        assert!(std::ptr::eq(found.authored, replacement));
    } else { assert!(actual.is_err()); }
}
fn main() { CASES }
'''
def string(value):
    return json.dumps(value, ensure_ascii=False)

def node(element):
    attrs = ','.join(f'({string(key)},{string(value)})' for key,value in element.attrib.items())
    children = [node(child) for child in element]
    if element.text:
        children.insert(0, f'XmlNode::Text {{ value: {string(element.text)}.into() }}')
    return f'element({string(element.tag)}, &[{attrs}], vec![{",".join(children)}])'

def case(row):
    parent = ElementTree.fromstring(row['xml'])
    index = row['cell']
    original = node(parent)
    parsed = ElementTree.fromstring(row['replace']) if row['replace'] else None
    extra, removed = row.get('extra', False), row.get('removed', False)
    added_index = row.get('addedIndex')
    legal = not extra and not removed and index < len(parent) and parsed is not None and added_index in (None, index)
    assert legal == bool(row.get('expected'))
    if legal:
        parent[index] = parsed
        assert ElementTree.tostring(parent) == ElementTree.tostring(ElementTree.fromstring(row['expected']))
    value = f'Some({node(parsed)})' if parsed is not None else 'None'
    flags = ','.join(str(flag).lower() for flag in [extra, removed, legal])
    added = f'Some({added_index})' if added_index is not None else 'None'
    return f'check({original}, {index}, {value}, {added}, {flags});' 

with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as temporary:
    directory = Path(temporary)
    source = directory / 'law.rs'
    core = module.read_text().split('\nuse super::{BoundWorksheetEdit', 1)[0].replace('//!', '//', 1)
    modules = '\nmod replacement {\n' + core + '}\n' 
    source.write_text(header + common + modules + law.replace('CASES', '\n'.join(map(case, fixture))))
    subprocess.run([shutil.which('rustc'), '--edition=2021', '-Awarnings', str(source), '-o', str(directory / 'law')], check=True, timeout=30)
    subprocess.run([str(directory / 'law')], check=True, timeout=10)
print(f'{len(fixture)} worksheet replacement cases matched ElementTree with exact original and authored node identities')
