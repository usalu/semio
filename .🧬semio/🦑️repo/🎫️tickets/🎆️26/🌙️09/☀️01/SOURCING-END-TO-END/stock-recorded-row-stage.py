from pathlib import Path
import hashlib
ROOT=Path(__file__).resolve().parents[7]
SOURCE=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔁️transfer/import-cursor.rs")
TEST=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔁️transfer/🧪️tests/🔬️unit/🦀️.rs")
source=(ROOT/SOURCE).read_text();test=(ROOT/TEST).read_text()
def replace_once(text,old,new):
 if text.count(old)!=1:raise SystemExit("source anchor changed: "+old[:100])
 return text.replace(old,new,1)
source=replace_once(source,"pub struct StockCsvRows { reader: OwnedCsvRead, row: usize, column: usize, last_record_columns: Option<usize> }","pub struct StockCsvRows { reader: OwnedCsvRead, row: usize, column: usize, last_record_columns: Option<usize>, recorded: Option<StockCsvRowsStep> }")
anchor="""    pub fn advance(&mut self, source: semio_framework_value::retained_clone::RetainedCloneRef<'_, String>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(StockCsvRowsStep, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};"""
replacement=anchor+"\n        if self.recorded.is_some() { return Err(ValueError::invariant(\"stock row has an unacknowledged original event\")); }"
source=replace_once(source,anchor,replacement)
anchor="""    /// 📖️ Gives cell consumers the same retained reader and source authority.
    pub fn reader(&self) -> &OwnedCsvRead { &self.reader }"""
methods=r"""    /// 📬️ Records one original row event under the same paid turn that advances its cursor.
    pub fn advance_recorded(&mut self, source: semio_framework_value::retained_clone::RetainedCloneRef<'_, String>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        if self.recorded.is_some(){return Err(ValueError::invariant("stock row event is occupied"))}
        let bytes=2*std::mem::size_of::<Option<StockCsvRowsStep>>();let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};let work=demand.step_work();let grant=effect.grant();let remaining=effect.remaining_work_units()?;
        if !retained_clone_grant_admits(grant,demand)||remaining<work{return Ok((false,RetainedCloneProgress::default()))}
        let child_grant=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-bytes,..grant};
        let(step,mut progress)={let mut child=effect.reborrow(child_grant,remaining-work)?;self.advance(source,&mut child)?};
        if matches!(step,StockCsvRowsStep::Waiting|StockCsvRowsStep::Pending){return Ok((false,progress))}
        if !effect.performed(work)?{return Err(ValueError::invariant("stock row event receipt lost its grant"))}
        self.recorded=Some(step);progress.copied_items=progress.copied_items.max(1);progress.copied_bytes+=bytes;Ok((true,progress))
    }
    /// 🔎️ Borrows only the event recorded under this same retained table.
    pub fn recorded(&self,source:semio_framework_value::retained_clone::RetainedCloneRef<'_,String>)->Option<StockCsvRowsStep>{
        self.reader.binding.as_ref().filter(|binding|source.matches_binding(binding)).and(self.recorded)
    }
    /// 📭️ Acknowledges the held row event without advancing its original cursor.
    pub fn acknowledge_recorded(&mut self,source:semio_framework_value::retained_clone::RetainedCloneRef<'_,String>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        match source.check_binding_paid(&self.reader.binding,effect).result?{None=>return Ok(None),Some(false)=>return Err(ValueError::invariant("stock row event source changed")),Some(true)=>{}}
        if self.recorded.is_none(){return Err(ValueError::invariant("stock row event is absent"))}
        let bytes=2*std::mem::size_of::<Option<StockCsvRowsStep>>();let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};let work=demand.step_work();
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(None)}
        self.recorded=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }

"""
source=replace_once(source,anchor,methods+anchor)
old="""    pub fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.reader.close_demand(body) }
    /// ⛽️ Quotes release work for the original table lease.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, semio_framework_value::ValueError> { self.reader.close_work_demand(body) }
    /// ♻️ Returns the original table lease under the close effect.
    pub fn close_step(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.reader.close_step(body, effect) }
    /// 🏁️ Confirms that the table lease has been returned.
    pub fn terminal_is_empty(&self) -> bool { self.reader.terminal_is_empty() }"""
