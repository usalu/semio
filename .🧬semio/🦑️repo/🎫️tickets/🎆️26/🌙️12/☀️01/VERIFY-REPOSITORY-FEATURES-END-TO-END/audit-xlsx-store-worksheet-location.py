"""🧪 Exercise paid worksheet source location with actual XLSX cursors and an XML oracle."""
import ast
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from xml.etree import ElementTree

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'xlsx-store-worksheet-location-cases.json').read_text())
module = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧳️retained-insert/🛡️worksheet-authority/source-location.rs').resolve()
base = module.parents[4]
inference = base / '🧬️schema/💡️inferences/🧭️cell-address/🦀️.rs'
vocabulary = base / '🧬️schema/🗣️vocabulary'
qualified_names = vocabulary / '🏷️qualified-names/🦀️.rs'
part_paths = vocabulary / '📦️part-path/🦀️.rs'
existing = ast.parse((ticket / 'audit-xml-retained-added.py').read_text())
header = next(ast.literal_eval(n.value) for n in existing.body if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == 'header' for t in n.targets))
header = header.replace(
    '#[derive(Clone,Debug,PartialEq)]pub struct XmlNode{value:u32}',
    '''
    extern crate self as semio_s_artifact_stdio_xml;
    pub mod schema { pub mod snapshot { pub use crate::XmlNode; } }
    #[derive(Clone, Debug)]
    pub struct XmlAttr { name: String, value: String }
    #[derive(Clone, Debug)]
    pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String }, CData { text: String }, Comment { text: String }, ProcessingInstruction { target: String, data: String } }
    pub struct XmlDocument { root: Option<XmlNode> }
    pub struct XmlPart { path: String, document: XmlDocument }
    pub struct XlsxSnapshot { xml_parts: Vec<XmlPart> }
    impl ValueError {
        fn with_retained_progress(self, _: RetainedCloneProgress) -> Self { self }
    }
    pub struct XlsxWorksheetAddress { part_path: String, local_name: String, namespace_uri: String, node_path: Vec<usize>, revision: String }
    ''',
)
source = inference.read_text()
revision_module = module.with_name('source-revision.rs')
revision_text = (vocabulary / '🧭️revision/🦀️.rs').read_text()
start = revision_text.rfind('#[derive', 0, revision_text.index('pub struct RevisionHashStream'))
revision_source = revision_text[start:]
part = source[source.index('/// 📦️ Incremental first-match XML part lookup'):source.index('/// 📚️ Resumable selection of the first SpreadsheetML')]
law = r'''
use location::StoreWorksheetLocation as Cursor;
fn node(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
fn check(path: &str, parts: &[&str], root: XmlNode, namespace: &str, index: usize, expected: Option<usize>, revision: &str, matches: bool) {
    let source = XlsxSnapshot { xml_parts: parts.iter().map(|path| XmlPart { path: (*path).into(), document: XmlDocument { root: Some(root.clone()) } }).collect() };
    let address = XlsxWorksheetAddress { part_path: path.into(), local_name: "sheetData".into(), namespace_uri: namespace.into(), node_path: vec![index], revision: revision.into() };
    let source = RetainedCloneRef { value: &source, identity: (7, 0, 0, 0) };
    let foreign = RetainedCloneRef { value: source.get(), identity: (9, 0, 0, 0) };
    let address = RetainedCloneRef { value: &address, identity: (8, 0, 0, 0) };
    let mut slot = None;
    let mut denied = effect(Cursor::birth_demand().copy_bytes, 0);
    assert!(Cursor::receive(source, address, &mut slot, &mut denied).result.unwrap().is_none());
    let mut paid = effect(Cursor::birth_demand().copy_bytes, 1);
    Cursor::receive(source, address, &mut slot, &mut paid).result.unwrap().unwrap();
    let mut cursor = slot.take().unwrap();
    let mut paid = effect(Cursor::advance_demand().copy_bytes, Cursor::ADVANCE_WORK);
    assert!(cursor.advance(foreign, address, &mut paid).result.is_err());
    let mut turns = 0;
    while !cursor.is_complete() {
        let mut denied = effect(Cursor::advance_demand().copy_bytes, Cursor::ADVANCE_WORK - 1);
        assert!(cursor.advance(source, address, &mut denied).result.unwrap().is_none());
        assert_eq!(denied.work, 0);
        let mut paid = effect(Cursor::advance_demand().copy_bytes, Cursor::ADVANCE_WORK);
        cursor.advance(source, address, &mut paid).result.unwrap().unwrap();
        assert_eq!(paid.work, u128::from(Cursor::ADVANCE_WORK));
        turns += 1;
        assert!(turns < 500);
    }
    let projected = cursor.project_root(source, address, effect(Cursor::root_demand().copy_bytes, 7).grant(), 7);
    if let Some(part_index) = expected {
        let (root, _) = projected.result.unwrap().unwrap();
        assert!(std::ptr::eq(root.get(), source.get().xml_parts[part_index].document.root.as_ref().unwrap()));
        assert_eq!(cursor.sheet_data_index(), Some(index));
        check_revision(&cursor, source, foreign, address, matches);
    } else {
        assert!(projected.result.is_err());
        assert_eq!(cursor.sheet_data_index(), None);
    }
    slot = Some(cursor);
    let mut paid = effect(Cursor::birth_demand().copy_bytes, 1);
    Cursor::retire(&mut slot, &mut paid).result.unwrap().unwrap();
    assert!(slot.is_none());
}
fn check_revision(location: &Cursor, source: RetainedCloneRef<'_, XlsxSnapshot>, foreign: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxWorksheetAddress>, expected: bool) {

    use source_revision::{StoreWorksheetRevision as Verify, StoreWorksheetRevisionScratch as Scratch, StoreWorksheetRevisionStep as Step};
    let mut revision = None;
    let mut paid = effect(Verify::birth_demand().copy_bytes, 1);
    Verify::receive(location, source, address, &mut revision, &mut paid).result.unwrap().unwrap();
    let mut verifier = revision.take().unwrap();
    let (mut frames, mut workbook_path, mut shared_path) = (Vec::new(), Vec::new(), Vec::new());
    let mut maximum = 3;
    let mut turns = 0;
    let mut paid = effect(Verify::advance_demand(maximum).unwrap().copy_bytes, 7);
    let scratch = Scratch { frames: &mut frames, workbook_path: &mut workbook_path, shared_string_path: &mut shared_path };
    assert!(verifier.advance(location, foreign, address, scratch, maximum, &mut paid).result.is_err());
    let scratch = Scratch { frames: &mut frames, workbook_path: &mut workbook_path, shared_string_path: &mut shared_path };
    let mut denied = effect(Verify::advance_demand(maximum).unwrap().copy_bytes - 1, (maximum + 2) as u64);
    assert!(matches!(verifier.advance(location, source, address, scratch, maximum, &mut denied).result.unwrap().step, Step::NeedGrant));
    assert_eq!(denied.work, 0);
    loop {
        let scratch = Scratch { frames: &mut frames, workbook_path: &mut workbook_path, shared_string_path: &mut shared_path };
        let mut denied = effect(Verify::advance_demand(maximum).unwrap().copy_bytes, 2);
        assert!(matches!(verifier.advance(location, source, address, scratch, maximum, &mut denied).result.unwrap().step, Step::NeedWork(3)));
        assert_eq!(denied.work, 0);
        let scratch = Scratch { frames: &mut frames, workbook_path: &mut workbook_path, shared_string_path: &mut shared_path };
        let mut paid = effect(Verify::advance_demand(maximum).unwrap().copy_bytes, (maximum + 2) as u64);
        let reply = verifier.advance(location, source, address, scratch, maximum, &mut paid).result.unwrap();
        assert!(reply.progress.copied_bytes <= Verify::advance_demand(maximum).unwrap().copy_bytes);
        assert!(reply.progress.copied_items > 0);
        match reply.step {
            Step::NeedWork(work) => maximum = maximum.max(work),
            Step::NeedGrant => panic!("funded revision turn rejected its quote"),
            Step::NeedFrames(count) => frames.resize(count, Default::default()),
            Step::NeedWorkbookPath(count) => workbook_path.resize(count, 0),
            Step::NeedSharedStringPath(count) => shared_path.resize(count, 0),
            Step::Complete(actual) => { assert_eq!(actual, expected); break; }
            Step::Progress => {}
        }
        assert!(paid.work <= (maximum + 2) as u128);
        turns += 1;
        assert!(turns < 5000);
    }
    revision = Some(verifier);
    let mut paid = effect(Verify::birth_demand().copy_bytes, 1);
    Verify::retire(&mut revision, &mut paid).result.unwrap().unwrap();
    assert!(revision.is_none());
}
fn main() {
    CASES
}
'''
def string(value):
    return json.dumps(value, ensure_ascii=False)

