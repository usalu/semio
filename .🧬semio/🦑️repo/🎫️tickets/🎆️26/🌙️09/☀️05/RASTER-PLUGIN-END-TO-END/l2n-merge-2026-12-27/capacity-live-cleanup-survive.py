import sys,os,re,json
B=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/"
def sub(p,old,new,count=1):
    s=open(B+p).read(); assert s.count(old)==count,(p,old[:80],s.count(old)); open(B+p,'w').write(s.replace(old,new))
T="📦️instances/🔁️cleanup-turns/🦀️.rs"
start="    if let RuntimeMaintenanceStatus::Fault(cause)=RuntimeMaintenanceStatus::from_repr(cell.maintenance_status.load(Ordering::SeqCst)){"
s=open(B+T).read()
i=s.index(start); j=s.index("\n",i)+1
s=s[:i]+'''    if let Some(cause)=runtime_live_cleanup_take_fault(&cell.maintenance_status,&cell.maintenance_prior_outcomes,&cell.maintenance_stalled_steps,&cell.maintenance_stall_since_us){
        let fault=runtime_cleanup_fault_with_reading("live",cause,cell.id,cell.maintenance_fault_us.load(Ordering::SeqCst),&cell.stall_reading());
        semio_plugin_abi::pure::log("error",&fault.message);
    }
'''+s[j:]
anchor="fn plugin_step_live_cleanup_cell<PA:PluginApp+'static>"
s=s.replace(anchor,'''/// 🩹️ A fault of the live lane ends the cleanup job it names and nothing else: it is taken once, the lane's debts are cleared
/// and the next turn starts a fresh job, so the cleanup of one operation never ends the guest and its unsaved work.
#[doc(hidden)]
pub fn runtime_live_cleanup_take_fault(status:&AtomicU8,prior_outcomes:&AtomicU32,stalled_steps:&AtomicU32,stall_since_us:&AtomicU64)->Option<RuntimeCleanupFault>{
    let RuntimeMaintenanceStatus::Fault(cause)=RuntimeMaintenanceStatus::from_repr(status.load(Ordering::SeqCst))else{return None};
    prior_outcomes.store(0,Ordering::SeqCst);
    stalled_steps.store(0,Ordering::SeqCst);
    stall_since_us.store(0,Ordering::SeqCst);
    status.store(RuntimeMaintenanceStatus::Ready.repr(),Ordering::SeqCst);
    Some(cause)
}

'''+anchor,1)
s=s.rstrip("\n")+'''

#[cfg(test)]
#[path = "🧪️tests/🩹️live-fault/🦀️.rs"]
mod live_fault_laws;
'''
open(B+T,'w').write(s)
os.makedirs(B+"📦️instances/🔁️cleanup-turns/🧪️tests/🩹️live-fault",exist_ok=True)
open(B+"📦️instances/🔁️cleanup-turns/🧪️tests/🩹️live-fault/🦀️.rs","w").write('''//! 🧪️ A live cleanup fault is taken once and leaves a lane that works again.
use super::*;

#[test]
fn a_live_cleanup_fault_is_taken_once_and_leaves_a_ready_lane() {
    for cause in [RuntimeCleanupFault::PriorOutcome, RuntimeCleanupFault::ZeroProgress] {
        let status = AtomicU8::new(RuntimeMaintenanceStatus::Fault(cause).repr());
        let (prior, stalled, since) = (AtomicU32::new(RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT), AtomicU32::new(3), AtomicU64::new(9));
        assert_eq!(runtime_live_cleanup_take_fault(&status, &prior, &stalled, &since), Some(cause));
        assert_eq!(RuntimeMaintenanceStatus::from_repr(status.load(Ordering::SeqCst)), RuntimeMaintenanceStatus::Ready);
        assert_eq!((prior.load(Ordering::SeqCst), stalled.load(Ordering::SeqCst), since.load(Ordering::SeqCst)), (0, 0, 0));
        assert_eq!(runtime_live_cleanup_take_fault(&status, &prior, &stalled, &since), None);
        assert_eq!(runtime_live_prior_outcome_status(true, &prior, RuntimeMaintenanceStatus::Ready), RuntimeMaintenanceStatus::Ready);
    }
}
''')
c="📦️instances/📦️packages/🦀️rust/Cargo.toml"
sub(c,"semio-plugin-job = {",'semio-plugin-abi = { path = "../../../../../🚪️io/📦️packages/🦀️rust" }\nsemio-plugin-job = {')
L=sys.argv[1]+"/Cargo.lock"
t=open(L).read(); i=t.index('name = "semio-plugin-runtime-instances"'); j=t.index(']\n',i); block=t[i:j]
if ' "semio-plugin-abi",\n' not in block:
    lines=block.split('\n'); k=lines.index('dependencies = [')+1
    deps=sorted([l for l in lines[k:] if l.strip()]+[' "semio-plugin-abi",'],key=lambda l:l.strip().strip(',').strip('"'))
    open(L,'w').write(t[:i]+'\n'.join(lines[:k]+deps)+'\n'+t[j:])
