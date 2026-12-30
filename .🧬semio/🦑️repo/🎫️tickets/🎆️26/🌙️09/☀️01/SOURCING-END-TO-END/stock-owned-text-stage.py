from pathlib import Path
import contextlib,io,runpy,sys
HERE=Path(__file__).resolve().parent
with contextlib.redirect_stdout(io.StringIO()): overlay=runpy.run_path(str(HERE/"stock-composed-overlay.py"))
base=overlay["overlay"];target=overlay["worker"]["TARGET"];source=base[target]
code=r'''
use semio_framework_job::OriginalSourceBinding;
use semio_framework_value::retained_clone::{StagedSourceAdmission,RetainedCloneSource};
use semio_s_artifact_sourcing_curation_transfer::import_cursor::{StockCsvHeaderPacket,StockHeaderPacketStep};

#[derive(semio_framework_value::RetireOwned)]
struct StockOwnedText {
    binding:OriginalSourceBinding,
    admission:Option<StagedSourceAdmission<String,String>>,
    source:Option<RetainedCloneSource<String>>,
}
impl StockOwnedText {
    fn admit<T>(text:&mut Option<String>,output:&mut Option<Self>,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if output.is_some(){return Err(ValueError::invariant("stock text source slot is occupied").into())}
        if text.is_none(){return Ok(false)}
        if !read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock text source Store revision changed").into())}
        let binding=OriginalSourceBinding::borrow(cx);
        let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<String>>()+std::mem::size_of::<Option<Self>>()+std::mem::size_of::<StagedSourceAdmission<String,String>>(),depth:1,..Default::default()};
        Ok(stock_source_turn(cx,|effect|{
            if !stock_funded(effect,demand)?{return Ok((false,Default::default()))}
            let original=text.take().expect("verified original text");
            *output=Some(Self{binding,admission:Some(StagedSourceAdmission::owned(original)),source:None});
            Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })?.unwrap_or(false))
    }
    fn validate<T>(&self,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
        if !self.binding.matches(cx)||!read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock text source changed its Job or Store revision").into())}Ok(())
    }
    fn advance<T>(&mut self,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(read,revision,cx)?;if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
        let Some(staged)=self.admission.as_mut() else {return Ok(self.source.is_some())};
        let demand=staged.next_owned_demand()?;if cx.fuel_remaining()<staged.next_owned_work_demand()?||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|staged.advance_owned(&mut self.source,effect))? else{return Ok(false)};
        cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
        match turn.result{Ok(step)=>cx.consume_retained(step.progress())?,Err(error)=>return Err(OriginalTurnFailure::debit_original(error,cx))}
        if staged.terminal_is_empty(){self.admission=None}Ok(self.source.is_some()&&self.admission.is_none())
    }
    fn bind_header<T>(&self,packet:&mut StockCsvHeaderPacket,bound:&mut bool,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(read,revision,cx)?;if *bound{return Ok(true)}let source=self.source.as_ref().ok_or_else(||ValueError::invariant("stock text source has not settled"))?.try_borrow()?;
        Ok(stock_source_turn(cx,|effect|{
            let extra=std::mem::size_of::<bool>();let demand=RetirementDemand{copy_bytes:extra,depth:1,..Default::default()};
            if !stock_funded(effect,demand)?{return Ok((false,Default::default()))}
            let grant=effect.grant();let mut child=grant;child.maximum_copy_bytes-=extra;
            let remaining=effect.remaining_work_units()?;let turn={let mut loan=effect.reborrow(child,remaining)?;packet.bind(source,&mut loan)};
            let mut progress=turn.result?.unwrap_or_default();progress.copied_items=progress.copied_items.max(1);progress.copied_bytes=progress.copied_bytes.checked_add(extra).ok_or_else(||ValueError::invariant("stock header bind receipt overflow"))?;
            if progress.retained_capacity_bytes>0{*bound=true}Ok((*bound,progress))
        })?.unwrap_or(false))
    }
    fn advance_header<T>(&self,packet:&mut StockCsvHeaderPacket,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(read,revision,cx)?;let source=self.source.as_ref().ok_or_else(||ValueError::invariant("stock text source has not settled"))?.try_borrow()?;
        Ok(stock_source_turn(cx,|effect|{let(step,progress)=packet.advance(source,effect)?;Ok((step==StockHeaderPacketStep::Ready,progress))})?.unwrap_or(false))
    }
}
'''
# The old fixture intentionally passed a borrowed &str; replace it with a typed signature law.
old=overlay["missing_join"]
if source.count(old)!=1:raise SystemExit("composed source witness changed")
source=source.replace(old,code,1)
# Extend the existing real NaturalPaged reader fixture through owned Source and its header.
reader_law=overlay["source"]["law"]
old='if case==0{assert!(done&&!refused);assert_eq!(work.text.original(),Some(expected.unwrap().as_str()));}else{assert!(refused&&!done);}'
new=r'''if case==0{
            assert!(done&&!refused);assert_eq!(work.text.original(),Some(expected.unwrap().as_str()));
            let mut original=None;
            for _ in 0..10000{if original.is_some(){break}caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|work.take_text(&read,revision,&mut original,cx))).unwrap();}
            let pointer=original.as_ref().expect("decoded original String").as_ptr();let mut owner=None;
            let denied=RetainedCloneGrant{maximum_items:0,..grant};
            assert!(!caller.turn(denied,|cx|StockOwnedText::admit(&mut original,&mut owner,&read,revision,cx)).unwrap());assert!(original.is_some()&&owner.is_none());
            assert!(caller.turn(grant,|cx|StockOwnedText::admit(&mut original,&mut owner,&read,[9;32],cx)).is_err());assert!(original.is_some()&&owner.is_none());
            for _ in 0..10000{if owner.is_some(){break}caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|StockOwnedText::admit(&mut original,&mut owner,&read,revision,cx))).unwrap();}
            assert!(original.is_none());
            for _ in 0..10000{if owner.as_ref().is_some_and(|owner|owner.source.is_some()&&owner.admission.is_none()){break}caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|owner.as_mut().unwrap().advance(&read,revision,cx))).unwrap();}
            let source=owner.as_ref().unwrap().source.as_ref().expect("original Source admission");assert_eq!(source.try_borrow().unwrap().get().as_ptr(),pointer);
            let mut header=StockCsvHeaderPacket::default();let mut bound=false;
            for _ in 0..10000{if bound{break}bound=caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|owner.as_ref().unwrap().bind_header(&mut header,&mut bound,&read,revision,cx))).unwrap();}
            assert!(bound);let mut ready=false;
            for _ in 0..10000{if ready{break}ready=caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|owner.as_ref().unwrap().advance_header(&mut header,&read,revision,cx))).unwrap();}
            assert!(ready);assert!(header.slots(owner.as_ref().unwrap().source.as_ref().unwrap().try_borrow().unwrap()).is_some());
            caller.cancel().cancel_now();
            for _ in 0..10000{if header.terminal_is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|{let demand=header.close_demand(cx.retained_grant().maximum_copy_bytes)?;close_original_effect_step(cx,demand,|effect|header.close_step(64,effect))?;Ok(())})).unwrap();}
            assert!(header.terminal_is_empty());
            let mut close=RetainedCloneClose::default();
            for _ in 0..10000{if owner.is_none()&&close.is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=close.next_owner_demands::<StockOwnedText>(owner.is_some(),&None,body)?;close_original_effect_step(cx,demand,|effect|if close.is_empty(){let turn=close.begin_granted(&mut owner,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})}else{close.step_granted(body,effect)})?;Ok(())})).unwrap();}
            assert!(owner.is_none()&&close.is_empty());
        }else{assert!(refused&&!done);}'''
if reader_law.count(old)!=1:raise SystemExit("live staged NaturalPaged fixture changed")
reader_law=reader_law.replace('b"id,name\\n1,".to_vec()', 'b"id,availability\\nbeam,".to_vec()',1)
source+=reader_law.replace(old,new,1)
if "StockCsvHeaderPacket::bind(decoded" in source:raise SystemExit("borrowed string bypass survived")
if sys.argv[1:]:raise SystemExit("source writes disabled")
print("guarded owned String source + typed header binding staged in composed worker; no live source written")
print("scope: owned Source admission and same-Job NaturalPaged/header/cancel law staged; worker scheduling and native execution remain unverified")
