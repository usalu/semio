#![allow(dead_code)]
use std::mem::size_of;
#[derive(Clone,Copy)] struct Issuer(u64);
#[derive(Clone,Copy)] struct Source { issuer: Issuer, dispatch: u64 }
#[derive(Clone,Copy)] struct Scope(u64);
#[derive(Clone,Copy)] struct WorkIssuer(u64);
#[derive(Clone,Copy)] struct Work { issuer: WorkIssuer, scope: Scope, serial: u64 }
#[derive(Clone,Copy)] struct Binding { scope: Scope, issuer: WorkIssuer, source: Option<Source> }
#[derive(Clone,Copy)] struct Invocation { authority: u64, action: u64, source: Option<Source>, work: Work }
#[derive(Clone,Copy)] struct Allocation(u64);
#[derive(Clone,Copy)] struct Loan { ledger: Allocation, recipient: Option<u64>, work: Binding }
#[derive(Clone,Copy)] struct Grant { items: usize, copy: usize, capacity: usize, release: usize, depth: usize }
#[derive(Clone,Copy)] struct Selected { invocation: Option<Invocation>, grant: Grant, body: usize, address: Option<usize>, retired: Option<usize>, original: bool, loan: Option<Loan>, code: u8 }
#[derive(Clone,Copy)] struct Progress { items: usize, copied: usize, capacity: usize, released: usize }
#[derive(Clone,Copy)] enum Step { Progress(Progress), Complete(Progress) }
fn main(){println!("selected={} step={} binding={} sum={}",size_of::<Option<Selected>>(),size_of::<Option<Step>>(),size_of::<Option<Binding>>(),size_of::<Option<Selected>>()+size_of::<Option<Step>>()+size_of::<Option<Binding>>());}
