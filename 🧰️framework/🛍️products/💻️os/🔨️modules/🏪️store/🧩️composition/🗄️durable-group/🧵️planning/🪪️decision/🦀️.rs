//! 🪪️ Decision hashes consume the existing borrowed canonical producers and retire their paid bytes.
use super::*;
#[cfg(test)]
mod finite_work_law {
    use super::*;
    use semio_framework_value::native_encoding::{OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
    struct BoundedWork;
    impl OriginalWorkRecipient for BoundedWork {
        type Context<'turn,'source> = u64 where 'source:'turn;
        fn validate_context<'turn,'source>(&self,_:&u64)->Result<(),ValueError> where 'source:'turn {Ok(())}
        fn source_turn<'turn,'source>(&self,_:&u64)->Option<OriginalSourceTurnIdentity> where 'source:'turn {None}
        fn admits<'reply,'turn,'source>(&mut self,limit:&mut u64,quote:OriginalWorkQuote<'reply>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'reply> where 'source:'turn {quote.complete(Ok(observed.checked_add(additional).is_some_and(|total|total<=*limit)))}
        fn settle_partial<'reply,'turn,'source>(&mut self,_:&mut u64,check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn {check.complete(Ok(()))}
        fn recover_partial<'reply,'turn,'source>(&mut self,_:&mut u64,check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn {check.complete(Ok(()))}
    }
    #[test]
    fn decision_identity_close_respects_the_original_finite_work_source() {
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
        let mut owner=DurableDecisionIdentityV1::default();
        let mut observer=|_|true;
        let mut native=NativeEncodeControl::new(4096,&mut observer);
        let mut issuer=OriginalWorkAuthority::new(BoundedWork);
        let mut denied=0;
        let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|{
            let work=owner.next_close_work(grant.maximum_copy_bytes)?;
            Ok::<_,ValueError>(native.with_effect(grant,work,|_,effect|owner.close(effect))?.transpose()?.unwrap_or_default())
        })).unwrap().unwrap();
        assert_eq!(blocked,Default::default());
        assert!(!owner.ready());
        let mut budget=4096;
        let mut progressed=false;
        for _ in 0..128 {
            let step=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|{
                let work=owner.next_close_work(grant.maximum_copy_bytes)?;
                Ok::<_,ValueError>(native.with_effect(grant,work,|_,effect|owner.close(effect))?.transpose()?.unwrap_or_default())
            })).unwrap().unwrap();
            progressed|=step!=Default::default();
            if owner.ready(){break}
        }
        let actual=serde_json::json!({"progress":progressed,"terminal":owner.ready()});
        let expected:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️finite-controlled-work.json")).unwrap();
        assert_eq!(actual,expected);
    }
    #[test]
    fn encoded_controlled_close_uses_selected_finite_work() {
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
        let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new("decision bytes".to_owned()).unwrap();
        let mut observer=|_|true;
        let mut native=NativeEncodeControl::new(4096,&mut observer);
        let mut issuer=OriginalWorkAuthority::new(BoundedWork);
        let mut budget=4096;
        let mut progressed=false;
        for _ in 0..128 {
            let progress=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|close_controlled(native,grant,&mut owner))).unwrap().unwrap();
            progressed|=progress!=Default::default();
            if owner.terminal_is_empty(){break;}
        }
        let actual=serde_json::json!({"progress":progressed,"terminal":owner.terminal_is_empty()});
        let expected:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️finite-controlled-work.json")).unwrap();
        assert_eq!(actual,expected);
    }
}
fn close_controlled<T:semio_framework_value::retirement::RetireOwned>(native:&mut NativeEncodeControl<'_>,grant:RetainedCloneGrant,owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<T>)->Result<RetainedCloneProgress,ValueError>{
 let work=owner.next_computational_work(grant.maximum_copy_bytes)?;
 let turn=native.with_effect(grant,work,|_,effect|semio_os_store_read::settle_close_poll(owner.step(grant.maximum_copy_bytes,effect)))?;
 Ok(turn.transpose()?.map_or(Default::default(),|step|step.progress()))
}
#[derive(Default)]
pub struct DurableDecisionIdentityV1{json:DurableCanonicalOutputV1,bytes:Option<Vec<u8>>,hash:semio_framework_hash::Sha256,offset:usize,phase:u8,closing:Option<semio_framework_value::retirement::controlled::ControlledRetirement<DurablePlanningOutputV1>>}
impl DurableDecisionIdentityV1{
    pub fn witness(&self,body:usize)->String{format!("identity_phase={} json={} json_written={} json_total={} offset={} bytes={} closing={} close_work={:?}",self.phase,self.json.phase(),self.json.output.as_ref().map_or(0,Vec::len),self.json.length,self.offset,self.bytes.as_ref().map_or(0,Vec::len),self.closing.is_some(),self.closing.as_ref().map(|owner|owner.next_computational_work(body)))}
    pub fn initialized(&self)->bool{self.phase!=0}
    pub fn initialize(&mut self){self.phase=1;}
    pub fn ready(&self)->bool{self.phase==9&&self.bytes.is_none()&&self.closing.is_none()&&self.json.terminal_is_empty()}
    pub fn advance(&mut self,decision:&mut impl DurableDecisionSource,grant:RetainedCloneGrant,native:&mut NativeEncodeControl<'_>)->Result<RetainedCloneProgress,ValueError>{
        if self.ready(){return Ok(Default::default());}
        match self.phase{
            1|5=>{if self.phase==5&&self.json.terminal_is_empty(){return Ok(self.json.restart_empty(grant).unwrap_or_default());}let source=if self.phase==1{DurableBorrowedValue::Anchor(decision.fields().anchor)}else{decision_source(decision,true)};let receipt=self.json.advance(&source,DURABLE_OWNED_GROUP_STRUCTURAL_MAX_BYTES,grant,native)?;if self.json.ready(){self.phase+=1;}Ok(receipt)},
            2|6=>{let Some((bytes,receipt))=self.json.take(grant)else{return Ok(Default::default());};self.bytes=Some(bytes);self.phase+=1;Ok(receipt)},
            3|7=>{let demand=copy(1+size_of::<usize>()+size_of::<u8>());if !permit(demand,grant){return Ok(Default::default());}native.checkpoint()?;let bytes=self.bytes.as_ref().unwrap();let run=if self.offset<bytes.len(){let run=(bytes.len()-self.offset).min(grant.maximum_copy_bytes-size_of::<usize>()-size_of::<u8>()).clamp(1,DURABLE_CANONICAL_CHUNK_BYTES);self.hash.update(&bytes[self.offset..self.offset+run]);self.offset+=run;run}else{self.phase+=1;0};Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes+run.saturating_sub(1),..Default::default()})},
            4|8 if self.bytes.is_some()=>{let demand=RetirementDemand{capacity_bytes:64,..copy(size_of::<semio_framework_hash::Sha256>()+32+64+size_of::<String>()+size_of::<DurablePlanningOutputV1>()+size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<DurablePlanningOutputV1>>()+size_of::<usize>())};if !permit(demand,grant){return Ok(Default::default());}native.checkpoint()?;let mut text=[0u8;64];for(index,byte)in self.hash.clone().finalize().iter().enumerate(){const HEX:&[u8;16]=b"0123456789abcdef";text[2*index]=HEX[usize::from(byte>>4)];text[2*index+1]=HEX[usize::from(byte&15)];}native.admit_turn_capacity(grant.maximum_capacity_bytes)?;let hash=native.copy_text(std::str::from_utf8(&text).unwrap())?;if self.phase==4{decision.set_anchor_hash(hash);}else{decision.set_decision_hash(hash);}self.closing=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(DurablePlanningOutputV1::Pack(self.bytes.take().unwrap())).map_err(|(reason,_)|reason)?);self.hash=semio_framework_hash::Sha256::new();self.offset=0;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:64,..Default::default()})},
            4|8=>{let owner=self.closing.as_mut().unwrap();let receipt=close_controlled(native,grant,owner)?;if owner.terminal_is_empty(){self.closing=None;self.phase+=1;}Ok(receipt)},
            _=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"decision identity planner lost its frontier")),
        }
    }
    /// 🎟️ Quotes the selected decision identity close turn.
    pub fn next_close_work(&self,body:usize)->Result<u64,ValueError>{if !self.json.terminal_is_empty(){return Ok(1)}if let Some(owner)=self.closing.as_ref(){return owner.next_computational_work(body)}Ok(1)}
    pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{let grant=effect.grant();if !self.json.terminal_is_empty(){return close_canonical(&mut self.json,effect);}if let Some(owner)=self.closing.as_mut(){let receipt=semio_os_store_read::settle_close_poll(owner.step(grant.maximum_copy_bytes,effect))?.progress();if owner.terminal_is_empty(){self.closing=None;}return Ok(receipt);}let demand=copy(size_of::<DurablePlanningOutputV1>()+size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<DurablePlanningOutputV1>>()+size_of::<u8>());if !permit(demand,grant)||!effect.performed(1)?{return Ok(Default::default());}if let Some(bytes)=self.bytes.take(){self.closing=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(DurablePlanningOutputV1::Pack(bytes)).map_err(|(reason,_)|reason)?);}else{self.phase=9;}Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})}
}
