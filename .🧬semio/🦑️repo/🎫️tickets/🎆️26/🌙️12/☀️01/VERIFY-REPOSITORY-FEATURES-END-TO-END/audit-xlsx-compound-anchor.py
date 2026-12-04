"""🧪 Exercise actual compound anchor discovery against independent XML structure."""
from pathlib import Path
from xml.etree import ElementTree
import json
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'xlsx-compound-anchor-cases.json').read_text())
module = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/compound-anchor.rs').resolve()
base = module.with_name('authored-insertion.rs').read_text()
def extract(start, end):
    return base[base.index(start):base.index(end, base.index(start))]
common = extract('fn worksheet_delta', '/// 📏 Quotes the issued XML node') + extract('fn descend', 'fn changed')
header = r'''
#[derive(Clone, Debug)]
pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text }
#[derive(Clone, Debug)]
pub struct XmlAttr { name: String, value: String }
#[derive(Default)]
pub struct RetainedXmlDiff { prolog: Option<()>, epilog: Option<()>, declaration: Option<()>, doctype: Option<()>, root: Option<RetainedXmlNodeDiff> }
pub enum RawNodeDiff { Element(ElementDiff), Replace }
#[derive(Default)]
pub struct ElementDiff { name: Option<String>, attributes: Option<()>, children: Option<RetainedXmlChildrenDiff> }
#[derive(Default)]
pub struct RetainedXmlChildrenDiff { added: Vec<Added>, removed: Vec<usize>, modified: Vec<Modified> }
pub struct Modified { index: usize, diff: RetainedXmlNodeDiff }
pub struct Added { index: usize, item: XmlNode }
#[derive(Debug)]
pub struct ValueError;
fn changed() -> ValueError { ValueError }

extern crate self as semio_framework_value;
#[derive(Clone, Copy, Default)]
pub struct RetirementDemand { copy_bytes: usize, depth: usize }
#[derive(Clone, Copy, Default)]
pub struct RetainedCloneProgress { copied_items: usize, copied_bytes: usize }
pub struct RetainedWorkOutcome<T> { result: Result<T, ValueError>, work: u128 }
pub struct RetainedAllocationEffect<'a> { issuer: u64, copy: usize, remaining: u64, work: u128, phantom: std::marker::PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {
    fn performed_work(&self) -> u128 { self.work }
    fn remaining_work_units(&self) -> Result<u64, ValueError> { Ok(self.remaining) }
    fn grant(&self) -> usize { self.copy }
    fn performed(&mut self, amount: u64) -> Result<bool, ValueError> {
        if amount > self.remaining { return Ok(false); }
        self.remaining -= amount;
        self.work += u128::from(amount);
        Ok(true)
    }
}
pub mod retained_clone {
    use super::*;
    pub type OriginalSourceTurnIssuerIdentity = u64;
    pub struct RetainedCloneRef<'a, T> { value: &'a T, issuer: u64 }
    impl<T> Copy for RetainedCloneRef<'_, T> {}
    impl<T> Clone for RetainedCloneRef<'_, T> { fn clone(&self) -> Self { *self } }
    impl<'a, T> RetainedCloneRef<'a, T> {
        pub fn new(value: &'a T, issuer: u64) -> Self { Self { value, issuer } }
        pub fn get(self) -> &'a T { self.value }
        pub fn project<U, F>(self, _: usize, project: F) -> RetainedCloneRef<'a, U>
        where F: for<'source> FnOnce(&'source T) -> &'source U {
            RetainedCloneRef { issuer: self.issuer, value: project(self.value) }
        }
        pub fn projection_work_demand(work: u64) -> Result<u64, ValueError> { Ok(work + 4) }
        pub fn issuer(self) -> u64 { self.issuer }
    }
    pub fn retained_clone_grant_admits(grant: usize, demand: RetirementDemand) -> bool { grant >= demand.copy_bytes }
}
use retained_clone::RetainedCloneRef;
type RetainedXmlNodeDiff = XmlNodeDiff;
type XmlNodeDiff = RawNodeDiff;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IndexedEditKind { Added, Removed }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorksheetChildrenTarget { Row { part: usize, sheet_data: usize, row: usize } }
pub struct BoundWorksheetEdit<'original, 'authored> {
    parent: RetainedCloneRef<'original, XmlNode>,
    node: RetainedCloneRef<'authored, XmlNode>,
    kind: IndexedEditKind,
    target: WorksheetChildrenTarget,
    index: usize,
    issuer: u64,
    progress: RetainedCloneProgress,
}
pub struct WorksheetPartBinding { part: usize, modification: usize, issuer: u64 }
pub trait WorksheetPartStorage { fn worksheet_root(&self, part: usize) -> Option<&XmlNode>; }
pub trait WorksheetPatchStorage { fn worksheet_modification_document(&self, modification: usize) -> Option<&RetainedXmlDiff>; }
impl WorksheetPartStorage for XmlNode {
    fn worksheet_root(&self, part: usize) -> Option<&XmlNode> { (part == 0).then_some(self) }
}
impl WorksheetPatchStorage for RetainedXmlDiff {
    fn worksheet_modification_document(&self, modification: usize) -> Option<&Self> { (modification == 0).then_some(self) }
}
impl WorksheetPartBinding {
    fn authorizes_sources<S, D>(&self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>, effect: &RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        Ok(snapshot.issuer() == 7 && diff.issuer() == 8 && effect.issuer == self.issuer)
    }
}
fn part_changed() -> ValueError { ValueError }
fn effect(issuer: u64, copy: usize, remaining: u64) -> RetainedAllocationEffect<'static> {
    RetainedAllocationEffect { issuer, copy, remaining, work: 0, phantom: std::marker::PhantomData }
}
'''
law = r'''
use compound::{discover_successor_anchor, CompoundWorksheetCellAction};
fn node(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
fn descend_to(delta: RetainedXmlChildrenDiff) -> RetainedXmlNodeDiff {
    RetainedXmlNodeDiff::Element(ElementDiff { children: Some(delta), ..Default::default() })
}
fn check(root: XmlNode, insert: bool, operation: usize, successor: usize, extra: bool, expected: bool) {
    let patch = RetainedXmlNodeDiff::Element(ElementDiff { attributes: Some(()), ..Default::default() });
    let mut row = RetainedXmlChildrenDiff { modified: vec![Modified { index: successor, diff: patch }], ..Default::default() };
    if insert { row.added.push(Added { index: operation, item: node("c", &[("r", "A1")], vec![]) }); } else { row.removed.push(operation); }
    if extra { row.modified.push(Modified { index: successor + 1, diff: RetainedXmlNodeDiff::Replace }); }
    let sheet = RetainedXmlChildrenDiff { modified: vec![Modified { index: 0, diff: descend_to(row) }], ..Default::default() };
    let worksheet = RetainedXmlChildrenDiff { modified: vec![Modified { index: 0, diff: descend_to(sheet) }], ..Default::default() };
    let document = RetainedXmlDiff { root: Some(descend_to(worksheet)), ..Default::default() };
    let actual = discover_successor_anchor(&root, &document);
    if expected {
        let bound = actual.unwrap();
        assert_eq!((bound.sheet_data, bound.row, bound.successor), (0, 0, successor));
        let (_, _, rows) = worksheet_delta(Some(&root), &document).unwrap();
        let (_, delta, cells) = descend(worksheet_delta(Some(&root), &document).unwrap().1, rows).unwrap();
        assert!(std::ptr::eq(bound.original_successor, &cells[successor]));
        assert!(std::ptr::eq(bound.authored_anchor, &delta.modified[0].diff));
        match bound.action {
            CompoundWorksheetCellAction::Insert { index, node } => {
                assert!(insert);
                assert_eq!(operation, index);
                assert!(std::ptr::eq(node, &delta.added[0].item));
            }
            CompoundWorksheetCellAction::Remove { index, node } => {
                assert!(!insert);
                assert_eq!(operation, index);
                assert!(std::ptr::eq(node, &cells[operation]));
            }
        }
    } else { assert!(actual.is_err()); }

    let binding = WorksheetPartBinding { part: 0, modification: 0, issuer: 9 };
    let snapshot = RetainedCloneRef::new(&root, 7);
    let diff = RetainedCloneRef::new(&document, 8);
    let work = WorksheetPartBinding::compound_anchor_work::<XmlNode, RetainedXmlDiff>().unwrap();
    let demand = WorksheetPartBinding::compound_anchor_demand().copy_bytes;
    let mut denied = effect(9, demand, work - 1);
    assert!(binding.project_compound_anchor(snapshot, diff, &mut denied).result.unwrap().is_none());
    assert_eq!(denied.work, 0);
    let mut foreign = effect(10, demand, work);
    assert!(binding.project_compound_anchor(snapshot, diff, &mut foreign).result.is_err());
    assert_eq!(foreign.work, 1);
    let mut paid = effect(9, demand, work);
    let outcome = binding.project_compound_anchor(snapshot, diff, &mut paid);
    assert_eq!(outcome.work, u128::from(work));
    if expected {
        let (actual, progress) = outcome.result.unwrap().unwrap();
        assert_eq!((actual.sheet_data_index, actual.row_index, actual.successor_index, actual.structural_index), (0, 0, successor, operation));
        assert_eq!(progress.copied_bytes, demand);
        let structural = actual.structural_sources();
        assert_eq!(structural.target, WorksheetChildrenTarget::Row { part: 0, sheet_data: 0, row: 0 });
        assert_eq!(structural.index, operation);
        assert_eq!(structural.kind, if insert { IndexedEditKind::Added } else { IndexedEditKind::Removed });
        let original = discover_successor_anchor(&root, &document).unwrap();
        assert!(std::ptr::eq(actual.successor.get(), original.original_successor));
        assert!(std::ptr::eq(actual.anchor.get(), original.authored_anchor));
        match (actual.structural, original.action) {
            (compound::BoundCompoundWorksheetCell::Insert(ref_added), CompoundWorksheetCellAction::Insert { node, .. }) => assert!(std::ptr::eq(ref_added.get(), node)),
            (compound::BoundCompoundWorksheetCell::Remove(ref_removed), CompoundWorksheetCellAction::Remove { node, .. }) => assert!(std::ptr::eq(ref_removed.get(), node)),
            _ => panic!("compound source route changed"),
        }
    } else {
        assert!(outcome.result.is_err());
    }
}
fn main() { CASES }
'''
def string(value):
    return json.dumps(value, ensure_ascii=False)

