"""🧪 Exercise actual upper SetCell inverse row constructor with owned fields."""
from pathlib import Path
import subprocess,shutil,tempfile
root=Path.cwd();ticket=Path(__file__).parent
p=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/✍️set-cell/🦀️.rs"
s=p.read_text();start=s.index('unsafe impl semio_s_artifact_stdio_xlsx_base_retained_inverse::ReplacementInverseRow');end=s.index('\n}',start)+2;implementation=s[start:end]
rust=r"""
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_inverse;
pub unsafe trait ReplacementInverseRow<V>:Sized{fn from_replacement_inverse(address:cell_address::XlsxCellAddress,value:V,original:XmlNode)->Self;}
mod cell_address{pub struct XlsxCellAddress{pub path:String}}
struct XmlNode{payload:String}
enum XlsxCellValue{Number(f64)}
struct SetCell{address:cell_address::XlsxCellAddress,value:XlsxCellValue,node:Option<XmlNode>}
enum XlsxMutation{SetCell(SetCell)}
SOURCE
fn main(){let address=cell_address::XlsxCellAddress{path:"sheet".into()};let pointer=address.path.as_ptr();let node=XmlNode{payload:"<c r='A1'><v>1</v></c>".into()};let node_ptr=node.payload.as_ptr();let XlsxMutation::SetCell(row)=<XlsxMutation as ReplacementInverseRow<XlsxCellValue>>::from_replacement_inverse(address,XlsxCellValue::Number(12.5),node);assert_eq!(row.address.path.as_ptr(),pointer);assert_eq!(row.node.unwrap().payload.as_ptr(),node_ptr);assert!(matches!(row.value,XlsxCellValue::Number(x) if x==12.5));println!("Actual SetCell inverse row moves original node, address and value without cloning");}
""".replace("SOURCE",implementation)
with tempfile.TemporaryDirectory(prefix="replacement-row-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(rust);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
