"""🧪 Exercise actual staged commit against shaped native pending and Post routing."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
root=Path.cwd();ticket=Path(__file__).parent
rust=runpy.run_path(str(ticket/"audit-xlsx-central-native-close.py"))["rust"]
rust=rust[:rust.rfind('use standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};')]
rust=rust.replace('pub fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{Some((RetirementDemand{copy_bytes:8},1))}', 'pub fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{if self.pending{None}else{Some((RetirementDemand{copy_bytes:8},1))}}')
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️central-owner/native-commit.rs"
rust+='#[path="'+str(source)+'"] mod native_commit;\n'
rust+=r"""
use standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};
fn main(){let (diff,original,mut post)=(XlsxDiff,XlsxSnapshot,post_fixture::PostFixture(XlsxSnapshot));let mut owner=RetainedDiffOwner{calls:vec![],loan:true,pending:true,ack_calls:0,types:PhantomData};let mut bank=source_bank::Bank;let mut native=native_decoding::NativeDecodeControl(PhantomData);let mut commit=native_commit::NativeCommit::default();for _ in 0..3{commit.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),&mut post,4096).unwrap();}assert!(commit.ready);assert_eq!(owner.calls,[(false,true),(true,true)]);owner.pending=false;assert!(commit.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),&mut post,4096).is_err());println!("actual staged commit: original loan recovery and tracked-Post routing passed");}
"""
with tempfile.TemporaryDirectory(prefix="central-native-commit-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(rust);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
