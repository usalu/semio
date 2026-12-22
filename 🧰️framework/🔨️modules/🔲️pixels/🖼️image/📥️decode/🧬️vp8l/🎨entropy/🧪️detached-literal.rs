//! 🧪️ Source-relative literal state follows the independent neutral pixel fixture.
use super::*;
use semio_framework_value::{paged::PagedBytes, retained_clone::AuthoringWallet, RetainedCloneGrant};
struct Singleton { alphabet: usize, symbol: u16 }
impl PrefixTable for Singleton {
    fn ready(&self) -> bool { true } fn alphabet_size(&self) -> usize { self.alphabet } fn active_symbols(&self) -> usize { 1 } fn single_symbol(&self) -> Option<u16> { Some(self.symbol) }
    fn prefix_demand(&self, _: u32, _: usize) -> Result<(RetirementDemand, u64, usize), ValueError> { Ok((Default::default(),0,0)) }
    fn prefix_paid(&self, _: u32, _: usize, _: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<u16>,RetainedCloneProgress)>, ValueError> { unreachable!() }
}
#[test]
fn detached_literal_pays_each_bound_turn() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️literal.json")).unwrap();
    let row = law["valid"].as_array().unwrap().iter().find(|r| r["green_symbols"].as_array().unwrap().len() == 1).unwrap();
    let hex=row["payload_hex"].as_str().unwrap(); let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let mut source=PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
    let g=Singleton{alphabet:280,symbol:row["green_symbols"][0].as_u64().unwrap() as u16}; let r=Singleton{alphabet:256,symbol:row["red_symbol"].as_u64().unwrap() as u16}; let b=Singleton{alphabet:256,symbol:row["blue_symbol"].as_u64().unwrap() as u16}; let a=Singleton{alphabet:256,symbol:row["alpha_symbol"].as_u64().unwrap() as u16}; let d=Singleton{alphabet:40,symbol:0}; let trees:[&dyn PrefixTable;5]=[&g,&r,&b,&a,&d];
    let grant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64}; let mut wallet=AuthoringWallet::new(grant,1_000_000);
    {
        let (mut owner,_) = wallet.run(grant,2,|effect|DetachedLiteralState::admit(&source,row["start_bit"].as_u64().unwrap() as usize,row["end_bit"].as_u64().unwrap() as usize,trees,1,1,1,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); let mut pixel=None;
        while !owner.complete() { let (_,work,items)=owner.demand(&source,trees).unwrap(); assert!(work<=64); let before=owner.frontier(); let denied=RetainedCloneGrant{maximum_items:items-1,..grant}; assert!(wallet.run(denied,work,|effect|owner.advance(&source,trees,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(owner.frontier(),before); let turn=wallet.run(grant,work,|effect|owner.advance(&source,trees,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); if turn.pixel.is_some(){pixel=turn.pixel} }
        let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap(); assert_eq!(pixel.unwrap().as_slice(),expected.as_slice());
    }
    while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
}
