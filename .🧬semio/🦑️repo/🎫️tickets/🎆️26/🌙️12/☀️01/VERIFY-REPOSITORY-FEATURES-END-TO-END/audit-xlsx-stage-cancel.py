from pathlib import Path
import runpy, subprocess, shutil, tempfile
prior=runpy.run_path(str(Path(__file__).parent/"audit-xlsx-authored-decision.py"))
s=prior["s"]
s=s[:s.index("let mut output=None;")]
s=s.replace("fn main(){", "fn main(){for cutoff in 0..100 {")
s+=r"""
let mut output=None;
for _ in 0..cutoff {
 let mut marker=None;let mut e=effect(&mut marker,true);
 if matches!(decision.advance(&proof,root_ref,fields.address,fields.value,&mut output,&mut e).unwrap(),RetainedCloneStep::Complete(_)){break}
}
let mut returned=None;let mut marker=None;let mut e=effect(&mut marker,true);decision.take_state(&mut returned,&mut e).unwrap();let mut returned=returned.unwrap();
let mut stage_state=None;let mut marker=None;let mut e=effect(&mut marker,true);returned.stage.take_state(&mut stage_state,&mut e).unwrap();let mut state=stage_state.unwrap();
for _ in 0..100 {
 let Some(d)=state.close_non_node_demand().unwrap() else { break };
 let mut marker=None;let mut e=effect(&mut marker,false);let denied=state.close_non_node(&mut e).unwrap();assert_eq!(denied.progress().copied_bytes,0);
 let mut marker=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},marker:&mut marker,work:1};
 let receipt=state.close_non_node(&mut e).unwrap().progress();assert_eq!(receipt.copied_bytes,d.copy_bytes);assert_eq!(receipt.released_bytes,d.release_bytes);
}
assert!(state.close_non_node_demand().unwrap().is_none());
drop(state.node.take());drop(state);
drop(returned.inputs.node.take());
for _ in 0..10 {
 let Some(d)=returned.close_non_node_demand().unwrap() else { break };
 let mut marker=None;let mut e=effect(&mut marker,false);let denied=returned.close_non_node(&mut e).unwrap();assert_eq!(denied.progress().copied_bytes,0);
 let mut marker=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},marker:&mut marker,work:1};
 let receipt=returned.close_non_node(&mut e).unwrap().progress();assert_eq!(receipt.copied_bytes,d.copy_bytes);assert_eq!(receipt.released_bytes,d.release_bytes);
}
assert!(returned.close_non_node_demand().unwrap().is_none());
drop(returned);drop(output);
}println!("100 interruption points retired scalar stage with exact grants");}
"""
with tempfile.TemporaryDirectory(prefix="stage-cancel-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
