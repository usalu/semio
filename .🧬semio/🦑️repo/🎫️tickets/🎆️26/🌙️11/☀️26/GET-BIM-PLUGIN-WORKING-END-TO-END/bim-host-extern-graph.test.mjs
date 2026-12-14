import assert from "node:assert/strict";
import {test} from "node:test";
import {proveBimHostCompilerInputsV1 as prove} from "./bim-host-extern-graph.mjs";

const source="/cut", pin="framework/derive.rs", component="b".repeat(64), macro="c".repeat(64), expansion="d".repeat(64), sha="e".repeat(64);
function make(){
  const strings=["/target/wasm32-wasip2/debug/semio_hub_bim_component.wasm","/target/libderive.dylib","/target/libexpand.rlib",source+"/"+pin,"derive","expand"];
  const unit=(name,path,sha256,externs,inputs=[])=>({message:{reason:"compiler-artifact",target:{name},filenames:[strings[path]]},artifacts:[{path,sha256}],inputs,...externs===undefined?{}:{externs}});
  return {schema:"semio.cargo.provenance-receipt/v1",cwd:source,status:0,cancelled:false,strings,inputs:[[3,"file",sha]],units:[unit("semio_hub_bim_component",0,component,[{name:4,path:1,sha256:macro}]),unit("derive",1,macro,[{name:5,path:2,sha256:expansion}]),unit("expand",2,expansion,[],[0])]};
}
const run=r=>prove(r,source,component,new Map([[pin,sha]]));
test("proves the host expansion consumed via an exact two-hop rustc extern chain",()=>assert.deepEqual(run(make()),{componentUnit:0,hostInputs:1,reachedUnits:3}));
test("fails closed on historical receipts, stale digests, unrelated compile units and ambiguous outputs",()=>{
  for(const perturb of [
    r=>delete r.units[0].externs,
    r=>r.units[1].externs[0].sha256=macro,
    r=>r.units[1].externs[0].path=1,
    r=>r.units.push(structuredClone(r.units[1])),
    r=>r.units[2].artifacts[0].sha256=sha,
    r=>r.inputs[0][2]=macro,
    r=>r.units[2].message.filenames[0]="/different/libexpand.rlib",
  ]){const r=make();perturb(r);assert.throws(()=>run(r),/No unique exact host input/u);}
});

test("joins native Windows paths without changing path ownership",()=>{
  const receipt=make();
  const windows=path=>"C:"+path.replaceAll("/","\\");
  receipt.cwd=windows(receipt.cwd);
  receipt.strings=receipt.strings.map(value=>value.startsWith("/")?windows(value):value);
  for(const unit of receipt.units)unit.message.filenames=unit.message.filenames.map(windows);
  assert.deepEqual(prove(receipt,receipt.cwd,component,new Map([[pin,sha]])),{componentUnit:0,hostInputs:1,reachedUnits:3});
});