def original_node(element, root_prefix, default_uri=None):
    uri, _, local = element.tag.removeprefix('{').rpartition('}')
    qualified = f'{root_prefix}:{local}' if root_prefix else local
    attrs = list(element.attrib.items())
    if uri != default_uri:
        attrs.insert(0, (f'xmlns:{root_prefix}' if root_prefix else 'xmlns', uri))
    attr_text = ','.join(f'({string(key)},{string(value)})' for key, value in attrs)
    child_text = ','.join(original_node(child, root_prefix, uri) for child in element)
    return f'node({string(qualified)}, &[{attr_text}], vec![{child_text}])'

def case(row):
    root = ElementTree.fromstring(row['xml'])
    part = row['part']
    matches = [index for index, name in enumerate(row['names']) if name == part]
    namespace = '{' + row['namespace'] + '}'
    index = row['index']
    canonical = all(component not in ('', '.', '..') for component in part.split('/')) and '\\' not in part
    accepted = canonical and len(matches) == 1 and root.tag == namespace + 'worksheet' and len(root) > index and root[index].tag == namespace + 'sheetData'
    assert accepted == row['valid']
    expected = f'Some({matches[0]})' if accepted else 'None'
    revision = independent_revision(root, row['rawPrefix'], index) if accepted else 'invalid'
    suffix = ', true' if accepted else ', false'
    ordinary = f'check({string(part)}, &[{",".join(map(string, row["names"]))}], {original_node(root, row["rawPrefix"])}, {string(row["namespace"])}, {index}, {expected}, '
    if not accepted:
        return ordinary + string(revision) + suffix + ');'
    tampered = revision[:-1] + ('0' if revision[-1] != '0' else '1')
    return ordinary + string(revision) + suffix + ');' + ordinary + string(tampered) + ', false);'

