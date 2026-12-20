//! 🪧️ Incremental interpolation of owned diagnostic inputs and list members.

use super::{number::DiagnosticNumber, RetainedDiagnosticList, RetainedDiagnosticPart, RetainedDiagnosticSpec};
use semio_framework_replication_mutation::MUTATION_MESSAGE_ENTRY_BYTES;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::{size_of, ManuallyDrop};

const RENDER_METADATA_BYTES: usize = 3 * size_of::<usize>() + size_of::<String>();
const RENDER_PLAN_WORK: u64 = 32;
const COUNT_DIGITS: usize = usize::MAX.ilog10() as usize + 1;

#[derive(Clone, Copy)]
struct DiagnosticListStats { count: usize, total: usize, joined_bytes: usize }

/// 📝️ Custody and rendering position for one rich diagnostic declaration.
pub(super) struct DiagnosticRender<const N: usize> {
    details: [ManuallyDrop<Option<String>>; N],
    target_indices: [Option<usize>; N],
    pub(super) detail_close: usize,
    pub(super) text_target: Option<RetainedDiagnosticList>,
    pub(super) number_target: Option<(u64, DiagnosticNumber)>,
    list: Option<DiagnosticListStats>,
    part: usize,
    list_fragment: usize,
    offset: usize,
}

impl<const N: usize> Default for DiagnosticRender<N> {
    fn default() -> Self {
        Self {
            details: std::array::from_fn(|_| ManuallyDrop::new(None)),
            target_indices: [None; N],
            detail_close: 0,
            text_target: None,
            number_target: None,
            list: None,
            part: 0,
            list_fragment: 0,
            offset: 0,
        }
    }
}

impl<const N: usize> DiagnosticRender<N> {
    pub(super) fn start_list(&mut self, count: usize, total: usize, joined_bytes: usize) {
        self.list = Some(DiagnosticListStats { count, total, joined_bytes });
    }

    pub(super) fn finish_target(&mut self, spec: RetainedDiagnosticSpec, slot: usize, value: String, address: &mut Vec<String>) {
        if spec.parts_len==0 {address.push(value);return;}
        if !spec.parts[..spec.parts_len].iter().any(|part| matches!(part, RetainedDiagnosticPart::Target(index) if *index == slot)) {
            *self.details[slot] = Some(value);
        } else {
            self.target_indices[slot] = Some(address.len());
            address.push(value);
        }
    }

    pub(super) fn close_slot(&self) -> Option<&ManuallyDrop<Option<String>>> {
        self.details.get(self.detail_close)
    }

    pub(super) fn close_slot_mut(&mut self) -> Option<&mut ManuallyDrop<Option<String>>> {
        self.details.get_mut(self.detail_close)
    }

    fn target<'a>(&'a self, index: usize, address: &'a [String]) -> Result<&'a str, ValueError> {
        if let Some(position) = self.target_indices[index] {
            return address.get(position).map(String::as_str).ok_or_else(|| ValueError::invariant("diagnostic target moved before rendering"));
        }
        self.details[index].as_deref().ok_or_else(|| ValueError::invariant("diagnostic detail missing before rendering"))
    }

    fn list_stats(&self) -> Result<DiagnosticListStats, ValueError> {
        self.list.ok_or_else(|| ValueError::invariant("diagnostic list missing before rendering"))
    }

    fn length(&self, spec: RetainedDiagnosticSpec, address: &[String]) -> Result<usize, ValueError> {
        let mut length = 0usize;
        for part in &spec.parts[..spec.parts_len] {
            let bytes = match *part {
                RetainedDiagnosticPart::Text(text) => text.len(),
                RetainedDiagnosticPart::Target(index) | RetainedDiagnosticPart::Detail(index) => self.target(index,address)?.len(),
                RetainedDiagnosticPart::ListCount => decimal_len(self.list_stats()?.count),
                RetainedDiagnosticPart::TotalCount => decimal_len(self.list_stats()?.total),
                RetainedDiagnosticPart::ListJoined => self.list_stats()?.joined_bytes,
            };
            length = length.checked_add(bytes).ok_or_else(render_limit)?;
        }
        if self.list.is_none() && length>MUTATION_MESSAGE_ENTRY_BYTES { return Err(render_limit()); }
        Ok(length)
    }

