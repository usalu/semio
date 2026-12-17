import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{loadProductFunctionsV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import schema from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📤️republish/🪦️cold/🧬️schema/🔣️.json"with{type:"json"};
import rows from"./cold-rust-park.json"with{type:"json"};
import * as fs from"node:fs";
import * as path from"node:path";
import{createHash,randomBytes}from"node:crypto";
import{isDeepStrictEqual}from"node:util";
import{validateJsonSchemaSubset}from"../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{withScriptProcessEnvelope,createScriptProcessEnvelope,createIssuedResourceControlV1,withAcceptedPhysicalCleanupV1,requireAcceptedPhysicalCleanupDescendantV1,requireIssuedResourceControlV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{acquireResourceLease,captureResourceLeaseWriterProofV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1,checkResourceLeaseControl}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import * as coldOwner from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📤️republish/🪦️cold/🟦️.ts";
test("cold custody verifier is available to the loss guard",()=>expect(typeof (coldOwner as any).requireColdMountedRustCustodyV1).toBe("function"));
test("cold park transition equals independent SQLite state law",async()=>{
 const{coldMountedRustParkDecisionV1}=await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📤️republish/🪦️cold/🟦️.ts",import.meta.url),["coldMountedRustParkDecisionV1"],{});const db=new Database(":memory:");try{for(const row of rows.cases){const oracle=db.query("select case when ?3=0 then 'refuse' when ?1=1 and ?2=0 then 'park' when ?1=0 and ?2=1 then 'ready' else 'refuse' end as decision").get(Number(row.canonical),Number(row.parked),Number(row.exact)) as{decision:string};expect(oracle.decision,row.name).toBe(row.expected);expect(coldMountedRustParkDecisionV1(row),row.name).toBe(oracle.decision);}expect(new Ajv({strict:false}).compile({...schema,$schema:undefined})({version:1,canonical:"/a/b/r",parkDirectory:"/a/b/private",parked:"/a/b/private/old",parkDev:"1",parkIno:"1",lossSha256:"a".repeat(64)})).toBe(true);}finally{db.close();}
});

test("issued exclusive writer preserves the exact placeholder across an interrupted park and retry",async()=>{
 if(process.platform!=="darwin")return;
 const gen=path.join(import.meta.dir,"🗑️generated");fs.mkdirSync(gen,{recursive:true});const area=fs.mkdtempSync(path.join(gen,"cp-")),parent=path.join(area,"b"),canonical=path.join(parent,"r"),leaseDirectory=path.join(area,"leases"),hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex"),id=hash(canonical).slice(0,24),oldPath=path.join(parent,".native-mounted-retained-"+id+".json"),lossPath=path.join(parent,"loss.json");
 try{
  fs.mkdirSync(canonical,{recursive:true});fs.mkdirSync(leaseDirectory);fs.writeFileSync(path.join(canonical,"unchanged"),"preserve");const replacement={ino:String(fs.lstatSync(canonical,{bigint:true}).ino)};const old=Buffer.from(JSON.stringify({filesystemBytes:4096,maximumPhysicalBytes:8192}));fs.writeFileSync(oldPath,old);const loss={canonical,retained:path.join(parent,"retained"),replacement,oldRecordSha256:hash(old)};fs.writeFileSync(lossPath,JSON.stringify(loss));
  let renamed=false,fail=true;const read=(file:string)=>{const bytes=fs.readFileSync(file),st=fs.lstatSync(file,{bigint:true});return{bytes,stamp:`${st.dev}:${st.ino}:${st.size}:${st.mtimeNs}`};};
  const ports={...Object.fromEntries(Object.entries({...fs,...path}).filter(([key])=>key!=="default")),randomBytes,process,hash,present:(file:string)=>fs.existsSync(file),sync:()=>{if(renamed&&fail){fail=false;throw Error("injected post-rename sync failure");}},renameSync:(from:string,to:string)=>{fs.renameSync(from,to);renamed=true;},isDeepStrictEqual,validateJsonSchemaSubset,schema,requireIssuedResourceControlV1,checkResourceLeaseControl,requireNativeStorageRootCapabilityV1:()=>{},readNativeImageRetirementFileV1:read,readMissingMountedRustSettlementV1:(value:unknown)=>value,missingMountedRustSettlementPathV1:()=>lossPath,hasMissingMountedRustSettlementV1:()=>true,observeEmptyDirectoryPlaceholderV1:(file:string)=>({ino:String(fs.lstatSync(file,{bigint:true}).ino)}),withAcceptedPhysicalCleanupV1,requireAcceptedPhysicalCleanupDescendantV1,acquireResourceLease,captureResourceLeaseWriterProofV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1};
  const{prepareColdMountedRustV1,coldMountedRustParkDecisionV1}=await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📤️republish/🪦️cold/🟦️.ts",import.meta.url),["prepareColdMountedRustV1","coldMountedRustParkDecisionV1"],ports);
  const run=()=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:cold-park",maximumElapsedMilliseconds:30000},{workspaceRoot:area},Date.now()),async original=>prepareColdMountedRustV1({canonical,leaseDirectory,control:createIssuedResourceControlV1(original,"test:cold-park",30000)}));
  await expect(run()).rejects.toThrow("injected post-rename sync failure");const result=await run();expect(result.filesystemBytes).toBe(4096);expect(result.maximumPhysicalBytes).toBe(8192);expect(fs.existsSync(canonical)).toBe(false);expect(fs.readFileSync(path.join(result.parked,"unchanged"),"utf8")).toBe("preserve");expect((await run()).parked).toBe(result.parked);
 }finally{fs.rmSync(area,{recursive:true,force:true});}
},30000);
