# Actual row input and decision cancellation with shaped original references and allocation effects.
from pathlib import Path
import runpy,tempfile,shutil,subprocess
prior=runpy.run_path(str(Path(__file__).parent/"audit-xlsx-stage-cancel.py"));s=prior["s"]
s=s.replace("for cutoff in 0..100 {","for cutoff in 0..250 {")
s=s.replace('children:vec![row]};let root=', 'children:vec![]};let root=')
s=s.replace('WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7}', 'WorksheetChildInsertion::Row{sheet_data:0,row:0}},id:7}')
needle="drop(returned);drop(output);"
assert needle in s
s=s.replace(needle,r"""if let Some(row)=returned.row.as_mut(){
 if let Some(input)=row.input.as_mut() {for _ in 0..40 {let d=input.close_demand();let mut marker=None;let mut denied=effect(&mut marker,false);let denied_step=input.close(&mut denied).unwrap();assert_eq!(denied_step.progress().copied_bytes,0);let mut marker=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},marker:&mut marker,work:1};if matches!(input.close(&mut e).unwrap(),RetainedCloneStep::Complete(_)){break}}}
 drop(row.row.take());
}
drop(returned);drop(output);""")
with tempfile.TemporaryDirectory(prefix="missing-row-cancel-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
print("Actual row input and decision survived 250 cancellation cuts")
