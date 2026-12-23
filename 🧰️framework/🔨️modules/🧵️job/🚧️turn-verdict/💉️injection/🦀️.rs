//! 💉️ Test-only failure injection: a host names operations that fail exactly once, so a journey can prove each containment from a running program.
use semio_framework_diagnostic::{Fault,FaultOrigin};
use std::{cell::RefCell,sync::{Mutex,OnceLock}};
use crate::TURN_DEMAND_EXCEEDS_CODE;

/// 🌱️ The guest environment variable a test host sets; unset means nothing is ever injected.
pub const FAULT_INJECTION_ENV:&str="SEMIO_FAULT_INJECTION";

/// 🎯️ The containment an injected failure exercises.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InjectionSite{ToolRun,Command,Surface,Media}

impl InjectionSite{
    /// 🔖️ The name the injection list spells.
    pub fn name(self)->&'static str{match self{Self::ToolRun=>"tool-run",Self::Command=>"command",Self::Surface=>"surface",Self::Media=>"media"}}
}

/// 📋️ The not yet injected failures of one `site:owner` list separated by commas; the owner `*` matches any.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct FaultInjections{pending:Vec<(String,String)>}

impl FaultInjections{
    /// 📖️ Reads a list, ignoring entries without both a site and an owner.
    pub fn parse(list:&str)->Self{Self{pending:list.split(',').filter_map(|entry|entry.trim().split_once(':')).filter(|(site,owner)|!site.is_empty()&&!owner.is_empty()).map(|(site,owner)|(site.to_owned(),owner.to_owned())).collect()}}
    /// 💉️ Consumes the first entry naming `owner` at `site` and returns its fault.
    pub fn take(&mut self,site:InjectionSite,owner:&str)->Option<Fault>{
        let index=self.pending.iter().position(|(named,target)|named==site.name()&&(target==owner||target=="*"))?;
        self.pending.remove(index);
        Some(Fault::new(FaultOrigin::Framework,TURN_DEMAND_EXCEEDS_CODE,format!("injected {} failure of {owner}",site.name())))
    }
}

fn list()->&'static Mutex<FaultInjections>{
    static LIST:OnceLock<Mutex<FaultInjections>>=OnceLock::new();
    LIST.get_or_init(||Mutex::new(std::env::var(FAULT_INJECTION_ENV).map(|list|FaultInjections::parse(&list)).unwrap_or_default()))
}

thread_local!{static ARMED:RefCell<FaultInjections>=RefCell::default();}

/// 🔫️ Replaces the pending injections of the calling thread, for a mounted law that runs without the host variable.
pub fn arm_fault_injections(entries:&str){ARMED.with(|armed|*armed.borrow_mut()=FaultInjections::parse(entries));}

/// 💉️ The fault a test host asked for at this operation, at most once per listed entry.
pub fn injected_fault(site:InjectionSite,owner:&str)->Option<Fault>{ARMED.with(|armed|armed.borrow_mut().take(site,owner)).or_else(||list().lock().ok()?.take(site,owner))}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