    fn with_fragment<R>(&self, part: RetainedDiagnosticPart, address: &[String], read: impl FnOnce(&str)->R) -> Result<R, ValueError> {
        match part {
            RetainedDiagnosticPart::Text(text) => Ok(read(text)),
            RetainedDiagnosticPart::Target(index) | RetainedDiagnosticPart::Detail(index) => Ok(read(self.target(index,address)?)),
            RetainedDiagnosticPart::ListCount => Ok(read_count(self.list_stats()?.count,read)),
            RetainedDiagnosticPart::TotalCount => Ok(read_count(self.list_stats()?.total,read)),
            RetainedDiagnosticPart::ListJoined => {
                if self.list_fragment%2==1 { return Ok(read(", ")); }
                Ok(read(address.get(self.list_fragment/2).map_or("",String::as_str)))
            }
        }
    }

    pub(super) fn demand(&self, spec: RetainedDiagnosticSpec, address: &[String], prepared: bool, body: usize, work: u64) -> Result<(RetirementDemand,u64), ValueError> {
        let fixed=RetirementDemand {copy_bytes:RENDER_METADATA_BYTES,depth:1,..Default::default()};
        if !prepared {
            return Ok((RetirementDemand {capacity_bytes:self.length(spec,address)?,..fixed},RENDER_PLAN_WORK));
        }
        if self.part>=spec.parts_len {return Ok((fixed,1));}
        let fragment=spec.parts[self.part];
        let overhead=match fragment {
            RetainedDiagnosticPart::ListCount|RetainedDiagnosticPart::TotalCount => COUNT_DIGITS as u64+1,
            _=>1,
        };
        let (bytes,ended)=self.with_fragment(fragment,address,|text| (window(text,self.offset,body,work.saturating_sub(overhead)),self.offset==text.len()))?;
        let work=if bytes>0||ended {overhead+bytes as u64} else {0};
        Ok((RetirementDemand {copy_bytes:fixed.copy_bytes+bytes,..fixed},work))
    }

    pub(super) fn advance(&mut self, spec: RetainedDiagnosticSpec, address: &[String], output: &mut Option<String>, quote: RetirementDemand) -> Result<bool, ValueError> {
        if output.is_none() {
            let mut text=String::new();
            text.try_reserve_exact(quote.capacity_bytes).map_err(|_| render_limit())?;
            *output=Some(text);
            return Ok(false);
        }
        if self.part>=spec.parts_len {return Ok(true);}
        let part=spec.parts[self.part];
        let offset=self.offset;
        let bytes=quote.copy_bytes-RENDER_METADATA_BYTES;
        let out=output.as_mut().ok_or_else(||ValueError::invariant("admitted diagnostic text backing is missing"))?;
        if bytes>out.capacity().saturating_sub(out.len()){return Err(ValueError::invariant("diagnostic render exceeded admitted backing"));}
        let consumed=self.with_fragment(part,address,|text| {
            out.push_str(&text[offset..offset+bytes]);
            offset+bytes==text.len()
        })?;
        if consumed {
            self.offset=0;
            if matches!(part,RetainedDiagnosticPart::ListJoined) && self.list_fragment+1<address.len().saturating_mul(2).saturating_sub(1) {
                self.list_fragment+=1;
            } else {
                self.part+=1;
                self.list_fragment=0;
            }
        } else {
            self.offset+=bytes;
        }
        Ok(false)
    }
}

fn window(text: &str, offset: usize, body: usize, maximum_work: u64) -> usize {
    let work=usize::try_from(maximum_work).unwrap_or(usize::MAX);
    let width=text[offset..].chars().next().map_or(0,char::len_utf8);
    if body==0||work<width {return 0;}
    let mut end=offset+text.len().saturating_sub(offset).min(body.max(width)).min(work).min(2048);
    while !text.is_char_boundary(end) {end-=1;}
    end-offset
}

fn decimal_len(count: usize) -> usize {
    count.checked_ilog10().map_or(1,|power| power as usize+1)
}

fn read_count<R>(mut count: usize, read: impl FnOnce(&str)->R) -> R {
    let mut buffer=[b'0';COUNT_DIGITS];
    let mut start=buffer.len()-1;
    loop {
        buffer[start]+= (count%10) as u8;
        count/=10;
        if count==0 {break;}
        start-=1;
    }
    read(std::str::from_utf8(&buffer[start..]).expect("decimal digits are UTF-8"))
}

fn render_limit() -> ValueError {
    ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic diagnostic exceeds its owned row bound")
}


use super::{native_child, RetainedDiagnosticPreparation, TextReadView, RETAINED_DIAGNOSTIC_NUMBER_BYTES};
use semio_framework_value::{RetainedAllocationEffect, RetirementPollExit, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};

const NUMBER_FORMAT_WORK:u64 = 2*RETAINED_DIAGNOSTIC_NUMBER_BYTES as u64+16;
const TARGET_TRANSFER_BYTES:usize = size_of::<Option<usize>>()+size_of::<usize>();