new=r"""    pub fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { if self.recorded.is_some(){Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<StockCsvRowsStep>>(),depth:1,..Default::default()})}else{self.reader.close_demand(body)} }
    /// ⛽️ Quotes the row binding close work.
    pub fn close_work_demand(&self, body: usize) -> Result<u64, semio_framework_value::ValueError> { if self.recorded.is_some(){Ok(self.close_demand(body)?.step_work())}else{self.reader.close_work_demand(body)} }
    /// ♻️ Retires a held event before returning the original table lease.
    pub fn close_step(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        if self.recorded.is_none(){return self.reader.close_step(body,effect)}
        let demand=match self.close_demand(body){Ok(value)=>value,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};let work=demand.step_work();
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units().map_or(true,|left|left<work){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
        match effect.performed(work){Ok(true)=>{self.recorded=None;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:u128::from(work)})},Ok(false)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
    }
    /// 🏁️ Confirms that the row lease and event are returned.
    pub fn terminal_is_empty(&self) -> bool { self.recorded.is_none()&&self.reader.terminal_is_empty() }"""
source=replace_once(source,old,new)
law=r"""
#[test]
fn recorded_stock_row_retains_the_original_event_until_ack_or_close(){
    use super::import_cursor::*;
    use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetainedWorkPoll};
    use semio_framework_value_testing_allocator::observe_retirement_allocations;
    let mut bank=original_effect_driver::bank();let csv=original_effect_driver::admit(&mut bank,"id,availability\nbeam,4\n".to_owned());let foreign=original_effect_driver::admit(&mut bank,"id,availability\nbeam,4\n".to_owned());
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16384,maximum_capacity_bytes:16384,maximum_release_bytes:16384,maximum_depth:64};let denied=RetainedCloneGrant{maximum_items:0,..grant};let mut rows=StockCsvRows::default();
    let(turn,heap)=observe_retirement_allocations(||bank.run_outcome(grant,16384,|effect|rows.bind(csv.borrow(),effect)));let progress=turn.result.unwrap().unwrap();let _=bank.take_admitted();bank.post(progress,grant,heap);
    let(turn,heap)=observe_retirement_allocations(||bank.run_outcome(denied,16384,|effect|{let before=effect.performed_work();let result=rows.advance_recorded(csv.borrow(),effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}}));let(_,progress)=turn.result.unwrap();assert_eq!(progress,RetainedCloneProgress::default());let _=bank.take_admitted();bank.post(progress,denied,heap);assert!(rows.recorded(csv.borrow()).is_none());
    for _ in 0..10000{if rows.recorded(csv.borrow()).is_some(){break}let(turn,heap)=observe_retirement_allocations(||bank.run_outcome(grant,16384,|effect|{let before=effect.performed_work();let result=rows.advance_recorded(csv.borrow(),effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}}));let(_,progress)=turn.result.unwrap();let _=bank.take_admitted();bank.post(progress,grant,heap);}
    let original=rows.recorded(csv.borrow()).expect("paid first cell event");assert!(matches!(original,StockCsvRowsStep::Cell{row:0,column:0,..}));assert!(rows.recorded(foreign.borrow()).is_none());
    let occupied=bank.run_outcome(grant,16384,|effect|{let before=effect.performed_work();let result=rows.advance_recorded(csv.borrow(),effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}});assert!(occupied.result.is_err());let _=bank.take_admitted();bank.post(Default::default(),grant,(0,0));
    let foreign_ack=bank.run_outcome(grant,16384,|effect|{let before=effect.performed_work();let result=rows.acknowledge_recorded(foreign.borrow(),effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}});assert!(foreign_ack.result.is_err());let _=bank.take_admitted();bank.post(Default::default(),grant,(0,0));assert_eq!(rows.recorded(csv.borrow()),Some(original));
    let denied_ack=bank.run_outcome(denied,16384,|effect|{let before=effect.performed_work();let result=rows.acknowledge_recorded(csv.borrow(),effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}});assert!(denied_ack.result.unwrap().is_none());let _=bank.take_admitted();bank.post(Default::default(),denied,(0,0));assert_eq!(rows.recorded(csv.borrow()),Some(original));
    for _ in 0..10000{if rows.terminal_is_empty(){break}let(turn,heap)=observe_retirement_allocations(||bank.run_outcome(grant,16384,|effect|match rows.close_step(64,effect){RetainedWorkPoll::Complete(turn)=>RetainedWorkOutcome{result:turn.result.map(|step|step.progress()).map_err(|error|error.into_value_error()),work:turn.work},RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(Default::default()),work}}));let progress=turn.result.unwrap();let _=bank.take_admitted();bank.post(progress,grant,heap);}
    assert!(rows.terminal_is_empty());original_effect_driver::close_source(csv,&mut bank);original_effect_driver::close_source(foreign,&mut bank);
}
"""
packet=r"""
/// 🗂️ Holds the exact first-header claims while its original CSV row lease is live.
#[derive(Default)]
pub struct StockCsvHeaderPacket{rows:StockCsvRows,header:OwnedCsvHeader,registry:StockCsvHeaderRegistry,phase:StockHeaderPhase}
#[derive(Clone,Copy,Default,PartialEq,Eq)]
enum StockHeaderPhase{#[default] Scan,Classify,Observe,Acknowledge,Finish,AcknowledgeFinal,Ready}
/// 🚦️ Reports a bounded header frontier without creating a mutation or Store receipt.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StockHeaderPacketStep{Waiting,Progress,Ready}
impl StockCsvHeaderPacket{
    /// 🪙️ Binds the original retained CSV source before any row is read.
    pub fn bind(&mut self,source:semio_framework_value::retained_clone::RetainedCloneRef<'_,String>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{self.rows.bind(source,effect)}
    /// 👣️ Advances one original header event or one bounded classifier turn.
    pub fn advance(&mut self,source:semio_framework_value::retained_clone::RetainedCloneRef<'_,String>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(StockHeaderPacketStep,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};use semio_framework_value::retained_clone::retained_clone_grant_admits;
        match source.check_binding_paid(&self.rows.reader.binding,effect).result?{None=>return Ok((StockHeaderPacketStep::Waiting,Default::default())),Some(false)=>return Err(ValueError::invariant("stock header packet source changed")),Some(true)=>{}}
        if self.phase==StockHeaderPhase::Ready{return Ok((StockHeaderPacketStep::Ready,Default::default()))}
        let meta=std::mem::size_of::<StockHeaderPhase>()+std::mem::size_of::<OwnedCsvHeader>();let demand=RetirementDemand{copy_bytes:meta,depth:1,..Default::default()};let work=demand.step_work();let grant=effect.grant();let remaining=effect.remaining_work_units()?;
        if !retained_clone_grant_admits(grant,demand)||remaining<work{return Ok((StockHeaderPacketStep::Waiting,Default::default()))}
        let child_grant=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-meta,..grant};let mut next=None;let mut reset=false;
        let mut progress={let mut child=effect.reborrow(child_grant,remaining-work)?;match self.phase{
            StockHeaderPhase::Scan=>match self.rows.recorded(source){None=>{let(_,progress)=self.rows.advance_recorded(source,&mut child)?;progress},Some(StockCsvRowsStep::Cell{row:0,..})=>{next=Some(StockHeaderPhase::Classify);Default::default()},Some(StockCsvRowsStep::RecordEnd{row:0})=>{next=Some(StockHeaderPhase::Finish);Default::default()},Some(_)=>return Err(ValueError::invariant("stock CSV requires a complete header row"))},
            StockHeaderPhase::Classify=>{let Some(StockCsvRowsStep::Cell{row:0,span,..})=self.rows.recorded(source)else{return Err(ValueError::invariant("stock header cell changed"))};let(step,progress)=self.header.advance(self.rows.reader(),source,span,&mut child)?;match step{OwnedCsvHeaderStep::Read(Ok(Some(_)))=>next=Some(StockHeaderPhase::Observe),OwnedCsvHeaderStep::Read(Err(_))=>return Err(ValueError::invariant("stock header is invalid").with_retained_progress(progress)),_=>{}}progress},
            StockHeaderPhase::Observe=>{let progress=self.registry.observe(&self.rows,&self.header,source,&mut child)?;if progress.is_some(){next=Some(StockHeaderPhase::Acknowledge)}progress.unwrap_or_default()},
            StockHeaderPhase::Acknowledge=>{let progress=self.rows.acknowledge_recorded(source,&mut child)?;if progress.is_some(){next=Some(StockHeaderPhase::Scan);reset=true}progress.unwrap_or_default()},
            StockHeaderPhase::Finish=>{let progress=self.registry.finish(&self.rows,source,&mut child)?;if progress.is_some(){next=Some(StockHeaderPhase::AcknowledgeFinal)}progress.unwrap_or_default()},
            StockHeaderPhase::AcknowledgeFinal=>{let progress=self.rows.acknowledge_recorded(source,&mut child)?;if progress.is_some(){next=Some(StockHeaderPhase::Ready)}progress.unwrap_or_default()},
            StockHeaderPhase::Ready=>unreachable!(),
        }};
        if let Some(next)=next{if !effect.performed(work)?{return Err(ValueError::invariant("stock header packet receipt lost its grant"))}self.phase=next;if reset{self.header=OwnedCsvHeader::default()}progress.copied_items=progress.copied_items.max(1);progress.copied_bytes+=meta;}
        Ok((if self.phase==StockHeaderPhase::Ready{StockHeaderPacketStep::Ready}else if progress==RetainedCloneProgress::default(){StockHeaderPacketStep::Waiting}else{StockHeaderPacketStep::Progress},progress))
    }
    /// 🪪️ Borrows both original header claims only while the same table is bound.
    pub fn slots(&self,source:semio_framework_value::retained_clone::RetainedCloneRef<'_,String>)->Option<(&StockCsvHeaderSlot,&StockCsvHeaderSlot)>{if self.phase!=StockHeaderPhase::Ready{return None}self.registry.slots(&self.rows,source)}
    /// 📖️ Borrows the same retained row cursor for subsequent data rows.
    pub fn rows(&self)->&StockCsvRows{&self.rows}
    /// 🧩️ Lends the live row cursor and both certified slots together after the header is complete.
    pub fn parts_mut(&mut self,source:semio_framework_value::retained_clone::RetainedCloneRef<'_,String>)->Option<(&mut StockCsvRows,&StockCsvHeaderSlot,&StockCsvHeaderSlot)>{if self.phase!=StockHeaderPhase::Ready{return None}let(id,availability)=self.registry.slots(&self.rows,source)?;Some((&mut self.rows,id,availability))}
    /// 📏️ Quotes the original row event and binding close.
    pub fn close_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{self.rows.close_demand(body)}
    /// ♻️ Returns the event and the original table binding under paid retirement.
    pub fn close_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.rows.close_step(body,effect)}
    /// 🏁️ Confirms the packet no longer owns a table binding or event.
    pub fn terminal_is_empty(&self)->bool{self.rows.terminal_is_empty()}
}
"""
source += '\n'+packet
header_law=r"""
#[test]
fn stock_header_packet_holds_original_source_and_retires(){
    use super::import_cursor::*;use semio_framework_value::{RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};use semio_framework_value_testing_allocator::observe_retirement_allocations;
    let mut bank=original_effect_driver::bank();let csv=original_effect_driver::admit(&mut bank,"id,availability\nbeam,4\n".to_owned());let foreign=original_effect_driver::admit(&mut bank,"id,availability\nbeam,4\n".to_owned());let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16384,maximum_capacity_bytes:16384,maximum_release_bytes:16384,maximum_depth:64};let mut packet=StockCsvHeaderPacket::default();
    let(turn,heap)=observe_retirement_allocations(||bank.run_outcome(grant,16384,|effect|packet.bind(csv.borrow(),effect)));let progress=turn.result.unwrap().unwrap();let _=bank.take_admitted();bank.post(progress,grant,heap);
    for _ in 0..10000{if packet.slots(csv.borrow()).is_some(){break}let(turn,heap)=observe_retirement_allocations(||bank.run_outcome(grant,16384,|effect|{let before=effect.performed_work();let result=packet.advance(csv.borrow(),effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}}));let(_,progress)=turn.result.unwrap();let _=bank.take_admitted();bank.post(progress,grant,heap);}
    assert!(packet.slots(csv.borrow()).is_some());assert!(packet.slots(foreign.borrow()).is_none());assert!(packet.parts_mut(csv.borrow()).is_some());
    for _ in 0..10000{if packet.terminal_is_empty(){break}let(turn,heap)=observe_retirement_allocations(||bank.run_outcome(grant,16384,|effect|match packet.close_step(64,effect){RetainedWorkPoll::Complete(turn)=>RetainedWorkOutcome{result:turn.result.map(|step|step.progress()).map_err(|error|error.into_value_error()),work:turn.work},RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(Default::default()),work}}));let progress=turn.result.unwrap();let _=bank.take_admitted();bank.post(progress,grant,heap);}
    assert!(packet.terminal_is_empty());original_effect_driver::close_source(csv,&mut bank);original_effect_driver::close_source(foreign,&mut bank);
}
"""
law += '\n'+header_law
new_source=source;new_test=test+'\n'+law
print('Dry run: owned recorded row event, paid close and native law staged; no source files written.')
