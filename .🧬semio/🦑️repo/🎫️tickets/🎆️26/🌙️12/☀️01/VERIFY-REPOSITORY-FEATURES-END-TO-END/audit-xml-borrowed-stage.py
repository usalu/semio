"""🧪 Exercise actual borrowed XML staging with clone and refusal instrumentation."""

import runpy
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
old = runpy.run_path(str(ticket / 'audit-xml-boundary-apply.py'))
base = Path.cwd() / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema'
source = (base / '🔺️diff/🦀️.rs').read_text()
snapshot = (base / '📸️snapshot/🦀️.rs').read_text()
boundary = snapshot[snapshot.index('pub fn validate_xml_document_boundaries'):snapshot.index('\n#[path', snapshot.index('pub fn validate_xml_document_boundaries'))]
start = source.find('impl XmlDiff {\n    /// 🏗️')
stage = '' if start < 0 else source[start:source.index('\n}\n', start) + 2]
start = source.index('    fn apply(&self, unpublished: &mut XmlSnapshot,')
cold_apply = source[start:source.index('\n}\n', start)]
xlsx = (Path.cwd() / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs').read_text()
start = xlsx.find('    fn stage_from(&self, row: &XlsxXmlPart')
xlsx_stage = '' if start < 0 else xlsx[start:xlsx.index('\n    }', start) + 6]
check = r'''
fn main() {
 let base = XmlDocument { root: Some(XmlNode::Element { name: "old".into() }), ..Default::default() };
 let patch = XmlDiff { root: Some(XmlNodeDiff::Replace { node: Some(XmlNode::Element { name: "new".into() }) }), ..Default::default() };
 ROOT_CLONES.store(0, Relaxed);
 let next = patch.stage_document(&base, protocol::ApplyCapability).unwrap();
 assert_eq!(ROOT_CLONES.load(Relaxed), 1);
 assert_eq!(base.root, Some(XmlNode::Element { name: "old".into() }));
 assert_eq!(next.root, Some(XmlNode::Element { name: "new".into() }));
 ROOT_CLONES.store(0, Relaxed);
 let mut cold = XmlSnapshot { doc: base.clone() };
 patch.apply(&mut cold, protocol::ApplyCapability).unwrap();
 assert_eq!(ROOT_CLONES.load(Relaxed), 2);
 assert_eq!(cold.doc, next);
 let invalid = XmlDiff { root: Some(XmlNodeDiff::Invalid), prolog: Some(vec![XmlNode::Text { text: "bad".into() }]), ..Default::default() };
 ROOT_CLONES.store(0, Relaxed);
 assert_eq!(invalid.stage_document(&base, protocol::ApplyCapability).unwrap_err().code, "kind");
 assert_eq!(ROOT_CLONES.load(Relaxed), 0);
 let invalid_boundary = XmlDiff { root: Some(XmlNodeDiff::Replace { node: None }), doctype: Some(Some(XmlDoctype { prolog_position: 1 })), ..Default::default() };
 assert_eq!(invalid_boundary.stage_document(&base, protocol::ApplyCapability).unwrap_err().code, "mutation.apply.invalid-document-boundary");
 assert_eq!(ROOT_CLONES.load(Relaxed), 0);
 let row = XlsxXmlPart { path: "xl/worksheets/sheet1.xml".into(), content_type: "application/xml".into(), document: base };
 let patch = XlsxXmlPartDiff { document: Some(patch), content_type: None };
 ROOT_CLONES.store(0, Relaxed);
 let staged = patch.stage_from(&row, protocol::ApplyCapability).unwrap().unwrap();
 assert_eq!(ROOT_CLONES.load(Relaxed), 1);
 assert_eq!(row.document.root, Some(XmlNode::Element { name: "old".into() }));
 assert_eq!(staged.document.root, Some(XmlNode::Element { name: "new".into() }));
 println!("borrowed XML staging preserves source, root clones and refusal order");
}
'''
out = ticket / '🗑️generated/xml-borrowed-stage.rs'
xlsx_shim = '''
struct XlsxXmlPart { path: String, content_type: String, document: XmlDocument }
struct XlsxXmlPartDiff { content_type: Option<String>, document: Option<XmlDiff> }
trait RowPatch<R> { fn stage_from(&self, row: &R, capability: protocol::ApplyCapability) -> Result<Option<R>, MutationApplyError>; }
impl RowPatch<XlsxXmlPart> for XlsxXmlPartDiff {
''' + xlsx_stage + '\n}\n'
out.write_text(old['SHIMS'] + '\n' + boundary + '\n' + stage + '\nimpl XmlDiff {\n' + cold_apply + '\n}\n' + xlsx_shim + '\n' + check)
binary = out.with_suffix('')
subprocess.run(['rustc', '--edition=2021', '-A', 'warnings', str(out), '-o', str(binary)], check=True)
subprocess.run([str(binary)], check=True)
