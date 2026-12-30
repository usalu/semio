import sys,os,json,re
R=sys.argv[1]
B=R+"/🧰️framework/🛍️products/💻️os/🔨️modules/"
def sub(p,old,new,count=1):
    s=open(p).read(); assert s.count(old)==count,(p[-60:],old[:80],s.count(old)); open(p,'w').write(s.replace(old,new))

# root cause: a replay producer is a one-item owner and gets a one-item grant
H=B+"🏪️store/🔁️replay/🎮️operation/🦀️.rs"
sub(H,"""        self.last_work=0;
        if generation != self.context.generation""","""        self.last_work=0;
        let grant=grant.one_item();
        if generation != self.context.generation""")
O=B+"🏪️store/🎮️one-item/🦀️.rs"
sub(O,"""    pub fn permits_one(self) -> bool {""","""    /// ☝️ The same authority over at most one semantic unit: what a one-item preparation owner is lent, however many items the turn holds.
    pub fn one_item(self) -> Self {
        Self { maximum_items: self.maximum_items.min(1), ..self }
    }
    pub fn permits_one(self) -> bool {""")
s=open(O).read().rstrip("\n")
s+='''

#[cfg(test)]
mod one_item_laws {
    use super::*;

    #[test]
    fn a_turn_grant_of_many_items_lends_one_item_and_keeps_every_byte_authority() {
        let turn = ArtifactStoreOneItemGrant { maximum_items: 64, maximum_copy_bytes: 5, maximum_capacity_bytes: 7, maximum_release_bytes: 11, maximum_depth: 3 };
        assert_eq!(turn.one_item(), ArtifactStoreOneItemGrant { maximum_items: 1, ..turn });
        assert_eq!(ArtifactStoreOneItemGrant { maximum_items: 0, ..turn }.one_item().maximum_items, 0);
    }
}
'''
open(O,'w').write(s)

