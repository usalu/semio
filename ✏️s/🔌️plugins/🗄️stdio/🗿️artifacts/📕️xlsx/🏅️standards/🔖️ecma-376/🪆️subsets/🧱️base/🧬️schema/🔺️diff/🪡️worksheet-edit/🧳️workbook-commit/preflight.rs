//! 🧵 Unified workbook source, candidate and original/Post preflight forwarding.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::*;
use semio_framework_value::{RetainedWorkPoll,native_decoding::NativeDecodeControl};use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::capture_metadata::{WorksheetMetadataDrive,WorksheetMetadataRejectionDrive};

impl WorkbookPhysicalCommit {
    /// 📐 Limits workbook path scanning to a body- and Work-admissible fixed turn.
    pub fn preflight_extent<S:WorkbookPartStorage,D:SparseDiffSource<Document=XmlDiff>+WorkbookPhysicalDiff>(&self,original:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64)->Result<usize,ValueError>{
        if self.stage()!=WorkbookCommitStage::Workbook{return Ok(maximum.min(usize::MAX as u64) as usize)}
        if maximum<2||body==0{return Ok(0)}
        let mut low=0usize;let mut high=body.min(64).min(maximum.saturating_sub(1).min(usize::MAX as u64) as usize);
        while low<high{
            let mid=low+(high-low+1)/2;let(demand,work)=self.quote(original,diff,mid)?;
            if demand.copy_bytes<=body&&work<=maximum{low=mid}else{high=mid-1}
        }
        Ok(low)
    }

    /// 📏 Quotes the one selected original, candidate or Post preflight action.
    pub fn preflight_quote<S:WorkbookPartStorage,D:SparseDiffSource<Document=XmlDiff>+WorkbookPhysicalDiff>(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,body:usize,maximum:u64,metadata:&WorksheetMetadataDrive,rejection:&WorksheetMetadataRejectionDrive)->Result<(RetirementDemand,u64),ValueError>{
        match self.stage(){
            WorkbookCommitStage::Diff=>self.source_quote(diff),
            WorkbookCommitStage::Candidate if self.candidate_is_ready()=>self.post_preflight_quote(original,post,body,maximum),
            WorkbookCommitStage::Candidate=>{let(_,demand,work)=self.candidate_view(metadata,rejection).candidate_preflight_quote(diff,body,maximum)?;Ok((demand,work))},
            _=>{
                let extent=self.preflight_extent(original,diff,body,maximum)?;
                if extent==0&&self.stage()==WorkbookCommitStage::Workbook{return Ok((RetirementDemand::default(),0))}
                self.quote(original,diff,extent)
            },
        }
    }

    /// 📦 Quotes item receipts for the selected workbook preflight action.
    pub fn preflight_item_demand<S:WorkbookPartStorage,D>(&self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,body:usize,maximum:u64,metadata:&WorksheetMetadataDrive,rejection:&WorksheetMetadataRejectionDrive)->Result<usize,ValueError>{
        if self.stage()==WorkbookCommitStage::Candidate{if self.candidate_is_ready(){self.post_preflight_item_demand(original,post,body,maximum)}else{self.candidate_view(metadata,rejection).candidate_preflight_item_demand(diff,body,maximum)}}else{Ok(1)}
    }

    /// 🎛 Quotes only a direct native control action; it does not borrow Post.
    pub fn preflight_control_demand<D>(&self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,metadata:&WorksheetMetadataDrive,rejection:&WorksheetMetadataRejectionDrive)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        if self.stage()!=WorkbookCommitStage::Candidate{return Ok(None)}
        if self.candidate_is_ready(){self.post_preflight_birth_quote(body)}else{self.candidate_view(metadata,rejection).candidate_control_demand(diff,body,maximum)}
    }

    /// 👶 Drives only the selected native birth or receiving control action.
    pub fn advance_preflight_control<D>(&mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,receiving:&mut NativeDecodeControl<'_>,metadata:&mut WorksheetMetadataDrive,rejection:&mut WorksheetMetadataRejectionDrive)->Result<(),ValueError>{
        if self.stage()!=WorkbookCommitStage::Candidate{return Err(changed())}
        if self.candidate_is_ready(){
            let(demand,_)=self.post_preflight_birth_quote(body)?.ok_or_else(changed)?;
            let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
            let poll=receiving.with_retirement::<_,ValueError>(grant,|retirement|retirement.with_original_close(|loan|Ok(self.post_preflight_birth(loan,grant))))?;
            if let RetainedWorkPoll::Complete(turn)=poll{turn.result.map_err(|error|error.into_value_error())?;}
            Ok(())
        }else{self.candidate_drive(metadata,rejection).advance_candidate_control(diff,body,maximum,receiving)}
    }

    /// ⏭ Drives or exactly recovers the selected complete preflight frontier.
    pub fn preflight_into<'r,S:WorkbookPartStorage,D:SparseDiffSource<Document=XmlDiff>+WorkbookPhysicalDiff>(&mut self,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool,metadata:&mut WorksheetMetadataDrive,rejection:&mut WorksheetMetadataRejectionDrive)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
        if recover&&!self.source.flight.idle(){return self.source_into(diff,body,maximum,effect,reply,true)}
        if recover&&self.post_preflight_pending(){
            let control=self.post_preflight_control();
            return if control.original_control{
                receiving.with_retirement::<_,ValueError>(effect.grant(),|retirement|retirement.with_original_close(|loan|self.post_preflight_into(original,post,body,maximum,effect,Some(loan),reply,true)))
            }else{self.post_preflight_into(original,post,body,maximum,effect,None,reply,true)}
        }
        match self.stage(){
            WorkbookCommitStage::Diff=>self.source_into(diff,body,maximum,effect,reply,recover),
            WorkbookCommitStage::Candidate if self.candidate_is_ready()=>{
                let control=self.post_preflight_control();if control.original_birth{return Err(changed())}
                if control.original_control{
                    receiving.with_retirement::<_,ValueError>(effect.grant(),|retirement|retirement.with_original_close(|loan|self.post_preflight_into(original,post,body,maximum,effect,Some(loan),reply,recover)))
                }else{self.post_preflight_into(original,post,body,maximum,effect,None,reply,recover)}
            },
            WorkbookCommitStage::Candidate=>self.candidate_drive(metadata,rejection).candidate_preflight_into(diff,body,maximum,effect,receiving,reply,recover),
            _ if recover=>Err(changed()),
            _=>{
                let extent=self.preflight_extent(original,diff,body,maximum)?;
                if extent==0&&self.stage()==WorkbookCommitStage::Workbook{return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))))}
                let(demand,work)=self.quote(original,diff,extent)?;
                if body<demand.copy_bytes||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))))}
                let turn=self.advance(original,diff,extent,effect);
                Ok(reply.complete(turn.result.map(|progress|RetainedDiffPreflightAdvance::Progress(progress.unwrap_or_default())).map_err(Into::into)))
            },
        }
    }

    /// 📩 Quotes metadata/receiver recovery that owns its own native preflight action.
    pub fn pending_preflight_close_demand(&self,metadata:&WorksheetMetadataDrive,rejection:&WorksheetMetadataRejectionDrive)->Option<RetirementDemand>{
        self.candidate_view(metadata,rejection).pending_candidate_close_demand()
    }

    /// 🛟 Recovers the already-open shared native candidate action during cancellation.
    pub fn recover_preflight_close(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>,metadata:&mut WorksheetMetadataDrive,rejection:&mut WorksheetMetadataRejectionDrive)->Result<RetainedCloneProgress,ValueError>{
        self.candidate_drive(metadata,rejection).recover_candidate_close(control)
    }
}
