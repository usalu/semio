from pathlib import Path
from difflib import unified_diff

ticket = Path(__file__).parent
path = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership/📦️blob-pages/exchange.rs')
source = path.read_text()
updated = source.replace('enum Slot<R>', 'pub struct Cancel<C> { pub identity: C, pub drained: bool }\nenum Slot<R,C>')
updated = updated.replace('Awaiting(PageScope)', 'Awaiting(PageScope,Option<Cancel<C>>)')
updated = updated.replace('pub struct PageExchange<R>', 'pub struct PageExchange<R,C=()>')
updated = updated.replace('RetainedOwnerGate<Slot<R>>', 'RetainedOwnerGate<Slot<R,C>>')
updated = updated.replace('impl<R> PageExchange<R>', 'impl<R,C> PageExchange<R,C>')
updated = updated.replace("impl<R: Send + 'static> crate::ArtifactReservedHostPort for PageExchange<R>", "impl<R: Send + 'static,C: Send + 'static> crate::ArtifactReservedHostPort for PageExchange<R,C>")
updated = updated.replace('Slot::Awaiting(scope);', 'Slot::Awaiting(scope,None);')
updated = updated.replace('Slot::Awaiting(found) if found == scope', 'Slot::Awaiting(found,_) if found == scope')
updated = updated.replace('copy_bytes: std::mem::size_of::<PageScope>(), depth: 1', 'copy_bytes: std::mem::size_of::<PageScope>() + std::mem::size_of::<Option<Cancel<C>>>(), depth: 1')
anchor = '    /// 📬️ Accepts the exact durable reply before releasing the awaiting slot.\n'
assert updated.count(anchor) == 1
method = '''    /// 🛑️ Signals the actor after the exact receiver has accepted cancellation.\n    pub fn mark_cancel(&self, scope: PageScope, dispatch: &VerifiedDispatch, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {\n        let before = effect.performed_work();\n        let result = (|| {\n            if !dispatch.permits_source(self.source, effect) { return Err(invalid()); }\n            let Ok(mut slot) = self.slot.try_lock() else { return Ok(RetainedCloneProgress::default()); };\n            let Slot::Awaiting(found, scan) = &mut *slot else { return Err(invalid()); };\n            if *found != scope { return Err(invalid()); }\n            if scan.is_some() { return Ok(RetainedCloneProgress::default()); }\n            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<CancelScan>>(), depth: 1, ..Default::default() };\n            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneProgress::default()); }\n            if !effect.performed(1)? { return Err(invalid()); }\n            *scan = Some(CancelScan::default());\n            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })\n        })();\n        RetainedWorkOutcome { result, work: effect.performed_work() - before }\n    }\n\n    /// 🎯️ Borrows the exact operation's inline cancellation scan.\n    pub fn actor_cancel_step<T>(&self, advance: impl FnOnce(&mut CancelScan) -> T) -> Option<T> {\n        let mut slot = self.slot.try_lock().ok()?;\n        let Slot::Awaiting(_,Some(scan)) = &mut *slot else { return None };\n        Some(advance(scan))\n    }\n\n'''
method += '''    /// 🔍️ Checks whether the worker published its exact marked receiver.\n    pub fn cancel_marked(&self, scope: PageScope) -> Option<bool> {\n        let slot = self.slot.try_lock().ok()?;\n        match &*slot { Slot::Awaiting(found, scan) if *found == scope => Some(scan.is_some()), _ => None }\n    }\n\n    /// ✅️ The actor has released every marked request owner before the job abandons its signal.\n    pub fn cancel_drained(&self, scope: PageScope) -> bool {\n        self.slot.try_lock().is_ok_and(|slot| match &*slot {\n            Slot::Awaiting(found, scan) if *found == scope => scan.as_ref().is_none_or(|scan| scan.drained),\n            _ => false,\n        })\n    }\n\n'''
method = method.replace('scope: PageScope, dispatch:', 'scope: PageScope, identity: C, dispatch:')
method = method.replace('-> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {', '-> RetainedWorkOutcome<RetainedCloneProgress, ValueError> where C: Copy {', 1)
method = method.replace('Option<CancelScan>', 'Option<Cancel<C>>')
method = method.replace('Some(CancelScan::default())', 'Some(Cancel { identity, drained: false })')
method = method.replace('&mut CancelScan', '&mut Cancel<C>')
updated = updated.replace(anchor, method + anchor)
assert updated != source and updated.count('Slot::Awaiting(') == source.count('Slot::Awaiting(') + 4
(ticket / 'mounted-cancel-marker.DRAFT.patch').write_text(''.join(unified_diff(source.splitlines(True), updated.splitlines(True), fromfile='a/'+str(path), tofile='b/'+str(path))))
facade = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🦀️.rs')
facade_source = facade.read_text()
old = '    pub use semio_plugin_actor_host::requests::SharedRequestReceiver;\n    pub type ReservedBlobPageExchange = exchange::PageExchange<SharedRequestReceiver>;'
new = '    pub use semio_plugin_actor_host::requests::{SharedRequestReceiver, RequestCancellationIdentity};\n    pub type ReservedBlobPageExchange = exchange::PageExchange<SharedRequestReceiver, RequestCancellationIdentity>;'
assert facade_source.count(old) == 1
with (ticket / 'mounted-cancel-marker.DRAFT.patch').open('a') as output:
    output.writelines(unified_diff(facade_source.splitlines(True), facade_source.replace(old, new).splitlines(True), fromfile='a/'+str(facade), tofile='b/'+str(facade)))