def independent_revision(root, prefix, index, shared=False):
    def number(n):
        return n.to_bytes(8, 'little')
    def string_frame(value):
        data = value.encode()
        return number(len(data)) + data
    def header(node, default=None):
        uri, _, local = node.tag.removeprefix('{').rpartition('}')
        name = f'{prefix}:{local}' if prefix else local
        attrs = list(node.attrib.items())
        if uri != default:
            attrs.insert(0, (f'xmlns:{prefix}' if prefix else 'xmlns', uri))
        return uri, b'\0' + string_frame(name) + number(len(attrs)) + b''.join(string_frame(k) + string_frame(v) for k,v in attrs) + number(len(node))
    def tree(node, inherited):
        uri, data = header(node, inherited)
        return data + b''.join(tree(child, uri) for child in node)
    uri, data = header(root)
    stream = data + number(index) + b''.join(header(child, uri)[1] for child in root) + tree(root[index], uri)
    if shared:
        stream += b'shaped shared string suffix'
    state = 0xcbf29ce484222325
    for byte in stream:
        state = (state ^ byte) * 0x100000001b3 & 0xffffffffffffffff
    return f'{state:016x}'

def shared_case():
    root = ElementTree.fromstring('<worksheet xmlns="urn:sml"><sheetData t="s"><v/></sheetData></worksheet>')
    token = independent_revision(root, '', 0, True)
    node = original_node(root, '')
    return f'check("shared.xml", &["shared.xml"], {node}, "urn:sml", 0, Some(0), "{token}", true);' 

