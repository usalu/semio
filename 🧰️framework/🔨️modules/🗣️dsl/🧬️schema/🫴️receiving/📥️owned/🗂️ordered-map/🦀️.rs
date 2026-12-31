//! 🗂️ Sorts owned map rows in bounded turns and fills fresh fixed pages without replacing a durable map.
use super::*;
use semio_framework_value::{sort::{HeapSortCursor, HeapSortWork}, retained_clone::ordered_map::{RetainedOrderedMap, RETAINED_ORDERED_MAP_PAGE_CAPACITY}};
use std::{cmp::Ordering, mem::size_of};

pub struct OrderedMapReceiving<V: DslOwnedReceivingField + Sync> {
    source: OwnedSlot<FieldValue>, current: OwnedSlot<FieldValue>, key: OwnedSlot<String>, value: OwnedSlot<V>,
    output: OwnedSlot<RetainedOrderedMap<String,V>>, child: OwnedReceivingSlot<V>, sort: Option<HeapSortCursor>,
    length: usize, index: usize, compared: usize, phase: u8, closing: bool, failed: bool,
}
impl<V: DslOwnedReceivingField + Sync> Default for OrderedMapReceiving<V> {
    fn default() -> Self { Self { source: Default::default(), current: Default::default(), key: Default::default(), value: Default::default(), output: Default::default(), child: OwnedReceivingSlot::new(), sort: None, length: 0, index: 0, compared: 0, phase: 0, closing: false, failed: false } }
}
impl<V: DslOwnedReceivingField + Sync> DslOwnedReceivingField for RetainedOrderedMap<String,V> {
    type Cursor = OrderedMapReceiving<V>;
    fn receiving_cursor() -> Self::Cursor { Self::Cursor::default() }
}
impl<V: DslOwnedReceivingField + Sync> OrderedMapReceiving<V> {
    fn rows(&self) -> Result<&Vec<(String,FieldValue)>,ValueError> { match self.source.value.as_ref() { Some(FieldValue::Map(rows)) => Ok(rows), _ => Err(invariant()) } }
    fn pair_demand(&self, left: usize, right: usize, body: usize) -> Result<usize,ValueError> {
        let rows = self.rows()?; let a = &rows.get(left).ok_or_else(invariant)?.0; let b = &rows.get(right).ok_or_else(invariant)?.0;
        Ok(a.len().min(b.len()).saturating_sub(self.compared).min(body.max(1)))
    }
    fn compare(&mut self, left: usize, right: usize, bytes: usize) -> Result<Option<Ordering>,ValueError> {
        let rows = self.rows()?; let a = &rows.get(left).ok_or_else(invariant)?.0; let b = &rows.get(right).ok_or_else(invariant)?.0;
        let end = self.compared.saturating_add(bytes).min(a.len().min(b.len()));
        let order = a.as_bytes()[self.compared..end].cmp(&b.as_bytes()[self.compared..end]);
        let complete = !order.is_eq() || end == a.len().min(b.len());
        let result = complete.then(|| order.then_with(|| a.len().cmp(&b.len())));
        self.compared = if complete { 0 } else { end }; Ok(result)
    }
    fn directory_bytes(&self) -> Result<usize,ValueError> {
        self.length.div_ceil(RETAINED_ORDERED_MAP_PAGE_CAPACITY).checked_mul(size_of::<Vec<(String,V)>>()).filter(|bytes| *bytes <= isize::MAX as usize).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "ordered map page directory exceeds its addressable extent"))
    }
    fn selected(&mut self, source: &mut Option<FieldValue>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OwnedPoll {
        if self.failed || self.closing { return done(effect,Err(invariant().into())); }
        if self.phase == 11 { return idle(effect); }
        let d = match self.demands(source,body) { Ok(d) => d, Err(error) => return done(effect,Err(error.into())) };
        if !admits(effect,d) { return idle(effect); }
        let g = effect.grant();
        match self.phase {
            1 => {
                if let Err(error)=perform(effect){return done(effect,Err(error.into()))}
                let result = (|| {
                    let mut cursor=self.sort.ok_or_else(invariant)?;
                    let observed=match cursor.next(){
                        HeapSortWork::Compare{left,right}=>match self.compare(left,right,d.copy_bytes.saturating_sub(size_of::<HeapSortCursor>()+size_of::<usize>()))?{Some(order)=>Some(order),None=>return Ok(receipt(d))},
                        HeapSortWork::Swap{left,right}=>{let Some(FieldValue::Map(rows))=self.source.value.as_mut()else{return Err(invariant())};rows.swap(left,right);None},
                        HeapSortWork::Advance=>None,
                        HeapSortWork::Complete=>{self.phase=2;return Ok(receipt(d))},
                    };
                    cursor.advance(observed).map_err(|_|invariant())?;self.sort=Some(cursor);Ok(receipt(d))
                })().map_err(|error| semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary::from(error.with_retained_progress(receipt(d))));
                return done(effect,result);
            },
            2 if self.index.saturating_add(1)<self.length => {
                if let Err(error) = perform(effect) { return done(effect,Err(error.into())); }
                let result = (|| {
                    if let Some(order) = self.compare(self.index,self.index.saturating_add(1),d.copy_bytes.saturating_sub(2*size_of::<usize>()))? {
                        if order == Ordering::Equal { return Err(invalid()); }
                        self.index += 1;
                    }
                    Ok(receipt(d))
                })().map_err(|error| semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary::from(error.with_retained_progress(receipt(d))));
                return done(effect,result);
            },
            4 if self.output.value.is_none() => return local(effect,d,|| { *self.output.value=Some(RetainedOrderedMap::default()); Ok(()) }),
            5 => {
                if let Err(error) = perform(effect) { return done(effect,Err(error.into())); }
                let result = (|| {
                    let map = self.output.value.as_mut().ok_or_else(invariant)?;
                    if effect.actual().is_some() { return Err(invariant()); }
                    *effect.actual() = Some(0);
                    let pages = self.length.div_ceil(RETAINED_ORDERED_MAP_PAGE_CAPACITY);
                    map.pages.try_reserve_exact(pages).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"ordered map directory allocation refused"))?;
                    let capacity = map.pages.capacity().saturating_mul(size_of::<Vec<(String,V)>>()); *effect.actual()=Some(capacity);
                    self.phase=6; Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:capacity,..Default::default()})
                })().map_err(|error| semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary::from(error.with_retained_progress(receipt(metadata::<()>())))); return done(effect,result);
            },
            6 if self.index < self.length && self.output.value.as_ref().is_some_and(|map|map.pages.last().is_none_or(|page|page.len()==RETAINED_ORDERED_MAP_PAGE_CAPACITY)) => {
                if let Err(error)=perform(effect){return done(effect,Err(error.into()))} let result=(||{let map=self.output.value.as_mut().ok_or_else(invariant)?; if effect.actual().is_some(){return Err(invariant())} *effect.actual()=Some(0); let mut page=Vec::new(); page.try_reserve_exact(RETAINED_ORDERED_MAP_PAGE_CAPACITY).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"ordered map page allocation refused"))?; let capacity=page.capacity().saturating_mul(size_of::<(String,V)>()); *effect.actual()=Some(capacity); map.pages.push(page); Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:capacity,..Default::default()})})().map_err(|error| semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary::from(error.with_retained_progress(receipt(metadata::<()>())))); return done(effect,result);
            },
            7 if !self.child.is_ready()=>{let poll=self.child.advance_local(&mut self.current.value,body,&mut effect.nested(child_grant(g)));return settle(effect,poll)},
            8 if self.value.value.is_none()=>{let poll=self.child.take_into(&mut self.value.value,&mut effect.nested(child_grant(g)));return settle(effect,normal(poll))},
            9 if !self.child.terminal_is_empty()=>{let poll=self.child.close_step(&mut effect.nested(child_grant(g)));return settle(effect,receiving(poll))},
            9 if !self.current.terminal_is_empty()=>{let poll=self.current.close_step(effect);return settle(effect,receiving(poll))},
            10 if !self.source.terminal_is_empty()=>{let poll=self.source.close_step(effect);return settle(effect,receiving(poll))},
            _=>{}
        }
        local(effect,d,|| {
            match self.phase {
                0 => { self.length=match source.as_ref(){Some(FieldValue::Map(rows))=>rows.len(),_=>return Err(invalid())}; *self.source.value=source.take(); self.sort=Some(HeapSortCursor::new(self.length)); self.phase=1; },
                2 => { self.index=0; self.phase=4; },
                4 => self.phase=5,
                6 => { if self.index==self.length{self.phase=10;}else{if !self.current.terminal_is_empty()||!self.key.terminal_is_empty(){return Err(invariant())}let Some(FieldValue::Map(rows))=self.source.value.as_mut()else{return Err(invariant())};let (key,value)=rows.get_mut(self.index).ok_or_else(invariant)?;*self.key.value=Some(std::mem::take(key));*self.current.value=Some(std::mem::replace(value,FieldValue::Absent));self.phase=7;} },
                7=>self.phase=8, 8=>self.phase=9,
                9=>{let key=self.key.value.take().ok_or_else(invariant)?;let value=self.value.value.take().ok_or_else(invariant)?;let map=self.output.value.as_mut().ok_or_else(invariant)?;let page=map.pages.last_mut().ok_or_else(invariant)?;page.push((key,value));map.len+=1;self.index+=1;self.child=OwnedReceivingSlot::new();self.phase=6;},
                10=>self.phase=11, _=>return Err(invariant()),
            } Ok(())
        })
    }
}
impl<V: DslOwnedReceivingField + Sync> OwnedFieldReceiving<RetainedOrderedMap<String,V>> for OrderedMapReceiving<V> {
    fn demands(&self,_:&Option<FieldValue>,body:usize)->Result<RetirementDemand,ValueError>{
        if self.failed||self.closing{return Err(invariant())}
        match self.phase {
            0=>Ok(RetirementDemand{copy_bytes:2*size_of::<Option<FieldValue>>()+size_of::<HeapSortCursor>(),depth:1,..Default::default()}),
            1=>{let base=size_of::<HeapSortCursor>()+size_of::<usize>();let copy=match self.sort.ok_or_else(invariant)?.next(){HeapSortWork::Compare{left,right}=>base.saturating_add(self.pair_demand(left,right,body.saturating_sub(base))?),HeapSortWork::Swap{..}=>base.saturating_add(2*size_of::<(String,FieldValue)>()),_=>base};Ok(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})},
            2 if self.index.saturating_add(1)<self.length=>{let base=2*size_of::<usize>();Ok(RetirementDemand{copy_bytes:base.saturating_add(self.pair_demand(self.index,self.index.saturating_add(1),body.saturating_sub(base))?),depth:1,..Default::default()})},
            4 if self.output.value.is_none()=>Ok(RetirementDemand{copy_bytes:size_of::<RetainedOrderedMap<String,V>>()+size_of::<Option<RetainedOrderedMap<String,V>>>(),depth:1,..Default::default()}),
            5=>Ok(RetirementDemand{copy_bytes:size_of::<Vec<Vec<(String,V)>>>(),capacity_bytes:self.directory_bytes()?,depth:1,..Default::default()}),
            6 if self.index<self.length&&self.output.value.as_ref().is_some_and(|map|map.pages.last().is_none_or(|page|page.len()==RETAINED_ORDERED_MAP_PAGE_CAPACITY))=>Ok(RetirementDemand{copy_bytes:size_of::<Vec<(String,V)>>(),capacity_bytes:RETAINED_ORDERED_MAP_PAGE_CAPACITY.checked_mul(size_of::<(String,V)>()).ok_or_else(invariant)?,depth:1,..Default::default()}),
            6 if self.index<self.length=>Ok(RetirementDemand{copy_bytes:size_of::<(String,FieldValue)>()+size_of::<Option<String>>()+size_of::<Option<FieldValue>>(),depth:1,..Default::default()}),
            7 if !self.child.is_ready()=>self.child.demands(&self.current.value,body).and_then(nested),
            8 if self.value.value.is_none()=>nested(nested(metadata::<V>())?),
            9 if !self.child.terminal_is_empty()=>self.child.close_demands(body).and_then(nested),
            9 if !self.current.terminal_is_empty()=>self.current.close_demands(body),
            9=>Ok(RetirementDemand{copy_bytes:size_of::<(String,V)>()+size_of::<Option<String>>()+size_of::<Option<V>>()+size_of::<usize>(),depth:1,..Default::default()}),
            10 if !self.source.terminal_is_empty()=>self.source.close_demands(body),
            11=>Ok(Default::default()), _=>Ok(metadata::<()>()),
        }
    }
    fn select_advance(&self,source:&Option<FieldValue>,body:usize,maximum:u64)->Result<OwnedAdvanceSelection,ValueError>{
        if self.failed||self.closing{return Err(invariant())}let local=|work|Ok(OwnedAdvanceSelection::Local{work});
        match self.phase{7 if !self.child.is_ready()=>self.child.select_advance(&self.current.value,body,maximum),8 if self.value.value.is_none()=>local(self.child.take_work_demand()?),9 if !self.child.terminal_is_empty()=>local(self.child.close_work_demand(body)?),9 if !self.current.terminal_is_empty()=>local(self.current.close_work_demand(body)?),10 if !self.source.terminal_is_empty()=>local(self.source.close_work_demand(body)?),11=>local(0),_=>{let _=source;local(1)}}
    }
    fn advance_nested(&mut self,_:&mut Option<FieldValue>,native:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum:u64,g:RetainedCloneGrant)->OwnedPoll{if self.failed||self.closing||self.phase!=7||self.child.is_ready(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invariant().into()),work:0})}let poll=self.child.advance_nested(&mut self.current.value,native,witness,body,maximum,child_grant(g));poison(&mut self.failed,&poll);poll}
    fn recovery_pending(&self)->bool{self.child.recovery_pending()}
    fn recover_pending(&mut self,control:&mut crate::NativeRetirementDecodeControl<'_, '_>)->OwnedPoll{self.child.recover_pending(control)}
    fn advance_local(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{let poll=self.selected(source,body,effect);poison(&mut self.failed,&poll);poll}
    fn is_ready(&self)->bool{!self.closing&&!self.failed&&self.phase==11&&self.output.value.is_some()}
    fn take_into(&mut self,output:&mut Option<RetainedOrderedMap<String,V>>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake{if !self.is_ready(){return done(effect,Err(invariant()))}move_into(&mut self.output.value,output,effect)}
    fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if !self.closing{return Ok(metadata::<()>())}if !self.child.terminal_is_empty(){return self.child.close_demands(body).and_then(nested)}if !self.current.terminal_is_empty(){return self.current.close_demands(body)}if !self.key.terminal_is_empty(){return self.key.close_demands(body)}if !self.value.terminal_is_empty(){return self.value.close_demands(body)}if !self.output.terminal_is_empty(){return self.output.close_demands(body)}self.source.close_demands(body)}
    fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if self.terminal_is_empty(){return Ok(0)}if !self.closing{return Ok(1)}if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}if !self.current.terminal_is_empty(){return self.current.close_work_demand(body)}if !self.key.terminal_is_empty(){return self.key.close_work_demand(body)}if !self.value.terminal_is_empty(){return self.value.close_work_demand(body)}if !self.output.terminal_is_empty(){return self.output.close_work_demand(body)}self.source.close_work_demand(body)}
    fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OwnedClose{if self.terminal_is_empty(){return idle(effect)}let g=effect.grant();let d=match self.close_demands(g.maximum_copy_bytes){Ok(d)=>d,Err(error)=>return done(effect,Err(error.into()))};if !admits(effect,d){return idle(effect)}if !self.closing{return local_close(effect,d,||{self.closing=true;Ok(())})}if !self.child.terminal_is_empty(){let poll=self.child.close_step(&mut effect.nested(child_grant(g)));return settle(effect,poll)}if !self.current.terminal_is_empty(){return self.current.close_step(effect)}if !self.key.terminal_is_empty(){return self.key.close_step(effect)}if !self.value.terminal_is_empty(){return self.value.close_step(effect)}if !self.output.terminal_is_empty(){return self.output.close_step(effect)}self.source.close_step(effect)}
    fn terminal_is_empty(&self)->bool{self.child.terminal_is_empty()&&self.current.terminal_is_empty()&&self.key.terminal_is_empty()&&self.value.terminal_is_empty()&&self.output.terminal_is_empty()&&self.source.terminal_is_empty()}
}
