"""🧪 Exercise the actual retained attribute cursor against an independent ordered XML oracle."""
import ast
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from xml.etree import ElementTree

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'xlsx-anchor-attribute-cases.json').read_text())
existing = ast.parse((ticket / 'audit-xml-retained-added.py').read_text())
header = next(ast.literal_eval(n.value) for n in existing.body if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == 'header' for t in n.targets))
header = header.replace(
    '#[derive(Clone,Debug,PartialEq)]pub struct XmlNode{value:u32}',
    '''
    extern crate self as semio_s_artifact_stdio_xml;
    pub mod schema {
        pub mod diff { pub use crate::{XmlAttributesDiff, XmlNodeDiff}; }
        pub mod snapshot { pub use crate::{XmlAttr, XmlNode}; }
    }
    pub struct XmlAttr { name: String, value: String }
    pub enum XmlNode { Element { attrs: Vec<XmlAttr> }, Text }
    pub struct XmlElementDiff { name: Option<String>, attributes: Option<XmlAttributesDiff>, children: Option<()> }
    pub enum XmlNodeDiff { Element(XmlElementDiff), Text }
    pub struct XmlAttributesDiff { order: Vec<String>, added: Vec<XmlAttr>, removed: Vec<String>, modified: Vec<()> }
    ''',
)
frame = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/retained-attributes.rs').resolve()
law = r'''
use attributes::{RetainedXmlAttributeEdit as Cursor, RetainedXmlAttributeAction as Action};
fn check(attrs: &[(&str, &str)], set: Option<&str>, order: &[&str], expected: Option<usize>) {
    let source_node = XmlNode::Element { attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect() };
    let patch = XmlNodeDiff::Element(XmlElementDiff { name: None, children: None, attributes: Some(XmlAttributesDiff {
        added: set.map(|value| vec![XmlAttr { name: "r".into(), value: value.into() }]).unwrap_or_default(),
        removed: if set.is_none() { vec!["r".into()] } else { Vec::new() },
        modified: Vec::new(),
        order: order.iter().map(|value| (*value).into()).collect(),
    }) });
    let base = RetainedCloneRef { value: &source_node, identity: (7, 0, 0, 0) };
    let edit = RetainedCloneRef { value: &patch, identity: (8, 0, 0, 0) };
    let mut output = None;
    let mut denied = effect(Cursor::birth_demand().copy_bytes, 0);
    assert!(Cursor::receive(base, edit, "r", &mut output, &mut denied).result.unwrap().is_none());
    assert_eq!(denied.work, 0);
    let mut paid = effect(Cursor::birth_demand().copy_bytes, 1);
    Cursor::receive(base, edit, "r", &mut output, &mut paid).result.unwrap().unwrap();
    let mut cursor = output.unwrap();
    let foreign = RetainedCloneRef { value: &patch, identity: (9, 0, 0, 0) };
    let mut paid = effect(Cursor::demand().copy_bytes, 64);
    assert!(cursor.step(base, foreign, &mut paid).result.is_err());
    let mut turns = 0;
    while !cursor.is_complete() {
        let mut denied = effect(Cursor::demand().copy_bytes, 0);
        assert!(cursor.step(base, edit, &mut denied).result.unwrap().is_none());
        assert_eq!(denied.work, 0);
        let mut paid = effect(Cursor::demand().copy_bytes, 1);
        assert!(cursor.step(base, edit, &mut paid).result.unwrap().is_some());
        assert_eq!(paid.work, 1);
        turns += 1;
        assert!(turns < 500);
    }
    let expected_action = expected.map(|index| if set.is_some() { Action::Append(index) } else { Action::Remove(index) });
    assert_eq!(cursor.action(), expected_action);
    if let Some(Action::Append(_)) = expected_action {
        let attr_work = Cursor::appended_attribute_work().unwrap();
        let attr_demand = Cursor::appended_attribute_demand().copy_bytes;
        let mut denied = effect(attr_demand, attr_work - 1);
        assert!(cursor.appended_attribute(edit, &mut denied).result.unwrap().is_none());
        let mut paid = effect(attr_demand, attr_work);
        assert!(cursor.appended_attribute(foreign, &mut paid).result.is_err());
        let mut paid = effect(attr_demand, attr_work);
        let (both, _) = cursor.appended_attribute(edit, &mut paid).result.unwrap().unwrap();
        assert_eq!((both.get().name.as_str(), both.get().value.as_str()), ("r", set.unwrap()));
        assert_eq!(paid.work, u128::from(attr_work));
    }
    let mut output = Some(cursor);
    let mut denied = effect(Cursor::birth_demand().copy_bytes, 0);
    assert!(Cursor::retire(&mut output, &mut denied).result.unwrap().is_none());
    assert!(output.is_some());
    let mut paid = effect(Cursor::birth_demand().copy_bytes, 1);
    Cursor::retire(&mut output, &mut paid).result.unwrap().unwrap();
    assert!(output.is_none());
}
fn main() {
    CASES
}
'''
def string(value):
    return json.dumps(value, ensure_ascii=False)

def case(row):
    attrs = list(ElementTree.fromstring(row['xml']).attrib.items())
    candidate = ElementTree.fromstring(row['xml'])
    previous = list(candidate.attrib)
    value = row['set']
    index = None
    if value is None and 'r' in candidate.attrib:
        index = previous.index('r')
        del candidate.attrib['r']
    if value is not None and 'r' not in candidate.attrib:
        index = len(previous)
        candidate.attrib['r'] = value
    accepted = index is not None and list(candidate.attrib) == row['order']
    assert accepted == row['valid']
    if accepted:
        assert list(candidate.attrib.items()) == list(ElementTree.fromstring(row['post']).attrib.items())
    pairs = ','.join(f'({string(key)},{string(attr_value)})' for key, attr_value in attrs)
    set_arg = 'None' if value is None else 'Some(' + string(value) + ')'
    expected = f'Some({index})' if accepted else 'None'
    return f'check(&[{pairs}], {set_arg}, &[{",".join(map(string, row["order"]))}], {expected});'

with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as temporary:
    directory = Path(temporary)
    source = directory / 'law.rs'
    source.write_text(header + '\n#[path = "' + str(frame) + '"] mod attributes;\n' + law.replace('CASES', '\n'.join(map(case, fixture))))
    subprocess.run([shutil.which('rustc'), '--edition=2021', str(source), '-o', str(directory / 'law')], check=True, timeout=30)
    subprocess.run([str(directory / 'law')], check=True, timeout=10)
print(f'{len(fixture)} ordered XML attribute cases matched ElementTree with paid denial and source-mismatch checks')
