//! 📤 A bounded natural-text projection of a resident original TXT snapshot.
use crate::TxtSnapshot;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,retained_clone_grant_admits}};
use std::{mem::size_of,sync::Arc};

#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Bind,Select,Line,Separator,Done}
fn changed()->ValueError{ValueError::invariant("TXT natural output changed its original source or issuer")}

pub(super) struct TxtNaturalOutput{source:Option<usize>,issuer:Option<OriginalSourceTurnIssuerIdentity>,phase:Phase,line:usize,offset:usize}
impl Default for TxtNaturalOutput{fn default()->Self{Self{source:None,issuer:None,phase:Phase::Bind,line:0,offset:0}}}
impl TxtNaturalOutput{
    pub(super) fn quote(&self,source:&Arc<TxtSnapshot>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.source.is_some_and(|prior|prior!=Arc::as_ptr(source) as usize){return Err(changed())}
        if maximum==0{return Ok((RetirementDemand::default(),0))}
        let metadata=match self.phase{Phase::Bind=>size_of::<Option<usize>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+size_of::<Phase>(),Phase::Select=>size_of::<Phase>(),Phase::Line=>size_of::<usize>()+size_of::<Phase>(),Phase::Separator=>2*size_of::<usize>()+size_of::<Phase>(),Phase::Done=>return Ok((RetirementDemand::default(),0))};
        let available=body.saturating_sub(metadata).min(maximum.saturating_sub(1).min(usize::MAX as u64) as usize);
        let bytes=match self.phase{Phase::Line=>source.lines.get(self.line).ok_or_else(changed)?.len().saturating_sub(self.offset).min(available),Phase::Separator=>source.line_ending.as_str().len().saturating_sub(self.offset).min(available),_=>0};
        Ok((RetirementDemand{copy_bytes:metadata+bytes,depth:1,..Default::default()},bytes as u64+1))
    }

    pub(super) fn advance(&mut self,source:&Arc<TxtSnapshot>,output:&mut [u8],body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(usize,RetainedCloneProgress)>>{
        let before=effect.performed_work();let result=(||{
            let issuer=effect.work_source_turn().ok_or_else(changed)?.issuer();
            if self.source.is_some_and(|prior|prior!=Arc::as_ptr(source) as usize)||self.issuer.is_some_and(|prior|prior!=issuer){return Err(changed())}
            if self.phase==Phase::Done{return Ok(None)}
            let metadata=match self.phase{Phase::Bind=>size_of::<Option<usize>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+size_of::<Phase>(),Phase::Select=>size_of::<Phase>(),Phase::Line=>size_of::<usize>()+size_of::<Phase>(),Phase::Separator=>2*size_of::<usize>()+size_of::<Phase>(),Phase::Done=>0};
            let limit=body.min(effect.grant().maximum_copy_bytes).min(output.len().saturating_add(metadata));
            let(d,work)=self.quote(source,limit,effect.remaining_work_units()?)?;
            if work==0||limit<d.copy_bytes||!retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(None)}
            if matches!(self.phase,Phase::Line|Phase::Separator)&&d.copy_bytes==metadata {
                let left=if self.phase==Phase::Line{source.lines.get(self.line).ok_or_else(changed)?.len().saturating_sub(self.offset)}else{source.line_ending.as_str().len().saturating_sub(self.offset)};
                if left!=0{return Ok(None)}
            }
            if !effect.performed(work)?{return Ok(None)}
            let mut written=0;
            match self.phase{
                Phase::Bind=>{self.source=Some(Arc::as_ptr(source) as usize);self.issuer=Some(issuer);self.phase=Phase::Select},
                Phase::Select=>{self.phase=if source.lines.is_empty(){if source.trailing_newline{Phase::Separator}else{Phase::Done}}else{Phase::Line}},
                Phase::Line=>{
                    let line=source.lines.get(self.line).ok_or_else(changed)?.as_bytes();written=d.copy_bytes-metadata;
                    if written!=0{output[..written].copy_from_slice(&line[self.offset..self.offset+written]);self.offset+=written}
                    if self.offset==line.len(){self.offset=0;self.phase=if self.line+1<source.lines.len()||source.trailing_newline{Phase::Separator}else{Phase::Done}}
                },
                Phase::Separator=>{
                    let separator=source.line_ending.as_str().as_bytes();written=d.copy_bytes-metadata;
                    if written!=0{output[..written].copy_from_slice(&separator[self.offset..self.offset+written]);self.offset+=written}
                    if self.offset==separator.len(){self.offset=0;self.line+=1;self.phase=if self.line<source.lines.len(){Phase::Line}else{Phase::Done}}
                },
                Phase::Done=>return Ok(None),
            }
            Ok(Some((written,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    pub(super) fn done(&self)->bool{self.phase==Phase::Done}
    pub(super) fn close_quote(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<usize>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+size_of::<Phase>()+2*size_of::<usize>(),depth:1,..Default::default()}}
    pub(super) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if self.source.is_none(){return Ok(None)}
            if effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return Err(changed())}
            let d=self.close_quote();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
            self.source=None;self.issuer=None;self.phase=Phase::Bind;self.line=0;self.offset=0;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    pub(super) fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.issuer.is_none()&&self.phase==Phase::Bind}
}

impl Drop for TxtNaturalOutput{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"TXT natural output retains its original snapshot")}}

#[cfg(test)]
mod tests{
    use super::*;
    use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    #[test]
    fn original_source_emits_bounded_pages_without_changing_snapshot(){
        let stock=OriginalWorkFixture::stock();
        for input in ["", "α🙂\n\n漢字\n", "one\r\né🙂\r\ntail"]{
            let mut scope=OriginalWorkFixture::hosted(1<<44);
            let original=Arc::new(TxtSnapshot::from_body(input));let address=Arc::as_ptr(&original);
            let source=original;let mut cursor=TxtNaturalOutput::default();let mut result=Vec::new();
            let denied=RetainedCloneGrant{maximum_items:0,..stock};
            scope.turn(denied,|cx|{
                let demand=cursor.quote(&source,128,u64::MAX)?.0;
                semio_framework_job::close_original_source_effect_step(cx,demand,|effect|{
                    let mut page=[0u8;1];let turn=cursor.advance(&source,&mut page,128,effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|value|RetainedCloneStep::Progress(value.map_or_else(Default::default,|(_,progress)|progress))),work:turn.work})
                })?;Ok(())
            }).unwrap();
            assert_eq!(Arc::as_ptr(&source),address);
            for _ in 0..10000{
                if cursor.done(){break}
                let demand=cursor.quote(&source,128,u64::MAX).unwrap().0;let mut page=[0u8;1];let mut written=0;
                scope.turn(stock,|cx|{
                    semio_framework_job::close_original_source_effect_step(cx,demand,|effect|{
                        let turn=cursor.advance(&source,&mut page,128,effect);
                        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|value|match value{Some((count,progress))=>{written=count;RetainedCloneStep::Progress(progress)},None=>RetainedCloneStep::Progress(Default::default())}),work:turn.work})
                    })?;Ok(())
                }).unwrap();
                result.extend_from_slice(&page[..written]);
            }
            assert!(cursor.done());assert_eq!(result,input.as_bytes());
            let demand=cursor.close_quote();
            scope.turn(stock,|cx|{
                semio_framework_job::close_original_source_effect_step(cx,demand,|effect|{
                    let turn=cursor.close(effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())),work:turn.work})
                })?;Ok(())
            }).unwrap();
            assert!(cursor.terminal_is_empty());assert_eq!(Arc::as_ptr(&source),address);
            scope.finish();
        }
    }
}