# bound: an owner failing three times is set aside once
P=B+"🔌️plugin/"
D=P+"🧵️instance/🏁️close-maintenance/"
L=D+"🪜️maintenance-ladder/🦀️.rs"
s=open(L).read()
s=s.replace("LAST_MAINTENANCE_STAGE.store(u64::MAX,std::sync::atomic::Ordering::Relaxed);let empty","LAST_MAINTENANCE_STAGE.store(u64::MAX,std::sync::atomic::Ordering::Relaxed);let strike_instance=self.tools.live_runtime_instance_id.unwrap_or_default();let empty",1)
old="let Some(unit)=self.shared().ladder_ref().maintenance_unit_at(position,cursor)else{if position!=0{cx.consume_fuel(1);}continue};\n"
assert s.count(old)==1
s=s.replace(old,old+"            let owner=(strike_instance,unit.trace());\n            if CLEANUP_STRIKES.with_borrow(|strikes|strikes.set_aside(owner)){cx.consume_fuel(1);continue}\n")
i=s.index("            let step=if matches!(unit,MaintenanceUnit::ToolOverlay)&&self.tools.original_tool_follow.is_some(){")
j=s.index("            trail(TrailEntry::Stepped(unit.trace(), step_letter(&step)));",i)
block=s[i:j]
block=block.replace("            let step=if","            let stepped=if",1)
assert block.count("self.ladder_ctx().maintenance_unit_step(unit,cx,loan)?\n")==2
block=block.replace("self.ladder_ctx().maintenance_unit_step(unit,cx,loan)?\n","self.ladder_ctx().maintenance_unit_step(unit,cx,loan)\n")
assert block.count("Ok((step,true))\n                })?\n")==1
block=block.replace("Ok((step,true))\n                })?\n","Ok((step,true))\n                })\n")
block+='''            let step=match stepped{
                Ok(step)=>{CLEANUP_STRIKES.with_borrow_mut(|strikes|strikes.cleaned(owner));step}
                Err(failure)=>{
                    if CLEANUP_STRIKES.with_borrow_mut(|strikes|strikes.struck(owner)){semio_plugin_abi::pure::log("error",&format!("cleanup owner {} of instance {} set aside after {OWNER_CLEANUP_STRIKES} faults, holding {} bytes: {failure:?}",owner.1,owner.0,demand.release_bytes));}
                    return Err(failure);
                }
            };
'''
s=s[:i]+block+s[j:]
s=s.rstrip("\n")+'''

#[path = "🥊️strikes/🦀️.rs"]
mod strikes;
use strikes::{CleanupStrikes, CLEANUP_STRIKES, OWNER_CLEANUP_STRIKES};
'''
open(L,'w').write(s)
os.makedirs(D+"🪜️maintenance-ladder/🥊️strikes/🧪️tests",exist_ok=True)
open(D+"🪜️maintenance-ladder/🥊️strikes/🦀️.rs","w").write('''//! 🥊️ The cleanup faults of each owner: the third one sets the owner aside, so no cleanup is retried for ever.

/// 🔢️ Consecutive faults one owner's cleanup may raise before it is set aside.
pub const OWNER_CLEANUP_STRIKES: u8 = 3;

/// 🪦️ Faults per owner, named by instance and unit.
pub struct CleanupStrikes(Vec<((u32, u64), u8)>);

thread_local! {
    pub static CLEANUP_STRIKES: std::cell::RefCell<CleanupStrikes> = const { std::cell::RefCell::new(CleanupStrikes::new()) };
}

impl CleanupStrikes {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    pub fn set_aside(&self, owner: (u32, u64)) -> bool {
        self.0.iter().any(|(held, faults)| *held == owner && *faults >= OWNER_CLEANUP_STRIKES)
    }

    /// 🧽️ A clean step forgets the faults of an owner that is not set aside.
    pub fn cleaned(&mut self, owner: (u32, u64)) {
        self.0.retain(|(held, faults)| *held != owner || *faults >= OWNER_CLEANUP_STRIKES);
    }

    /// 🥊️ Counts one fault and answers true exactly once, on the fault that sets the owner aside.
    pub fn struck(&mut self, owner: (u32, u64)) -> bool {
        let index = self.0.iter().position(|(held, _)| *held == owner).unwrap_or_else(|| {
            self.0.push((owner, 0));
            self.0.len() - 1
        });
        let faults = &mut self.0[index].1;
        if *faults >= OWNER_CLEANUP_STRIKES {
            return false;
        }
        *faults += 1;
        *faults == OWNER_CLEANUP_STRIKES
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
''')
open(D+"🪜️maintenance-ladder/🥊️strikes/🧪️tests/🦀️.rs","w").write('''//! 🧪️ Three faults set one owner aside once; a clean step between forgets the count.
use super::*;

#[test]
fn an_owner_is_set_aside_once_on_its_third_consecutive_fault() {
    let mut strikes = CleanupStrikes::new();
    let (owner, other) = ((1, 7), (1, 8));
    assert!(!strikes.struck(owner) && !strikes.struck(owner));
    strikes.cleaned(owner);
    assert_eq!([(); 4].map(|()| strikes.struck(owner)), [false, false, true, false]);
    assert!(strikes.set_aside(owner) && !strikes.set_aside(other));
    strikes.cleaned(owner);
    assert!(strikes.set_aside(owner));
}
''')
c=D+"📦️packages/🦀️rust/Cargo.toml"
sub(c,"semio-plugin-job = {",'semio-plugin-abi = { path = "../../../../🚪️io/📦️packages/🦀️rust" }\nsemio-plugin-job = {')
LK=R+"/Cargo.lock"
t=open(LK).read(); i=t.index('name = "semio-plugin-instance-close-maintenance"'); j=t.index(']\n',i); block=t[i:j]
if ' "semio-plugin-abi",\n' not in block:
    lines=block.split('\n'); k=lines.index('dependencies = [')+1
    deps=sorted([l for l in lines[k:] if l.strip()]+[' "semio-plugin-abi",'],key=lambda l:l.strip().strip(',').strip('"'))
    open(LK,'w').write(t[:i]+'\n'.join(lines[:k]+deps)+'\n'+t[j:])

