//! 📨️ Funded, source-bound MCP backbone response capture.
use semio_framework::kernel::{BackboneEffectOrigin,Effect,MessageEndpoint};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

/// 📦️ A retained backbone message and its inseparable scoped origin.
#[derive(semio_framework_value::RetireOwned)]
pub struct McpOwnedBackboneMessage { pub bytes: Vec<u8>, pub origin: Option<BackboneEffectOrigin> }

/// 🚫️ Refusal retains the private copy and never consumes the source.
#[derive(Debug)]
pub enum McpBackboneCaptureError { Source, Capacity, Incomplete, Stopped, Authority(ValueError) }
impl From<ValueError> for McpBackboneCaptureError { fn from(error:ValueError)->Self { Self::Authority(error) } }

/// 🧵️ Copies one borrowed effect into private custody under bounded original grants.
#[derive(semio_framework_value::RetireOwned)]
pub struct McpBackboneCapture {
    effect_address: usize, actor_address: usize, actor_length: usize, uri_address: usize, uri_length: usize, address: usize, length: usize, origin: Option<BackboneEffectOrigin>, limit: usize, bytes: Vec<u8>, reserved: bool, stopped: bool, last_items: usize, last_bytes: usize, last_capacity: usize,
}
impl McpBackboneCapture {
    /// ⛽️ Quotes the inline owner construction without allocating.
    pub fn construction_demand()->RetirementDemand { RetirementDemand {copy_bytes:size_of::<Self>(),depth:2,..Default::default()} }
    /// 🧮️ Quotes the bounded source-label comparison needed before construction.
    pub fn construction_work(actor:&str)->u64 { (actor.len() as u64).saturating_add(1) }
    /// 🎟️ Binds the exact source and origin under the original effect.
    pub fn new(actor:&str,effect:&Effect,maximum_bytes:usize,loan:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,McpBackboneCaptureError> {
        let Effect::SendMessage { target:MessageEndpoint::Backbone {uri},payload,origin }=effect else {return Err(McpBackboneCaptureError::Source)};
        if actor.len()>4096 {return Err(McpBackboneCaptureError::Source)}
        if payload.len()>maximum_bytes {return Err(McpBackboneCaptureError::Capacity)}
        let demand=Self::construction_demand();let grant=loan.grant();
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) || !loan.performed(Self::construction_work(actor))? {return Ok(None)}
        if uri!=actor {return Err(McpBackboneCaptureError::Source)}
        let owner=Self { effect_address:effect as *const Effect as usize,actor_address:actor.as_ptr() as usize,actor_length:actor.len(),uri_address:uri.as_ptr() as usize,uri_length:uri.len(),address:payload.as_ptr() as usize,length:payload.len(),origin:*origin,limit:maximum_bytes,bytes:Vec::new(),reserved:false,stopped:false,last_items:0,last_bytes:0,last_capacity:0 };
        Ok(Some((owner,RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
    }
    /// 📊️ Reports the copied prefix without exposing partial output.
    pub fn progress(&self)->usize { self.bytes.len() }
    /// 🧾️ Reports the physical receipt even when an allocation was refused.
    pub fn last_turn_progress(&self)->RetainedCloneProgress { RetainedCloneProgress {copied_items:self.last_items,copied_bytes:self.last_bytes,retained_capacity_bytes:self.last_capacity,..Default::default()} }
    /// ✅️ Reports a complete private message awaiting paid handoff.
    pub fn is_ready(&self)->bool { self.reserved && self.bytes.len()==self.length && !self.stopped }
    /// ⛽️ Quotes the reservation, one byte, or completed message movement.
    pub fn next_demand(&self)->RetirementDemand {
        if self.stopped { return RetirementDemand::default() }
        let (copy_bytes,capacity_bytes)=if !self.reserved {(size_of::<Vec<u8>>(),self.length)} else if self.is_ready() {(size_of::<McpOwnedBackboneMessage>(),0)} else {(1,0)};
        RetirementDemand {copy_bytes,capacity_bytes,depth:2,..Default::default()}
    }
    /// 🧮️ Quotes the minimum work for the next source-bound action.
    pub fn next_work_units(&self)->u64 { if self.stopped {0} else {1} }
    /// ▶️ Reserves once or copies a bounded prefix from the exact original effect.
    pub fn advance(&mut self,actor:&str,effect:&Effect,loan:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,McpBackboneCaptureError> {
        self.last_items=0;self.last_bytes=0;self.last_capacity=0;
        if self.stopped {return Err(McpBackboneCaptureError::Stopped)}
        let Effect::SendMessage { target:MessageEndpoint::Backbone {uri},payload,origin }=effect else {return Err(McpBackboneCaptureError::Source)};
        if effect as *const Effect as usize!=self.effect_address || actor.as_ptr() as usize!=self.actor_address || actor.len()!=self.actor_length || uri.as_ptr() as usize!=self.uri_address || uri.len()!=self.uri_length || payload.as_ptr() as usize!=self.address || payload.len()!=self.length || *origin!=self.origin {return Err(McpBackboneCaptureError::Source)}
        if self.is_ready() {return Ok(RetainedCloneProgress::default())}
        let demand=self.next_demand(); let grant=loan.grant();
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) {return Ok(RetainedCloneProgress::default())}
        if !self.reserved {
            if demand.capacity_bytes!=0 && loan.actual().is_some() || !loan.performed(1)? {return Ok(RetainedCloneProgress::default())}
            self.bytes.try_reserve_exact(self.length).map_err(|_|McpBackboneCaptureError::Capacity)?;
            let capacity=self.bytes.capacity(); if capacity!=0 {*loan.actual()=Some(capacity)} self.reserved=true;
            self.last_items=1;self.last_bytes=demand.copy_bytes;self.last_capacity=capacity;
            if capacity>self.limit || capacity>grant.maximum_capacity_bytes {self.stopped=true;return Err(McpBackboneCaptureError::Capacity)}
            return Ok(self.last_turn_progress());
        }
        let count=(self.length-self.bytes.len()).min(4096).min(grant.maximum_items).min(grant.maximum_copy_bytes).min(usize::try_from(loan.remaining_work_units()?).unwrap_or(usize::MAX));
        if count==0 || !loan.performed(count as u64)? {return Ok(RetainedCloneProgress::default())}
        self.bytes.extend_from_slice(&payload[self.bytes.len()..self.bytes.len()+count]);
        self.last_items=count;self.last_bytes=count;
        Ok(self.last_turn_progress())
    }
    /// 📤️ Moves a complete owned message only under the original movement grant.
    pub fn take(&mut self,loan:&mut RetainedAllocationEffect<'_>)->Result<Option<(McpOwnedBackboneMessage,RetainedCloneProgress)>,McpBackboneCaptureError> {
        self.last_items=0;self.last_bytes=0;self.last_capacity=0;
        if self.stopped {return Err(McpBackboneCaptureError::Stopped)}
        if !self.is_ready() {return Err(McpBackboneCaptureError::Incomplete)}
        let demand=self.next_demand();let grant=loan.grant();
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) || !loan.performed(1)? {return Ok(None)}
        self.stopped=true;self.last_items=1;self.last_bytes=demand.copy_bytes;
        let receipt=self.last_turn_progress();
        Ok(Some((McpOwnedBackboneMessage {bytes:std::mem::take(&mut self.bytes),origin:self.origin},receipt)))
    }
    /// 🛑️ Stops further work while retaining private bytes for paid retirement.
    pub fn cancel(&mut self) {self.stopped=true}
}

#[cfg(test)]
#[path="🧪️tests.rs"]
mod tests;

#[path="📦️turn.rs"]
mod turn;
pub use turn::*;
