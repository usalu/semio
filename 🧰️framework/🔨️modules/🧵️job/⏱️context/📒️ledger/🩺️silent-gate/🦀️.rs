//! 🩺️ Thread-local silent-gate diagnostics and law hygiene of the step ledger.
use super::StepLedger;
use semio_framework_value_retained_clone::RetainedCloneGrant;
use semio_framework_trace::runtime_diagnostics_enabled;

/// 🩺️ The gate that last returned a funded turn without progress, with the budget that turn saw; read only by the silent-turn diagnostic.
#[derive(Clone,Copy)]
pub struct SilentGateRecord{gate:&'static str,fuel:u64,now_us:Option<u64>,deadline_us:u64,grant:RetainedCloneGrant,step_sequence:Option<u64>}
thread_local!{static SILENT_GATE:std::cell::Cell<Option<SilentGateRecord>>=const{std::cell::Cell::new(None)};}
thread_local!{static SILENT_GATE_DETAIL:std::cell::RefCell<Option<String>>=const{std::cell::RefCell::new(None)};}
thread_local!{static SILENT_GATE_RING:std::cell::Cell<([&'static str;SILENT_GATE_RING_CAPACITY],usize)>=const{std::cell::Cell::new(([""; SILENT_GATE_RING_CAPACITY],0))};}
thread_local!{static SILENT_GATE_OWNERS:std::cell::Cell<([u8;SILENT_GATE_OWNER_CHAIN_CHARACTERS],usize)>=const{std::cell::Cell::new(([0;SILENT_GATE_OWNER_CHAIN_CHARACTERS],0))};}
thread_local!{static LAW_HOLDERS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
thread_local!{static LAW_RESETS:std::cell::Cell<([Option<(&'static str,fn()->usize)>;LAW_RESET_CAPACITY],usize)>=const{std::cell::Cell::new(([None;LAW_RESET_CAPACITY],0))};}
const LAW_RESET_CAPACITY:usize=16;
struct OwnerChainWriter{bytes:[u8;SILENT_GATE_OWNER_CHAIN_CHARACTERS],length:usize}
impl std::fmt::Write for OwnerChainWriter{fn write_str(&mut self,text:&str)->std::fmt::Result{for character in text.chars(){let mut encoded=[0u8;4];let encoded=character.encode_utf8(&mut encoded).as_bytes();if self.length+encoded.len()>self.bytes.len(){return Ok(())}self.bytes[self.length..self.length+encoded.len()].copy_from_slice(encoded);self.length+=encoded.len()}Ok(())}}

/// 🔢️ How many of the latest distinct silent gates one thread remembers.
pub const SILENT_GATE_RING_CAPACITY:usize=8;
/// 📏️ The longest owner chain text, in bytes, a silent-gate report keeps.
pub const SILENT_GATE_OWNER_CHAIN_CHARACTERS:usize=192;

/// 🧼️ Registers a thread-local state of a law to be reset by every [`LawHygiene`]; `reset` returns how many parked items it had to discard, and registering the same `name` again changes nothing.
pub fn register_law_reset(name:&'static str,reset:fn()->usize){LAW_RESETS.with(|slot|{let(mut resets,mut length)=slot.get();if resets[..length].iter().flatten().any(|(known,_)|*known==name){return}assert!(length<LAW_RESET_CAPACITY,"law reset registry is full");resets[length]=Some((name,reset));length+=1;slot.set((resets,length))})}

/// 🧼️ Clears every thread-local a law can leak into the next one on this thread: silent gates, their ring and owner chain, and each registered reset. Guards nest on one thread; the last one to drop resets again, also while a panic unwinds, and a clean drop asserts that nothing parked survived.
#[must_use="the guard resets this thread's law state when it drops"]
pub struct LawHygiene(());
impl LawHygiene{
    /// 🚪️ Resets this thread's law state and returns the guard.
    pub fn admit()->Self{if LAW_HOLDERS.with(|held|{let before=held.get();held.set(before+1);before})==0{Self::sweep();}Self(())}
    /// 🧹️ Resets all law state of this thread and returns the number of parked items discarded.
    pub fn sweep()->usize{
        StepLedger::clear_silent_gate();
        let(resets,length)=LAW_RESETS.with(std::cell::Cell::get);
        resets[..length].iter().flatten().map(|(_,reset)|reset()).sum()
    }
}
impl Drop for LawHygiene{fn drop(&mut self){if LAW_HOLDERS.with(|held|{held.set(held.get()-1);held.get()})!=0{return}let survivors=Self::sweep();if survivors!=0&&!std::thread::panicking(){panic!("{survivors} parked item(s) survived the law and were discarded")}}}

impl StepLedger<'_> {
    /// 🩺️ Names the gate that returns this funded turn without progress, with its fuel, last clock reading (never a fresh read), deadline, retained grant and the session step sequence when known. The first gate noted since [`Self::clear_silent_gate`] keeps the full record, and every gate noted joins the ring of the latest [`SILENT_GATE_RING_CAPACITY`] distinct gates, so a later gate such as a lease wait is never hidden.
    pub fn note_silent_gate(&self,gate:&'static str,step_sequence:Option<u64>){Self::ring_silent_gate(gate);SILENT_GATE.with(|slot|if slot.get().is_none(){slot.set(Some(SilentGateRecord{gate,fuel:self.fuel_remaining(),now_us:self.latest_us(),deadline_us:self.deadline_us,grant:self.retained_grant(),step_sequence}))})}
    #[doc(hidden)]
    pub fn ring_silent_gate(gate:&'static str){SILENT_GATE_RING.with(|slot|{let(mut ring,mut length)=slot.get();if length>0&&ring[length-1]==gate{return}if length==SILENT_GATE_RING_CAPACITY{ring.copy_within(1..,0);length-=1}ring[length]=gate;slot.set((ring,length+1))})}
    /// 🔗️ The latest distinct silent gates noted on this thread, oldest first.
    pub fn silent_gate_ring()->Vec<&'static str>{let(ring,length)=SILENT_GATE_RING.with(std::cell::Cell::get);ring[..length].to_vec()}
    /// 🪢️ Keeps the chain of owners blocking this turn (for example the lease holder and its queue), cut to [`SILENT_GATE_OWNER_CHAIN_CHARACTERS`] bytes without allocating; the latest chain replaces the earlier one.
    pub fn note_silent_gate_owners(chain:std::fmt::Arguments<'_>){let mut writer=OwnerChainWriter{bytes:[0;SILENT_GATE_OWNER_CHAIN_CHARACTERS],length:0};let _=std::fmt::Write::write_fmt(&mut writer,chain);SILENT_GATE_OWNERS.with(|slot|slot.set((writer.bytes,writer.length)))}
    /// 🧹️ Forgets the last noted silent gate; a driver calls it before each attempt so a later silent turn reports its own gate.
    pub fn clear_silent_gate(){SILENT_GATE.with(|slot|slot.set(None));SILENT_GATE_DETAIL.with(|slot|slot.borrow_mut().take());SILENT_GATE_RING.with(|slot|slot.set(([""; SILENT_GATE_RING_CAPACITY],0)));SILENT_GATE_OWNERS.with(|slot|slot.set(([0;SILENT_GATE_OWNER_CHAIN_CHARACTERS],0)));}
    /// 🔬️ Like [`Self::note_silent_gate`] and, only under runtime diagnostics, keeps `detail` (for example a quoted demand against its grant per axis) beside the first gate noted; with diagnostics off the closure never runs.
    pub fn note_silent_gate_detail(&self,gate:&'static str,detail:impl FnOnce()->String){let first=SILENT_GATE.with(|slot|slot.get().is_none());self.note_silent_gate(gate,None);if first&&runtime_diagnostics_enabled(){let text=detail();SILENT_GATE_DETAIL.with(|slot|*slot.borrow_mut()=Some(text))}}
    /// 📋️ The last noted silent gate as one `gate=… fuel=… now_us=… deadline_us=… grant=… step_seq=…` text, or `gate=none` when no gate was noted.
    pub fn silent_gate_text()->String{
        let head=SILENT_GATE.with(|slot|match slot.get(){Some(record)=>format!("gate={} fuel={} now_us={:?} deadline_us={} grant={:?} step_seq={:?}",record.gate,record.fuel,record.now_us,record.deadline_us,record.grant,record.step_sequence),None=>String::from("gate=none")});
        let ring=Self::silent_gate_ring();let(owner_bytes,owner_length)=SILENT_GATE_OWNERS.with(std::cell::Cell::get);let owners=(owner_length>0).then(||String::from_utf8_lossy(&owner_bytes[..owner_length]).into_owned());
        let head=if ring.len()>1{format!("{head} ring=[{}]",ring.join(">"))}else{head};
        match owners{Some(chain)=>format!("{head} owners=[{chain}]"),None=>head}
    }
    /// 🔭️ Like [`Self::note_silent_gate_detail`] for a step that only holds its [`RetainedAllocationEffect`](semio_framework_value::RetainedAllocationEffect) grant and no context: the record keeps that grant and reports fuel, clock and deadline as unknown (`0`, `None`, `0`).
    pub fn note_silent_gate_unscoped(gate:&'static str,grant:RetainedCloneGrant,detail:impl FnOnce()->String){Self::ring_silent_gate(gate);let first=SILENT_GATE.with(|slot|{if slot.get().is_none(){slot.set(Some(SilentGateRecord{gate,fuel:0,now_us:None,deadline_us:0,grant,step_sequence:None}));true}else{false}});if first&&runtime_diagnostics_enabled(){let text=detail();SILENT_GATE_DETAIL.with(|slot|*slot.borrow_mut()=Some(text))}}
    /// 🔬️ The detail kept by [`Self::note_silent_gate_detail`] for the gate [`Self::silent_gate_text`] names, or an empty text.
    pub fn silent_gate_detail_text()->String{SILENT_GATE_DETAIL.with(|slot|slot.borrow().clone().unwrap_or_default())}
    /// 🧮️ The Source return stock and escrow table summary of this turn's return budget, for the silent-turn diagnostic.
    pub fn silent_gate_claims(&self)->String{match self.return_budget.as_ref(){Some(budget)=>{let budget=budget.get();format!("{} table[{}]",budget.debug_summary(),budget.table().map_or_else(||String::from("absent"),|table|table.debug_summary()))},None=>String::from("no return budget")}}
}