facades = '''
mod model {
    pub mod snapshot { pub use crate::XlsxSnapshot; }
    pub mod vocabulary {
        pub use crate::qualified::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};
        pub use crate::paths::CanonicalPartPathCursor;
        pub mod revision { pub use crate::{MaterializedRevisionView, RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus}; }
        pub const SML_NS: &str = "urn:sml";
        pub const SML_NS_STRICT: &str = "urn:strict";
    }
}
mod inference {
    pub mod cell_address {
        pub use crate::{WorksheetPartCursor, XlsxWorksheetAddress, XlsxSnapshot};

    use crate::{MaterializedRevisionView, RevisionHashStream, RevisionTreeFrame, XmlNode};
    #[derive(Default)]
    pub struct RevisionSharedStringIndexCursor;
    pub enum RevisionSharedStringIndexStatus { Progress, NeedAncestors(usize), Complete(Option<usize>) }
    impl RevisionSharedStringIndexCursor {
        pub fn advance_in<'a>(&mut self, _: &MaterializedRevisionView<'a>, _: &[usize], nodes: &mut [Option<&'a XmlNode>], _: usize) -> Result<(usize, RevisionSharedStringIndexStatus), &'static str> {
            let wants_shared = matches!(nodes[1], Some(XmlNode::Element { attrs, .. }) if attrs.iter().any(|a| a.name == "t" && a.value == "s"));
            Ok((1, RevisionSharedStringIndexStatus::Complete(wants_shared.then_some(0))))
        }
    }
    #[derive(Default)]
    pub struct RevisionSharedStringEntryCursor;
    pub enum RevisionSharedStringEntryStatus { Progress, NeedPathBytes(usize), NeedFrames(usize), NeedBudget(usize), Complete }
    pub struct RevisionSharedStringEntryStorage<'a> { pub path: &'a mut [u8], pub frames: &'a mut [RevisionTreeFrame] }
    impl RevisionSharedStringEntryCursor {
        pub fn advance(&mut self, _: &XlsxSnapshot, workbook: &[u8], id: usize, hash: &mut RevisionHashStream, storage: RevisionSharedStringEntryStorage<'_>, budget: usize) -> Result<(usize, RevisionSharedStringEntryStatus), &'static str> {
            assert_eq!(workbook, b"xl/workbook.xml");
            assert_eq!(id, 0);
            let suffix = b"shaped shared string suffix";
            if storage.path.len() < 12 { return Ok((0, RevisionSharedStringEntryStatus::NeedPathBytes(12))); }
            if budget < suffix.len() { return Ok((0, RevisionSharedStringEntryStatus::NeedBudget(suffix.len()))); }
            Ok((hash.advance(suffix, budget), RevisionSharedStringEntryStatus::Complete))
        }
    }
    pub mod worksheet_identity {
        use super::XlsxSnapshot;
        #[derive(Default)]
        pub struct WorksheetIdentityCursor;
        pub enum WorksheetIdentityStatus { Progress, NeedBudget(usize), NeedWorkbookBytes(usize), Complete, NeedFrames(usize) }
        impl WorksheetIdentityCursor {
            pub fn advance_workbook_path(&mut self, _: &XlsxSnapshot, path: &mut [u8], budget: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
                let name = b"xl/workbook.xml";
                if path.len() < name.len() { return Ok((0, WorksheetIdentityStatus::NeedWorkbookBytes(name.len()))); }
                if budget < name.len() { return Ok((0, WorksheetIdentityStatus::NeedBudget(name.len()))); }
                path[..name.len()].copy_from_slice(name);
                Ok((name.len(), WorksheetIdentityStatus::Complete))
            }
            pub fn workbook_path<'a>(&self, path: &'a [u8]) -> Option<&'a [u8]> {
                path.get(..b"xl/workbook.xml".len())
            }
        }
    }
    }
}
use inference as xlsx_inferences;
use model as xlsx_model;
use location::StoreWorksheetLocation;
'''
with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as temporary:
    directory = Path(temporary)
    source = directory / 'law.rs'
    modules = f'\n#[path = "{module}"] mod location;\n#[path = "{qualified_names}"] mod qualified;\n#[path = "{part_paths}"] mod paths;\n#[path = "{revision_module}"] mod source_revision;\n'
    source.write_text(header + facades + part + revision_source + modules + law.replace('CASES', '\n'.join(map(case, fixture)) + shared_case()))
    subprocess.run([shutil.which('rustc'), '--edition=2021', str(source), '-o', str(directory / 'law')], check=True, timeout=30)
    subprocess.run([str(directory / 'law')], check=True, timeout=10)
print(f'{len(fixture)} Store worksheet location cases, stale revisions and a shaped shared suffix matched independent XML framing, with paid denial, scratch requests and foreign-source rejection')
