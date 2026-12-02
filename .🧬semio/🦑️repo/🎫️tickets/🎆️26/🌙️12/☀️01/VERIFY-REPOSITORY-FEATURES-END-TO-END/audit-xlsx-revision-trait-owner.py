"""🧪 Compile the live revision owner across the XML and inference crate boundary."""
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ticket = Path(__file__).resolve().parent
owner = next(Path("✏️s").glob("**/📕️xlsx/**/🗣️vocabulary/🧭️revision/🦀️.rs"))
xml_shape = """
pub mod schema {
    pub mod snapshot {
        pub struct XmlAttr { pub name: String, pub value: String }
        pub enum XmlNode {
            Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
            Text { text: String }, CData { text: String }, Comment { text: String },
            ProcessingInstruction { target: String, data: String },
        }
    }
    pub mod diff {
        use super::snapshot::XmlNode;
        pub type XmlPatchNode<'a> = &'a XmlNode;
        pub struct XmlPatchView<'a>(pub &'a XmlNode);
        impl<'a> XmlPatchView<'a> {
            pub fn root(&self) -> XmlPatchNode<'a> { self.0 }
            pub fn header(&self, node: XmlPatchNode<'a>) -> (&XmlNode, Option<usize>) {
                (node, match node { XmlNode::Element { children, .. } => Some(children.len()), _ => None })
            }
            pub fn child(&self, node: XmlPatchNode<'a>, index: usize) -> Option<XmlPatchNode<'a>> {
                match node { XmlNode::Element { children, .. } => children.get(index), _ => None }
            }
        }
    }
}
"""
consumer = """
use revision_owner::{RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus};
use semio_s_artifact_stdio_xml::schema::{diff::XmlPatchView, snapshot::XmlNode};
fn main() {
    let source = XmlNode::Element { name: "worksheet".into(), attrs: vec![], children: vec![
        XmlNode::Text { text: "value".into() },
    ]};
    let mut frames = [RevisionTreeFrame::default(); 2];
    let mut materialized = RevisionHashStream::default();
    let mut projected = RevisionHashStream::default();
    assert_eq!(RevisionAddressCursor::default().advance(&mut materialized, &source, &[0], &mut frames, usize::MAX).unwrap().1, RevisionTreeStatus::Complete);
    assert_eq!(RevisionAddressCursor::default().advance_in(&mut projected, &XmlPatchView(&source), &[0], &mut frames, usize::MAX).unwrap().1, RevisionTreeStatus::Complete);
    assert_eq!(materialized, projected);
}
"""
rustc = shutil.which("rustc")
with tempfile.TemporaryDirectory(prefix="revision-owner-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "xml.rs"
    source.write_text(xml_shape, encoding="utf-8")
    main = work / "consumer.rs"
    main.write_text(consumer, encoding="utf-8")
    xml = work / "libsemio_s_artifact_stdio_xml.rlib"
    revision = work / "librevision_owner.rlib"
    binary = work / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc, "--edition=2024", "--crate-type=rlib", "--crate-name=semio_s_artifact_stdio_xml", str(source), "-o", str(xml)], check=True)
    subprocess.run([rustc, "--edition=2024", "--crate-type=rlib", "--crate-name=revision_owner", str(owner), "--extern", f"semio_s_artifact_stdio_xml={xml}", "-o", str(revision)], check=True)
    subprocess.run([rustc, "--edition=2024", str(main), "--extern", f"revision_owner={revision}", "--extern", f"semio_s_artifact_stdio_xml={xml}", "-L", str(work), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual revision owner passed a separate-crate sparse XML consumer.")
