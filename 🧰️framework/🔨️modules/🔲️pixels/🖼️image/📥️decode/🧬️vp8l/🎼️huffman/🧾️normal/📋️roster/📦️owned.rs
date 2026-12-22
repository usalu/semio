//! 📦️ Source-relative normal roster expansion with paid canonical lookups.
use std::mem::size_of;
use semio_framework_value::{ByteReadSource,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError};
use super::{NormalRosterError,NormalRosterState,NormalRosterSummary,NormalRosterTurn,VP8L_MAX_SYMBOLS};
use super::super::super::PrefixTable;

/// 🧵️ Retains only source offsets and token expansion state between turns.
pub(crate) struct OwnedRosterState { state: NormalRosterState, source_len:usize, alphabet:usize }
impl OwnedRosterState {
    /// 🎟️ Admits a source-relative roster without retaining borrowed inputs.
    pub(crate) fn admit(source_len:usize,start:usize,end:usize,alphabet:usize,max_tokens:usize,table:&impl PrefixTable,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,NormalRosterError>,ValueError>{
        if cancelled{return Ok(Err(NormalRosterError::Cancelled))}
        if start>end||source_len.checked_mul(8).is_none_or(|n|end>n)||alphabet==0||alphabet>VP8L_MAX_SYMBOLS||max_tokens==0||max_tokens>alphabet{return Ok(Err(NormalRosterError::Bounds))}
        if !table.ready()||table.active_symbols()==0||table.alphabet_size()!=19{return Ok(Err(NormalRosterError::MetaTree))}
        let bytes=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||!effect.performed(1)?{return Ok(Ok(None))}
        Ok(Ok(Some((Self{source_len,alphabet,state:NormalRosterState{position:start,end,clear:0,output:0,tokens_left:max_tokens,tokens:0,mode:0,depth:0,code:0,previous:8,value:0,remaining:0,extra_width:0,extra_used:0,extra:0,base:0,outcome:None}},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub(crate) fn position_bits(&self)->usize{self.state.position}
    pub(crate) fn demand<const N:usize>(&self,source:&semio_framework_value::paged::PagedBytes<N>,table:&impl PrefixTable)->Result<(RetirementDemand,u64),ValueError>{
        let s=&self.state;if s.mode==5{let(d,w,_)=table.prefix_demand(s.code,s.depth)?;return Ok((RetirementDemand{copy_bytes:size_of::<Self>().checked_add(d.copy_bytes).ok_or_else(||ValueError::invariant("VP8L roster copy quote overflow"))?,depth:d.depth.max(1),..d},w.checked_add(1).ok_or_else(||ValueError::invariant("VP8L roster work quote overflow"))?))}
        let read=matches!(s.mode,1|2|3)&&!(s.mode==1&&(s.tokens_left==0||table.single_symbol().is_some()))&&s.position<s.end;
        let work=if read{source.retained_bytes().get_source_work_demand(s.position/8)?.checked_add(1).ok_or_else(||ValueError::invariant("VP8L roster source work overflow"))?}else{1};
        Ok((RetirementDemand{copy_bytes:size_of::<Self>()+1,depth:if read{source.byte_read_depth(s.position/8)?.max(1)}else{1},..Default::default()},work))
    }
    /// ▶️ Pays one source bit, output byte, or canonical lookup.
    pub(crate) fn advance<const N:usize>(&mut self,source:&semio_framework_value::paged::PagedBytes<N>,table:&impl PrefixTable,destination:&mut [u8],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<NormalRosterTurn>,NormalRosterError>,ValueError>{
        if cancelled{return Ok(Err(NormalRosterError::Cancelled))}if source.len()!=self.source_len||destination.len()!=self.alphabet{return Ok(Err(NormalRosterError::Bounds))}if self.state.outcome.is_some(){return Ok(Ok(None))}
        let (d,work)=self.demand(source,table)?;let g=effect.grant();let items=if self.state.mode==5{table.prefix_demand(self.state.code,self.state.depth)?.2.checked_add(1).ok_or_else(||ValueError::invariant("VP8L roster item quote overflow"))?}else{1};if g.maximum_items<items||g.maximum_copy_bytes<d.copy_bytes||g.maximum_capacity_bytes<d.capacity_bytes||g.maximum_release_bytes<d.release_bytes||g.maximum_depth<d.depth||effect.remaining_work_units()?<work{return Ok(Ok(None))}
        let s=&mut self.state;
        if s.mode==5{if !effect.performed(1)?{return Ok(Ok(None))}let nested=RetainedCloneGrant{maximum_items:g.maximum_items-1,maximum_copy_bytes:g.maximum_copy_bytes-size_of::<Self>(),..g};let Some((token,mut progress))=table.prefix_paid(s.code,s.depth,&mut effect.nested(nested))? else{return Err(ValueError::invariant("funded VP8L roster prefix stalled"))};if !progress.fits(nested){return Err(ValueError::invariant("VP8L roster receipt exceeded its grant").with_retained_progress(progress))}progress.copied_items+=1;progress.copied_bytes+=size_of::<Self>();if let Some(token)=token{s.token(token)}else if s.depth==15{s.outcome=Some(Err(NormalRosterError::InvalidCode))}else{s.mode=2}return Ok(Ok(Some(NormalRosterTurn{progress,outcome:s.outcome})))}
        if !effect.performed(work)?{return Ok(Ok(None))}
        match s.mode{
            0 if s.clear<destination.len()=>{destination[s.clear]=0;s.clear+=1},
            0=>s.mode=1,
            1 if s.tokens_left==0||s.output==destination.len()=>s.outcome=Some(Ok(NormalRosterSummary{end_bit:s.position,written:s.output,tokens:s.tokens})),
            1 if table.single_symbol().is_some()=>s.token(table.single_symbol().unwrap()),
            1|2|3=>{if s.position>=s.end{s.outcome=Some(Err(NormalRosterError::Truncated))}else{let byte=source.byte_at(s.position/8).ok_or_else(||ValueError::invariant("paged VP8L roster source changed"))?;let bit=(byte>>(s.position%8))&1;s.position+=1;if s.mode==3{s.extra|=u16::from(bit)<<s.extra_used;s.extra_used+=1;if s.extra_used==s.extra_width{s.remaining=s.base+s.extra;if usize::from(s.remaining)>destination.len()-s.output{s.outcome=Some(Err(NormalRosterError::RepeatOverflow))}else{s.mode=4}}}else{s.code=(s.code<<1)|u32::from(bit);s.depth+=1;s.mode=5}}},
            4=>{destination[s.output]=s.value;s.output+=1;s.remaining-=1;if s.remaining==0{s.mode=1}},
            _=>return Err(ValueError::invariant("invalid VP8L roster mode")),
        }
        Ok(Ok(Some(NormalRosterTurn{progress:RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()},outcome:s.outcome})))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{RetainedCloneGrant,paged::PagedBytes,retained_clone::AuthoringWallet};
    struct Meta;
    impl PrefixTable for Meta {
        fn ready(&self)->bool{true} fn alphabet_size(&self)->usize{19} fn active_symbols(&self)->usize{2} fn single_symbol(&self)->Option<u16>{None}
        fn prefix_demand(&self,_:u32,_:usize)->Result<(RetirementDemand,u64,usize),ValueError>{Ok((RetirementDemand{copy_bytes:1,depth:1,..Default::default()},1,1))}
        fn prefix_paid(&self,code:u32,_:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Option<u16>,RetainedCloneProgress)>,ValueError>{if !effect.performed(1)?{return Ok(None)}Ok(Some((Some(if code==0{1}else{0}),RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})))}
    }
    #[test]
    fn detached_roster_pays_prefix_and_preserves_frontier_when_denied(){
        let mut source=PagedBytes::<8192>::try_from_slice(&[1]).unwrap();let mut destination=[255;2];let grant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:8192,maximum_depth:64};let mut wallet=AuthoringWallet::new(grant,10000);
        let(mut state,_)=wallet.run(grant,64,|e|OwnedRosterState::admit(1,0,2,2,2,&Meta,false,e)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let mut result=None;for _ in 0..32{let before=state.position_bits();let denied=wallet.run(grant,0,|e|state.advance(&source,&Meta,&mut destination,false,e)).unwrap().unwrap();assert!(denied.output.unwrap().unwrap().is_none());assert_eq!(state.position_bits(),before);let(_,work)=state.demand(&source,&Meta).unwrap();assert!(work<=64);if work>1{let saved=destination;let denied=wallet.run(grant,work-1,|e|state.advance(&source,&Meta,&mut destination,false,e)).unwrap().unwrap();assert!(denied.output.unwrap().unwrap().is_none());assert_eq!(state.position_bits(),before);assert_eq!(destination,saved)}let turn=wallet.run(grant,64,|e|state.advance(&source,&Meta,&mut destination,false,e)).unwrap().unwrap();assert!(turn.performed<=64);if let Some(outcome)=turn.output.unwrap().unwrap().unwrap().outcome{result=Some(outcome);break}}
        assert_eq!(result.unwrap().unwrap().end_bit,2);assert_eq!(destination,[0,1]);while !source.cold_retire_page(usize::MAX).unwrap().terminal{}
    }
}