impl<const N: usize> RetainedDiagnosticPreparation<N> {
    pub(super) fn finish_target(&mut self, value: String) {
        let address=self.address.as_mut().expect("owned diagnostic address backing");
        let spec=self.spec.expect("started diagnostic");
        self.render.finish_target(spec,self.phase,value,address);
        self.phase+=1;
    }

    pub(super) fn text_target_demand(&self, source:TextReadView<'_>, body:usize, work:u64) -> Result<RetirementDemand,ValueError> {
        if source.len()>MUTATION_MESSAGE_ENTRY_BYTES {return Err(render_limit());}
        let Some(list)=self.render.text_target.as_ref() else {
            return Ok(RetirementDemand {copy_bytes:size_of::<Option<RetainedDiagnosticList>>()+1,depth:1,..Default::default()});
        };
        if list.is_done(){
            let mut demand=list.take_single_demand()?;
            demand.copy_bytes+=TARGET_TRANSFER_BYTES+1;
            return Ok(demand);
        }
        let mut demand=list.demand(list.needs_source().then_some(source),body,work.saturating_sub(1))?;
        demand.copy_bytes+=1;
        Ok(demand)
    }

    pub(super) fn text_target_work(&self, source:TextReadView<'_>, body:usize, work:u64) -> Result<u64,ValueError> {
        match self.render.text_target.as_ref(){
            None=>Ok(1),
            Some(list) if list.is_done()=>Ok(2),
            Some(list)=>Ok(match list.work_demand(list.needs_source().then_some(source),body,work.saturating_sub(1))? {0=>0,units=>units+1}),
        }
    }

    pub(super) fn advance_text_target(&mut self,source:TextReadView<'_>,body:usize,maximum_work:u64,effect:&mut RetainedAllocationEffect<'_>,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
        let grant=effect.grant();
        let demand=self.text_target_demand(source,body,maximum_work)?;
        let Some(list)=self.render.text_target.as_mut() else {
            self.render.text_target=Some(RetainedDiagnosticList::new(1));
            *work=1;
            return self.receipt(RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},grant,false).map_err(Into::into);
        };
        if list.is_done(){
            let (value,mut progress)=list.take_single(grant)?.ok_or_else(||ValueError::invariant("admitted text target transfer did not settle"))?;
            self.render.text_target=None;
            self.finish_target(value);
            progress.copied_bytes+=TARGET_TRANSFER_BYTES+1;
            *work=2;
            return self.receipt(progress,grant,false).map_err(Into::into);
        }
        let source=list.needs_source().then_some(source);
        let step=native_child(effect,work,|effect,reply|list.advance_into(source,body,maximum_work-1,&mut effect.nested(RetainedCloneGrant {maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant}),reply))??;
        let mut progress=step.progress();
        progress.copied_items=progress.copied_items.max(1);
        progress.copied_bytes+=1;
        self.receipt(progress,grant,false).map_err(Into::into)
    }

    pub(super) fn number_target_demand(&self, value:f64)->Result<RetirementDemand,ValueError>{
        if let Some((bits,number))=&self.render.number_target {
            if *bits!=value.to_bits(){return Err(ValueError::invariant("diagnostic number authority changed"));}
            let bytes=number.as_str().len();
            return Ok(RetirementDemand {copy_bytes:size_of::<String>()+TARGET_TRANSFER_BYTES+bytes,capacity_bytes:bytes,depth:1,..Default::default()});
        }
        Ok(RetirementDemand {copy_bytes:size_of::<Option<(u64,DiagnosticNumber)>>()+1,depth:1,..Default::default()})
    }

    pub(super) fn number_target_work(&self,value:f64)->Result<u64,ValueError>{
        let demand=self.number_target_demand(value)?;
        Ok(if self.render.number_target.is_none(){NUMBER_FORMAT_WORK}else{3*demand.capacity_bytes as u64+16})
    }

    pub(super) fn advance_number_target(&mut self,value:f64,grant:RetainedCloneGrant,demand:RetirementDemand,units:u64,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
        *work=u128::from(units);
        let mut progress=RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
        if let Some((_,number))=&self.render.number_target {
            let mut text=String::new();
            text.try_reserve_exact(demand.capacity_bytes).map_err(|_|render_limit())?;
            text.push_str(number.as_str());
            progress.retained_capacity_bytes=text.capacity();
            self.finish_target(text);
            self.render.number_target=None;
        }else{
            self.render.number_target=Some((value.to_bits(),DiagnosticNumber::render(value).map_err(|_|ValueError::invariant("diagnostic number exceeds its display bound"))?));
        }
        self.receipt(progress,grant,false).map_err(Into::into)
    }
}