# one log line per instance and cause in the live lane
T=P+"⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs"
sub(T,'''        let fault=runtime_cleanup_fault_with_reading("live",cause,cell.id,cell.maintenance_fault_us.load(Ordering::SeqCst),&cell.stall_reading());
        semio_plugin_abi::pure::log("error",&fault.message);''','''        if REPORTED_LIVE_FAULTS.with_borrow_mut(|reported|reported.insert((cell.id,cause as u8))){
            let fault=runtime_cleanup_fault_with_reading("live",cause,cell.id,cell.maintenance_fault_us.load(Ordering::SeqCst),&cell.stall_reading());
            semio_plugin_abi::pure::log("error",&fault.message);
        }''')
sub(T,"/// 🩹️ A fault of the live lane ends",'''thread_local!{static REPORTED_LIVE_FAULTS:std::cell::RefCell<std::collections::BTreeSet<(u32,u8)>>=const{std::cell::RefCell::new(std::collections::BTreeSet::new())};}

/// 🩹️ A fault of the live lane ends''')

# the cancel law
X=R+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️import-rebase/🦀️.rs"
s=open(X).read().rstrip("\n")
s+='''

/// 🛑️ An import of 256 and of 1600 pixels cancelled at its turns, publication included, leaves a session that imports again and
/// then edits the imported layer. Past 64 turns the cancel point advances by a sixty-fourth, so a long import stays testable.
#[semio_framework_async_macros::async_test]
async fn an_import_cancelled_at_every_turn_leaves_a_session_that_imports_and_edits() {
    use semio_plugin::PluginApp;
    for side in [256_u32, 1600] {
        let mut identity = rebase_identity();
        let mut app = context::app().await;
        let meta = semio_plugin::artifact_app_laws::meta("local");
        let close = raster_mounted_owner_policy().close;
        let before = rebase_layers(&app);
        let mut turns = 0;
        loop {
            let (operation, generation) = rebase_admit(&mut app, "local", &mut identity, side).await;
            rebase_drive(&mut app, "local", &mut identity, turns).await;
            if !app.has_pending_typed_operations() {
                break;
            }
            let args = semio_framework_value::DslValue::Object(vec![("operationId".into(), semio_framework_value::DslValue::String(format!("{operation:016x}"))), ("generation".into(), semio_framework_value::DslValue::String(format!("{generation:016x}")))]);
            semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args), &meta, &mut identity, app.1.cx(), close).await.unwrap_or_else(|error| panic!("{side} px, cancel after {turns} turns: {error:?}"));
            rebase_drive(&mut app, "local", &mut identity, 100_000).await;
            assert!(!app.has_pending_typed_operations(), "{side} px, cancelled after {turns} turns, still open: {}", app.0.typed_operation_diagnostic());
            assert!(rebase_layers(&app) <= before + 1, "{side} px, cancelled after {turns} turns");
            if rebase_layers(&app) > before {
                break;
            }
            turns += 1 + turns / 64;
        }
        assert_eq!(rebase_layers(&app), before + 1, "{side} px: an import succeeds after {turns} cancelled ones");
        let snapshot = app.snapshot().expect("the imported document");
        let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(snapshot.layers.last().expect("the imported layer")).to_owned();
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
        rebase_edit(&mut app, &mut identity, rebase_stroke(layer_id)).await;
        rebase_drive(&mut app, "local", &mut identity, 100_000).await;
        rebase_undo(&mut app, &mut identity).await;
        assert_eq!(rebase_layers(&app), before + 1, "{side} px: the edit after the cancelled imports is one undo step");
    }
}
'''
open(X,'w').write(s)
