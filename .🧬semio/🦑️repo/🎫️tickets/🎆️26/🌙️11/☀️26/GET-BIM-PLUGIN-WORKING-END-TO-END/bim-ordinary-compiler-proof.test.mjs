import {test} from "node:test";
import assert from "node:assert/strict";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {validateOrdinaryInventoryV1} from "./bim-stage-binding.mjs";
import {verifyOrdinaryBimCompilerCutV1,verifyOrdinaryBimCompilerProofV1 as verify} from "./bim-ordinary-compiler-proof.mjs";

const digest = value => createHash("sha256").update(value).digest("hex");
const root="/cut", wasm="bim/runtime.rs", host="framework/derive.rs";
const runtimeHash=digest("runtime"), hostHash=digest("host"), component=digest("component"), macro=digest("macro");
const rows=[[wasm,digest("pre runtime"),runtimeHash,"review"],[host,digest("pre host"),hostHash,"review"]];
const inventory=Buffer.from(JSON.stringify(rows));
const classes={[wasm]:"runtime",[host]:"host"};
const contract={inventorySha256:digest(inventory),classesSha256:digest(JSON.stringify(Object.entries(classes))),count:2,classes};
const source=new Map([[wasm,runtimeHash],[host,hostHash]]);
const stage=validateOrdinaryInventoryV1(inventory,contract);

function observation(sourceRoot = root) {
  const strings=["/target/wasm32-wasip2/debug/semio_hub_bim_component.wasm","/target/host/libmacro.dylib",sourceRoot+"/"+wasm,sourceRoot+"/"+host,"macro","/target/wasm32-wasip2/debug/libunrelated.rlib"];
  const unit=(name,path,sha256,inputs,externs)=>({message:{reason:"compiler-artifact",target:{name},filenames:[strings[path]]},artifacts:[{path,sha256}],inputs,externs});
  return {schema:"semio.cargo.provenance-receipt/v1",cwd:sourceRoot,status:0,cancelled:false,strings,inputs:[[2,"file",runtimeHash],[3,"file",hostHash]],units:[unit("semio_hub_bim_component",0,component,[0],[{name:4,path:1,sha256:macro}]),unit("macro",1,macro,[1],[]),unit("unrelated",5,digest("unrelated"),[],[])]};
}

test("ordinary proof binds exact host and WASM inputs to the component graph",()=>{
  assert.deepEqual(verify(stage,contract,source,observation(),root,component),{componentUnit:0,hostInputs:1,wasmInputs:1,reachedUnits:2});
  const unrelated=observation();
  unrelated.units[0].inputs=[];
  unrelated.units[2].inputs=[0];
  assert.throws(()=>verify(stage,contract,source,unrelated,root,component),/No unique exact WASM input/);
  const missingEdge=observation();
  delete missingEdge.units[0].externs;
  assert.throws(()=>verify(stage,contract,source,missingEdge,root,component),/No unique exact host input/);
  assert.throws(()=>verify(stage,contract,new Map([[wasm,hostHash],[host,hostHash]]),observation(),root,component),/Staged source postimage differs/);
});

test("ordinary proof reads files inside the exact managed source hold",async()=>{
  const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
  mkdirSync(generated,{recursive:true});
  const checkedRoot=mkdtempSync(join(generated,"proof-"));
  try {
    for (const [file, text] of [[wasm,"runtime"],[host,"host"]]) {
      const target = join(checkedRoot,file);
      mkdirSync(dirname(target),{recursive:true});
      writeFileSync(target,text);
    }
    const workspace = process.cwd(), cut = digest("cut");
    const signal = new AbortController().signal;
    const receipt = observation(checkedRoot);
    let held = false;
    const hold = async (owner,path,caller,body) => {
      assert.equal(owner,workspace);
      assert.equal(path,checkedRoot);
      assert.equal(caller,signal);
      held = true;
      try { return await body({ origin: workspace, root: checkedRoot, digest: cut }); }
      finally { held = false; }
    };
    const args = {inventory,contract,workspace,sourceRoot:checkedRoot,cut,receipt,componentSha:component,signal,hold};
    assert.equal((await verifyOrdinaryBimCompilerCutV1(args)).reachedUnits,2);
    assert.equal(held,false);
    await assert.rejects(verifyOrdinaryBimCompilerCutV1({...args,cut: digest("wrong cut")}),/Managed checkout source cut mismatch/);
    writeFileSync(join(checkedRoot,wasm),"edited");
    await assert.rejects(verifyOrdinaryBimCompilerCutV1(args),/Staged source postimage differs/);
    assert.equal(held,false);
  } finally {
    rmSync(checkedRoot,{recursive:true});
  }
});
