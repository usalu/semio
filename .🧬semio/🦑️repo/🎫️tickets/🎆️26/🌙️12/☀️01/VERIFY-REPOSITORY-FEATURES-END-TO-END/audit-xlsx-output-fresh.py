"""🧪 Exercise actual worksheet-output capacity and first-allocation methods."""
from pathlib import Path
import subprocess,tempfile
p=Path(__file__).resolve().parent
path=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🧭️worksheet-output/🦀️.rs')
s=path.read_text();start=s.index('    pub fn pending_capacity_bytes(');end=s.index('    /// 💿️ Supplies output capacity',start);methods=s[start:end]
head=r"""
#![allow(dead_code)]
#[derive(Default)]struct WorksheetAddressOutput{part_path:String,node_path:Vec<usize>,namespace_uri:String,local_name:String,revision:String,phase:u8}
impl WorksheetAddressOutput{
"""
law=r"""
}
fn main(){
 let mut output=WorksheetAddressOutput::default();assert_eq!(output.fresh_capacity_demand(0),None);
 for (phase,count,bytes) in [(0,7,7),(1,1,std::mem::size_of::<usize>()),(2,8,8),(3,9,9),(4,16,16)]{
  output.phase=phase;assert_eq!(output.pending_capacity_bytes(count),bytes);assert_eq!(output.fresh_capacity_demand(count),Some(bytes));output.try_reserve_path(count).unwrap();assert_eq!(output.pending_capacity_bytes(count),0);assert_eq!(output.fresh_capacity_demand(count),None);
 }
 let mut output=WorksheetAddressOutput::default();output.phase=1;assert_eq!(output.fresh_capacity_demand(usize::MAX),None);output.phase=5;assert_eq!(output.fresh_capacity_demand(1),None);
 println!("actual output fresh capacity: all five fields, existing backing, zero and overflow passed");
}
"""
gen=p/'🗑️generated';gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='fresh-output-',dir=gen) as temp:
 src=Path(temp)/'law.rs';exe=Path(temp)/'law';src.write_text(head+methods+law)
 subprocess.run(['rustc','--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
 subprocess.run([str(exe)],check=True,timeout=10)
