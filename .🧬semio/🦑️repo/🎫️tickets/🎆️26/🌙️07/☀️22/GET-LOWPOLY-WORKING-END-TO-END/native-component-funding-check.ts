import {mkdir} from "node:fs/promises";
import assert from "node:assert/strict";
const generated=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/🗑️generated";
const fixture=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🖼️reference-and-pick-lane-laws/component-funding-receipt.json").json();
const source=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/🧭️selection-owner/🦀️.rs").text();
const implementation=source.slice(source.indexOf("fn component_retained_effect"),source.indexOf("impl WorldComponentSelectionOwner"));
assert.ok(implementation.includes("fn component_mesh_step("));
const modes={denied:0,success:1,failed:2,mesh:3};
const cases=fixture.map(row=>`run(${modes[row.mode]},${row.work},${row.items},${row.span},${row.limit},[${row.expected.join(",")}]);`).join("\n");
for (const row of fixture) {
    const [work,items,span,type]=row.expected;
    assert.equal(work,row.mode==="denied"?0:row.work,row.id);
    assert.deepEqual([items,span],row.mode==="mesh"||row.mode==="denied"||row.items>row.limit?[0,0]:[row.items,row.span],row.id);
    assert.equal(type,row.mode==="failed"?1:row.mode==="mesh"?2:row.mode==="denied"||row.items<=row.limit?0:3,row.id);
}
const rust=`
use std::marker::PhantomData;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct RetainedCloneProgress { items:u128, span:u128 }
#[derive(Debug)]
struct ValueError { code:u128, progress:RetainedCloneProgress }
#[derive(Debug)]
struct OriginalTurnFailure { code:u128 }
impl From<ValueError> for OriginalTurnFailure { fn from(value:ValueError)->Self { Self {code:value.code} } }
impl OriginalTurnFailure { fn debit_original(error:ValueError, context:&mut StepContext<'_>) -> Self { let _=context.consume_retained(error.progress); Self::from(error) } }
#[derive(Debug)]
enum Mesh3dFault { Rejected }
enum WorldComponentPreviewMeshError { Mesh(Mesh3dFault), Funding(ValueError) }
struct WorldComponentPreviewMeshStep { progress:RetainedCloneProgress }
struct RetainedAllocationEffect<'a> { work:u128, owner:PhantomData<&'a mut ()> }
struct StepContext<'a> { denied:bool, work:u128, items:u128, span:u128, limit:u128, owner:PhantomData<&'a mut ()> }
impl StepContext<'_> {
 fn retained_grant(&self)->u128 { self.limit }
 fn with_original_effect<R>(&mut self, _:u128, run:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
  if self.denied { return Ok(None); }
  let mut effect=RetainedAllocationEffect{work:0,owner:PhantomData};
  let result=run(self,&mut effect);
  Ok(Some((result,effect.work)))
 }
 fn consume_work(&mut self, work:u128){self.work+=work;}
 fn consume_retained(&mut self, p:RetainedCloneProgress)->Result<(),ValueError>{
  if self.items+p.items>self.limit{return Err(ValueError{code:3,progress:p});}
  self.items+=p.items;self.span+=p.span;Ok(())
 }
}
${implementation}
fn run(mode:u128,work:u128,items:u128,span:u128,limit:u128,expected:[u128;4]){
 let mut cx=StepContext{denied:mode==0,work:0,items:0,span:0,limit,owner:PhantomData};
 let progress=RetainedCloneProgress{items,span};
 let outcome=component_mesh_step(&mut cx,|effect|{
  effect.work=work;
  match mode {
   2=>Err(WorldComponentPreviewMeshError::Funding(ValueError{code:1,progress})),
   3=>Err(WorldComponentPreviewMeshError::Mesh(Mesh3dFault::Rejected)),
   _=>Ok(WorldComponentPreviewMeshStep{progress}),
  }
 });
 let received=match outcome { Ok(Some(Err(Mesh3dFault::Rejected)))=>2, Err(error)=>error.code, _=>0 };
 assert_eq!([cx.work,cx.items,cx.span,received],expected)
}
#[test]
fn shared_original_receipt_vectors(){
${cases}
}
`;
await mkdir(generated,{recursive:true});
const binary=generated+"/component-funding-check";
const result=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021","--test","-o",binary,"-"],{stdin:Buffer.from(rust),stdout:"inherit",stderr:"inherit"});
if(result.exitCode!==0)process.exit(result.exitCode);
const run=Bun.spawnSync([binary],{stdout:"inherit",stderr:"inherit"});
process.exit(run.exitCode);
