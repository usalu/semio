"""🧪 Verify real Store cell proof replay retains the paid projection identity."""
from pathlib import Path
import runpy,subprocess,tempfile,shutil,sys
ticket=Path(__file__).parent
sys.path.insert(0,str(ticket/"🗑️generated/openpyxl"))
prior=runpy.run_path(str(ticket/"audit-xlsx-store-cell-source.py"))
s=prior["s"]
needle="  let mut paid=effect(Cursor::root_demand().copy_bytes,Cursor::root_work().unwrap());"
addition="""  let again=cursor.reborrow_node(source,address).unwrap();
  assert_eq!(node.reference_identity(),again.reference_identity());
  assert!(cursor.reborrow_node(source,alien).is_err());
  let paid_root=cursor.project_root(source,address,effect(usize::MAX,20).grant(),20).result.unwrap().unwrap().0;
  let root_again=cursor.reborrow_root(source,address).unwrap();assert_eq!(paid_root.reference_identity(),root_again.reference_identity());
  assert!(cursor.reborrow_root(source,alien).is_err());
"""
assert needle in s
s=s.replace(needle,addition+needle)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(s)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=60)
 subprocess.run([str(p.with_suffix(""))],check=True,timeout=30)
print("Actual Store cell reborrow matches paid projection and rejects foreign address")