def node(element):
    attrs = ','.join(f'({string(key)},{string(value)})' for key,value in element.attrib.items())
    children = ','.join(node(child) for child in element)
    return f'node({string(element.tag)}, &[{attrs}], vec![{children}])'

def case(row):
    tree = ElementTree.fromstring(row['xml'])
    parent = tree.find('sheetData/row')
    index, successor = row['operation'], row['successor']
    insert = row['insert']
    legal = not row.get('extra') and successor < len(parent)
    legal = legal and ((index <= len(parent) and index <= successor) if insert else index < successor)
    assert legal == bool(row['expected'])
    original = node(tree)
    if legal:
        target = parent[successor]
        if insert:
            del target.attrib['r']
            parent.insert(index, ElementTree.fromstring('<c r="A1"/>'))
        else:
            target.attrib['r'] = row['attribute']
            parent.remove(parent[index])
        assert ElementTree.tostring(parent) == ElementTree.tostring(ElementTree.fromstring(row['expected']))
    flags = ','.join(str(flag).lower() for flag in [row.get('extra', False), legal])
    return f'check({original}, {str(insert).lower()}, {index}, {successor}, {flags});'

with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as temporary:
    directory = Path(temporary)
    source = directory / 'law.rs'
    modules = f'\n#[path = "{module}"] mod compound;\n'
    source.write_text(header + common + modules + law.replace('CASES', '\n'.join(map(case, fixture))))
    subprocess.run([shutil.which('rustc'), '--edition=2021', str(source), '-o', str(directory / 'law')], check=True, timeout=30)
    subprocess.run([str(directory / 'law')], check=True, timeout=10)
print(f'{len(fixture)} compound worksheet cases matched ElementTree with exact original and authored row identities')
