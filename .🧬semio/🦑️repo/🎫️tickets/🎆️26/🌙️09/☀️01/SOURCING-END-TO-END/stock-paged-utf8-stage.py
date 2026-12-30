from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
SOURCE=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📖️source-reader.rs")
stock=r"""
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedUtf8Buffer,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin_decl_media::original_media::natural_source::{NaturalPagedRead,NATURAL_READ_CHUNK};

struct StockPagedUtf8<const N:usize>{
    reader:NaturalPagedRead<N>,text:RetainedUtf8Buffer,fragment:[u8;NATURAL_READ_CHUNK+3],carry:usize,
    receipt:Option<usize>,valid:usize,at:usize,total:usize,eof:bool,reserved:bool,
}
impl<const N:usize> StockPagedUtf8<N>{
    fn new(reader:NaturalPagedRead<N>)->Result<Self,(ValueError,NaturalPagedRead<N>)>{
        let len=match reader.len(){Ok(len)=>len,Err(error)=>return Err((error,reader))};if len>semio_s_artifact_sourcing_curation_transfer::IMPORT_MAXIMUM_BYTES{return Err((ValueError::invariant("stock input exceeds its declared byte limit"),reader))}
        Ok(Self{reader,text:RetainedUtf8Buffer::new(len),fragment:[0;NATURAL_READ_CHUNK+3],carry:0,receipt:None,valid:0,at:0,total:0,eof:false,reserved:false})
    }
    fn admit<T>(input:&mut Option<NaturalPagedRead<N>>,output:&mut Option<Self>,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if output.is_some(){return Err(ValueError::invariant("stock input receiver slot is occupied").into())}
        let reader=input.as_ref().ok_or_else(||ValueError::invariant("stock input requires its original page reader"))?;
        reader.validate_context(cx)?;
        if !read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock input Store revision is no longer current").into())}
        if reader.len()?>semio_s_artifact_sourcing_curation_transfer::IMPORT_MAXIMUM_BYTES{return Err(ValueError::invariant("stock input exceeds its declared byte limit").into())}
        let copy_bytes=2*std::mem::size_of::<Option<NaturalPagedRead<N>>>()+2*std::mem::size_of::<Option<Self>>();
        let demand=RetirementDemand{copy_bytes,depth:1,..Default::default()};
        Ok(stock_source_turn(cx,|effect|{
            if !stock_funded(effect,demand)?{return Ok((false,Default::default()))}
            let reader=input.take().ok_or_else(||ValueError::invariant("stock page reader disappeared"))?;
            match Self::new(reader){Ok(owner)=>*output=Some(owner),Err((error,reader))=>{*input=Some(reader);return Err(error)}}
            Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes,..Default::default()}))
        })?.unwrap_or(false))
    }
    fn drive<T>(&mut self,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.reader.validate_context(cx)?;
        if !read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock input Store revision is no longer current").into())}
        if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
        if !self.reserved {
            let extra=std::mem::size_of::<bool>();let demand=stock_extra(self.text.reserve_demand(),extra)?;
            stock_source_turn(cx,|effect|{if !stock_funded(effect,demand)?{return Ok(((),Default::default()))}let mut child=effect.grant();child.maximum_copy_bytes-=extra;let mut progress=self.text.reserve(child)?;self.reserved=progress.copied_items!=0;progress.copied_bytes+=extra;Ok(((),progress))})?;return Ok(false)
        }
        if self.at<self.valid {
            let source=std::str::from_utf8(&self.fragment[..self.valid]).map_err(|_|ValueError::invariant("stock text fragment changed"))?;
            let extra=std::mem::size_of::<usize>();let demand=stock_extra(self.text.append_demand(source,self.at)?,extra)?;
            stock_source_turn(cx,|effect|{if !stock_funded(effect,demand)?{return Ok(((),Default::default()))}let mut child=effect.grant();child.maximum_copy_bytes-=extra;let step=self.text.append(source,self.at,child)?;self.at=step.end_byte;let mut progress=step.progress;progress.copied_bytes+=extra;Ok(((),progress))})?;return Ok(false)
        }
        if self.receipt.is_some(){
            let count=self.receipt.unwrap();let total=self.carry.checked_add(count).ok_or_else(||ValueError::invariant("stock fragment extent overflow"))?;
            let demand=RetirementDemand{copy_bytes:4*std::mem::size_of::<usize>()+std::mem::size_of::<Option<usize>>()+std::mem::size_of::<bool>()+total,depth:1,..Default::default()};
            stock_source_turn(cx,|effect|{
                if !stock_funded(effect,demand)?{return Ok(((),Default::default()))}
                let valid=match std::str::from_utf8(&self.fragment[..total]){Ok(_)=>total,Err(error) if error.error_len().is_none()&&count!=0=>error.valid_up_to(),Err(_)=>return Err(ValueError::invariant("stock input is not UTF-8"))};
                self.total=total;self.valid=valid;self.at=0;self.eof=count==0;self.receipt=None;
                Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })?;return Ok(false)
        }
        if self.total!=0 {
            let tail=self.total-self.valid;if tail>3{return Err(ValueError::invariant("stock UTF-8 tail exceeds scalar width").into())}
            let demand=RetirementDemand{copy_bytes:tail+std::mem::size_of::<usize>()*4,depth:1,..Default::default()};
            stock_source_turn(cx,|effect|{if !stock_funded(effect,demand)?{return Ok(((),Default::default()))}self.fragment.copy_within(self.valid..self.total,0);self.carry=tail;self.total=0;self.valid=0;self.at=0;Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(false)
        }
        if self.eof{return Ok(true)}
        self.reader.advance_recorded(&mut self.fragment[self.carry..],&mut self.receipt,cx)?;Ok(false)
    }
    fn take_text<T>(&mut self,read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],output:&mut Option<String>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.reader.validate_context(cx)?;if !read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock input Store revision is no longer current").into())}
        if !self.eof||self.total!=0||self.receipt.is_some()||self.carry!=0||output.is_some(){return Err(ValueError::invariant("stock text is not ready for handoff").into())}
        let extra=2*std::mem::size_of::<Option<String>>();let demand=stock_extra(self.text.take_demand()?,extra)?;Ok(stock_source_turn(cx,|effect|{if !stock_funded(effect,demand)?{return Ok((false,Default::default()))}let mut child=effect.grant();child.maximum_copy_bytes-=extra;let Some((text,mut progress))=self.text.take(child)? else{return Ok((false,Default::default()))};*output=Some(text);progress.copied_bytes+=extra;Ok((true,progress))})?.unwrap_or(false))
    }
    fn return_pages(&mut self,output:&mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::paged::PagedBytes<N>>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.reader.return_source(output,cx)}
    fn begin_close(&mut self){self.text.begin_close()}
    fn text_close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.text.close_demand(body)}
    fn close_text(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.text.close_step(effect)}
    fn text_terminal_is_empty(&self)->bool{self.text.terminal_is_empty()}
}
fn stock_bind_rows<T>(read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],text:&mut semio_framework_value::retained_clone::OriginalSourceOwner<String,String>,rows:&mut semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvRows,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
    if !read.captured_revision_is_current(revision){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("stock input Store revision is no longer current")),work:0}}
    if let Err(error)=text.authenticate_turn(effect){return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}}
    match text.original(){Ok(source)=>rows.bind(source,effect),Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}}
}
fn stock_advance_rows<T>(read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],text:&mut semio_framework_value::retained_clone::OriginalSourceOwner<String,String>,rows:&mut semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvRows,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{
    if !read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock input Store revision is no longer current"))}
    text.authenticate_turn(effect)?;rows.advance_recorded(text.original()?,effect)
}
fn stock_ack_row<T>(read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],text:&mut semio_framework_value::retained_clone::OriginalSourceOwner<String,String>,rows:&mut semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvRows,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
    if !read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock input Store revision is no longer current"))}
    text.authenticate_turn(effect)?;rows.acknowledge_recorded(text.original()?,effect)
}
fn stock_extra(mut demand:RetirementDemand,extra:usize)->Result<RetirementDemand,ValueError>{demand.copy_bytes=demand.copy_bytes.checked_add(extra).ok_or_else(||ValueError::invariant("stock input receipt overflow"))?;Ok(demand)}
fn stock_header_bind<T>(read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],text:&mut semio_framework_value::retained_clone::OriginalSourceOwner<String,String>,packet:&mut semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvHeaderPacket,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
    if !read.captured_revision_is_current(revision){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("stock input Store revision is no longer current")),work:0}}
    if let Err(error)=text.authenticate_turn(effect){return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}}
    match text.original(){Ok(source)=>packet.bind(source,effect),Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}}
}
fn stock_header_advance<T>(read:&semio_os_kernel::os_store::snapshot_read::SnapshotRead<T>,revision:[u8;32],text:&mut semio_framework_value::retained_clone::OriginalSourceOwner<String,String>,packet:&mut semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvHeaderPacket,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(semio_s_artifact_sourcing_curation_transfer::import_cursor::StockHeaderPacketStep,RetainedCloneProgress),ValueError>{
    if !read.captured_revision_is_current(revision){return Err(ValueError::invariant("stock input Store revision is no longer current"))}
    text.authenticate_turn(effect)?;packet.advance(text.original()?,effect)
}
fn stock_funded(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,demand:RetirementDemand)->Result<bool,ValueError>{
    if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<demand.step_work(){return Ok(false)}effect.performed(demand.step_work())
}
fn stock_source_turn<R>(cx:&mut StepContext<'_>,step:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(R,RetainedCloneProgress),ValueError>)->Result<Option<R>,OriginalTurnFailure>{
    if cx.is_cancelled()||cx.should_yield(){return Ok(None)}
    let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|step(effect))? else{return Ok(None)};
    cx.consume_fuel(u64::try_from(work).map_err(|_|ValueError::invariant("stock source work overflow"))?);
    let(value,progress)=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(Some(value))
}
"""
law=r"""
#[test]
fn stock_paged_input_checks_live_store_and_closes_original_pages() {
    use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,close_original_effect_step};
    use semio_framework_value::{RetainedCloneGrant,paged::PagedBytes,retirement::controlled::ControlledRetirement};
    use semio_os_kernel::os_store::snapshot_read::{SnapshotRead,SnapshotReadRegistryHandle};
    let grant=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
    for case in 0..3 {
        let mut bytes=b"id,name\n1,".to_vec();bytes.extend(std::iter::repeat(b'a').take(245));
        if case==1{bytes.extend_from_slice(&[0xe2,0x28]);}else{bytes.extend_from_slice("€\n".as_bytes());}
        let expected=String::from_utf8(bytes.clone());
        let pages=PagedBytes::<8192>::try_from_slice(&bytes).unwrap();let pointer=pages.retained_bytes().contiguous_at(0).unwrap().as_ptr() as usize;
        let mut input=Some(ControlledRetirement::new(pages).unwrap_or_else(|_|panic!("paid page owner")));
        let registry=SnapshotReadRegistryHandle::new();let revision=[3;32];assert!(registry.publish_authority(7,revision));
        let root=std::sync::Arc::new(String::from("fixture Store root"));let lease=registry.try_issue(root.clone()).unwrap();let read=SnapshotRead::new_captured(root.clone(),lease,7,revision);let(_,index,generation)=read.lease_identity().unwrap();
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(941+case),Generation(1),grant,semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
        let mut reader=None;assert!(caller.turn(grant,|cx|NaturalPagedRead::admit(&mut input,&mut reader,cx)).unwrap());
        let mut admitted=None;let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};
        assert!(!caller.turn(denied,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|StockPagedUtf8::admit(&mut reader,&mut admitted,&read,revision,cx))).unwrap());assert_eq!(reader.as_ref().unwrap().position(),0);assert!(admitted.is_none());
        assert!(caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|StockPagedUtf8::admit(&mut reader,&mut admitted,&read,[9;32],cx))).is_err());assert!(reader.is_some()&&admitted.is_none());
        for _ in 0..64{if admitted.is_some(){break}caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|StockPagedUtf8::admit(&mut reader,&mut admitted,&read,revision,cx))).unwrap();}
        assert!(reader.is_none());let mut work=admitted.expect("paid original reader admission");
        if case==2{assert!(registry.publish_authority(8,revision));}
        let mut done=false;let mut refused=false;
        for _ in 0..10000 {
            match caller.turn(grant,|cx|cx.with_original_work_loan(4096,u64::MAX,|cx|work.drive(&read,revision,cx))){Ok(true)=>{done=true;break},Ok(false)=>{},Err(_)=>{refused=true;break}}
        }
        if case==0{assert!(done&&!refused);assert_eq!(work.text.original(),Some(expected.unwrap().as_str()));}else{assert!(refused&&!done);}
        caller.cancel().cancel_now();let mut returned=None;
        for _ in 0..64{if returned.is_some(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|work.return_pages(&mut returned,cx))).unwrap();}
        let mut pages=returned.expect("original page handback");assert_eq!(pages.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr() as usize,pointer);
        work.begin_close();for _ in 0..10000{if work.text_terminal_is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|{let demand=work.text_close_demand(cx.retained_grant().maximum_copy_bytes)?;close_original_effect_step(cx,demand,|effect|work.close_text(effect))?;Ok(())})).unwrap();}assert!(work.text_terminal_is_empty());
        for _ in 0..10000{if pages.terminal_is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=pages.next_demand(body)?;close_original_effect_step(cx,demand,|effect|pages.step(body,effect))?;Ok(())})).unwrap();}assert!(pages.terminal_is_empty());
        assert!(read.return_to_registry());let returned=registry.try_take(index,generation).unwrap().downcast::<String>().ok().unwrap();assert!(std::sync::Arc::ptr_eq(&root,&returned));assert!(registry.terminal_is_empty());caller.retire(grant);
    }
}
"""
anchor="    pub(super) fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{validate_source(self.binding,cx)}"
replacement=anchor+"\n    /// 🔐️ Verifies the reader still belongs to this original Source.\n    pub fn validate_context(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{self.validate(cx)}"
source=(ROOT/SOURCE).read_text()
if source.count(anchor)!=1:raise SystemExit("live reader context anchor changed")
print("Dry run: Source-context port and bounded stock UTF-8 consumer staged; no source files written.")
