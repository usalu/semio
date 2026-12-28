import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const file = "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🔢️array/🦀️.rs";
const fixture = "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🔢️array/🧪️pair.json";
const original = readFileSync(file, "utf8");
const addition = `
/// 👯️ Receives the existing two-element tuple wire shape through the funded array owner.
pub struct PairReceiving<T:OwnedScalar+Copy>{inner:ArrayReceiving<T,2>}
impl<T:OwnedScalar+Copy> Default for PairReceiving<T>{fn default()->Self{Self{inner:Default::default()}}}
impl<T:OwnedScalar+Copy> DslOwnedReceivingField for (T,T){type Cursor=PairReceiving<T>;fn receiving_cursor()->Self::Cursor{Self::Cursor::default()}}
impl<T:OwnedScalar+Copy> OwnedFieldReceiving<(T,T)> for PairReceiving<T>{
 fn demands(&self,source:&Option<FieldValue>,body:usize)->Result<RetirementDemand,ValueError>{self.inner.demands(source,body)}
 fn select_advance(&self,source:&Option<FieldValue>,body:usize,work:u64)->Result<OwnedAdvanceSelection,ValueError>{self.inner.select_advance(source,body,work)}
 fn advance_local(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{self.inner.advance_local(source,body,effect)}
 fn is_ready(&self)->bool{self.inner.is_ready()}
 fn take_into(&mut self,output:&mut Option<(T,T)>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake{
  if !self.inner.is_ready()||output.is_some(){return done(effect,Err(invariant()))}
  let d=payload::<(T,T)>();if !admits(effect,d){return idle(effect)}
  let result=perform(effect).map(|()|{let values=self.inner.output.value.take().expect("ready array output");*output=Some((values[0],values[1]));receipt(d)});done(effect,result)
 }
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.inner.close_demands(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.inner.close_work_demand(body)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OwnedClose{self.inner.close_step(effect)}
 fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()}
}

#[cfg(test)]
mod pair_tests {
 use super::*;
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
 #[test]
 fn receives_pair_with_funded_turns_and_closes() {
  let fixture:Vec<f64>=serde_json::from_str(include_str!("🧪️pair.json")).unwrap();
  let mut source=Some(FieldValue::Tuple(fixture.iter().copied().map(FieldValue::Float).collect()));
  let mut cursor=PairReceiving::<f64>::default();
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
  let mut wallet=AuthoringWallet::new(grant,1_000_000);
  for _ in 0..10_000{if cursor.is_ready(){break}let (turn,_)=wallet.run_settled(grant,4096,|effect|cursor.advance_local(&mut source,4096,effect)).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();}
  assert!(cursor.is_ready());let mut output=None;
  let(turn,_)=wallet.run_settled(grant,4096,|effect|cursor.take_into(&mut output,effect)).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();
  assert_eq!(output,Some((fixture[0],fixture[1])));assert!(cursor.terminal_is_empty());
 }
 #[test]
 fn rejects_wrong_arity_without_stealing_source() {
  let mut source=Some(FieldValue::Tuple(vec![FieldValue::Float(1.25)]));
  let mut cursor=PairReceiving::<f64>::default();
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
  let mut wallet=AuthoringWallet::new(grant,1_000_000);
  let(turn,_)=wallet.run_settled(grant,4096,|effect|cursor.advance_local(&mut source,4096,effect)).unwrap().unwrap();
  assert!(turn.result.is_err());assert!(source.is_some());
  for _ in 0..10_000{if cursor.terminal_is_empty(){break}let(turn,_)=wallet.run_settled(grant,4096,|effect|cursor.close_step(effect)).unwrap().unwrap();turn.result.unwrap();}
  assert!(cursor.terminal_is_empty());
 }
}
`;
const data = readFileSync(new URL("./🔣️dsl-pair.fixture.json", import.meta.url), "utf8");
const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "dsl-pair-receiving.patch");
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, createPatch(file, original, original + addition, "live", "proposed") + createTwoFilesPatch("/dev/null", fixture, "", data, "live", "proposed"));
console.log(`staged ${out}`);
