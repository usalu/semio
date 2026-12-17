import assert from "node:assert/strict";
import * as fs from "node:fs";
import {join} from "node:path";
import {randomBytes} from "node:crypto";

const [workspace, scratch]=process.argv.slice(2);
const source="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🟦️.ts";
const fixture=join(workspace,source,"..","🧪️tests","🔏️proof","🔣️.json");
const data=fs.readFileSync(join(workspace,source),"utf8");
const first=data.indexOf("function chargeContextV1(");
const limit=data.indexOf("/** 🧭️ Opens an elastic");
assert(first>=0 && limit>first);
const ts=await import(join(workspace,"node_modules","typescript","lib","typescript.js")).then(module=>module.default);
const compiler=ts.transpileModule(data.slice(first,limit),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext}});
assert.equal(compiler.diagnostics?.length??0,0);
const before=104857600,after=209715200;
const owner="repository:products-store",id="57b1bb5aa98e86a1047a88fa4f7982da";
const rows=JSON.parse(fs.readFileSync(fixture,"utf8")).cases;

for(const row of rows){
 const directory=fs.mkdtempSync(join(scratch,"req-")),receipt=join(directory,"products.json");
 const state={sequence:1,allocations:[{id,owner,kind:"artifact-publication",bytes:before,phase:"committed"}]};
 const events=[], exports={}, original={};
 const port={observe:async()=>({identity:"first"}),syncMetadata:async()=>{events.push("sync");},recheck:async()=>{}};
 const custody={kind:"kernel-ex",control:original,proof:{}};
 const image={root:directory,withExclusiveMaintenance:async(_,run)=>({acquired:true,value:await run(port,custody)})};
 const dependencies={
  ...Object.fromEntries(["existsSync","lstatSync","readFileSync","writeFileSync","openSync","fsyncSync","closeSync","renameSync","rmSync"].map(name=>[name,fs[name]])),
  join,randomBytes,exports,schema:{},validateJsonSchemaSubset:()=>[],
  checkResourceLeaseControl:()=>{},
  refuseCachingV1:(_,code)=>new Error(code),
  repositoryCacheBudgetV1:()=>({partitions:{products:{capacityBytes:after*2,filesystemBytes:after,maximumArtifactBytes:after}}}),
  persistentStateArtifactBudgetV1:value=>value,machinePathV1:(_,name)=>name,
  requireNativeStoragePathV1:(_,path)=>path,
  observeNativeStorageStateV1:async()=>structuredClone(state),
  regrowNativeStorageAllocationV1:async ({request})=>{
   assert.equal(state.sequence,request.expectedSequence);
   state.allocations[0].bytes=request.bytes;
   state.sequence++;
   events.push("grow");
  },
  rebudgetNativeStorageAllocationV1:async()=>assert.fail("Unexpected rebudget"),
 };
 try{
  fs.writeFileSync(receipt,JSON.stringify({version:1,allocation:id,owner,bytes:before}));
  new Function(...Object.keys(dependencies),compiler.outputText)(...Object.values(dependencies));
  await assert.rejects(exports.requoteRepositoryCacheChargeV1(workspace,"products",image,original),/actual-state-release-proof/);
  let checks=0;
  const authorize=async (actualControl,actualPort,actualCustody)=>{
   assert.equal(actualControl,original);
   assert.equal(actualPort,port);
   assert.equal(actualCustody,custody);
   if(++checks===row.failAt)throw Error("revoked");
  };
  const pending=exports.requoteRepositoryCacheChargeOwnedV1(workspace,"products",image,original,()=>{},authorize);
  if(row.failAt)await assert.rejects(pending,/revoked/);
  else assert.equal(await pending,true);
  assert.equal(checks,row.expectedChecks);
  assert.equal(state.allocations[0].bytes,row.journal);
  assert.equal(JSON.parse(fs.readFileSync(receipt,"utf8")).bytes,row.receipt);
  if(row.failAt===3){
   assert.deepEqual(events,["grow"]);
   assert.equal(await exports.requoteRepositoryCacheChargeOwnedV1(workspace,"products",image,original,()=>{},async()=>{}),true);
   assert.deepEqual(events,["grow","sync"]);
   assert.equal(JSON.parse(fs.readFileSync(receipt,"utf8")).bytes,after);
  }
 }finally{fs.rmSync(directory,{recursive:true,force:true});}
}
console.log("Passed "+rows.length+" custody and interrupted re-quote cases from production source.");
