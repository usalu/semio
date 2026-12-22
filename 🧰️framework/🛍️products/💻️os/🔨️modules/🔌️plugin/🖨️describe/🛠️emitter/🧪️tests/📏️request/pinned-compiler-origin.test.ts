import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {join,basename} from "node:path";
import fixture from "./pinned-compiler-origin.json" with {type:"json"};
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import {checkoutSnapshotOfV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {NATIVE_STORAGE_SIBLING_V1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {repositoryPartitionRowDirectoryV1,repositoryShortRootV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🏠️short-root.ts";
import budgetPolicy from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {darwinFundedCompilerChildDirectoryV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/🟦️.ts";
import {repositoryCompilerLayoutV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️layout/🟦️.ts";

test("pinned compiler origin fixture agrees with the independent selection",()=>{
 const database=new Database(":memory:");
 try{
  const evaluate=database.query("select ? = 'active' or (? = 'default' and ? = 'darwin' and ? and ? = 'default' and ? = 'valid') as accepted");
  for(const row of fixture.cases)expect(Boolean((evaluate.get(row.home,row.home,row.platform,+row.alternate,row.workspace,row.pin??"valid") as {accepted:number}).accepted),row.name).toBe(row.accepted);
 }finally{database.close();}
});

for(const row of fixture.cases)test("descriptor emitter compiler origin: "+row.name,async()=>{
 const workspace=process.cwd(),foreign=join(workspace,"another-workspace"),defaultEnvironment={},alternateEnvironment={SEMIO_LAND_CACHE:join(workspace,"alternate")};
 const environment=row.alternate?alternateEnvironment:defaultEnvironment,cargoHome=join(workspace,"active","cargo","home"),mode="prototype";
 const defaultHome=(root:string)=>join(darwinFundedCompilerChildDirectoryV1(repositoryPartitionRowDirectoryV1(root,budgetPolicy.partitions.darwinCompilerParent,defaultEnvironment)),NATIVE_STORAGE_SIBLING_V1.mountDirectory,"cargo","home");
 const roots={default:repositoryShortRootV1(workspace,defaultEnvironment),foreign:repositoryShortRootV1(foreign,defaultEnvironment),alternate:repositoryShortRootV1(workspace,alternateEnvironment)};
 const homes={active:cargoHome,default:defaultHome(workspace),foreign:defaultHome(foreign),other:join(workspace,"other","cargo","home")};
 const origin={workspace:join(roots[row.workspace as keyof typeof roots],"c","a".repeat(12)),cargoHome:homes[row.home as keyof typeof homes],mode};
 const events:string[]=[],invocation={},token={},intent={mode,platform:row.platform},manifest="emitter/Cargo.toml",artifact={path:workspace,files:["emitter","compilation/receipt.json","compilation/index.json"],control:{signal:new AbortController().signal},recheck:async()=>{}};
 const scope={live:true,reader:{},workspace,invocation,intent,cargoHome,pin:row.pin==="none"?undefined:intent};
 const bindings={process:{env:environment},join,basename,emitters:new Map([[token,scope]]),checkoutSnapshotOfV1,budgetPolicy,NATIVE_STORAGE_SIBLING_V1,repositoryPartitionRowDirectoryV1,darwinFundedCompilerChildDirectoryV1,repositoryCompilerLayoutV1,
  withRepositoryArtifactTaskV1:async(_reader:unknown,_caller:unknown,body:Function)=>body(artifact),descriptorEmitterBinaryNameV1:()=>"emitter",schema:{definitions:{Protocol:{const:{compilation:"compilation"}}}},fileDigest:async()=>"binary",compilerInventory:{properties:{maximumRetainedIndexBytes:{const:1024}}},readArtifactBytesV1:async()=>new Uint8Array(),CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1:1024,readNativeCallerAuthorityV1:()=>({transport:{maximumBytes:1024}}),readCompletedCargoRetainedIndexV1:()=>({origin,files:[],receipt:{sha256:"receipt"}}),TextDecoder,
  decodeCargoProvenanceV1:()=>({status:0,cancelled:false,manifest:join(workspace,manifest),units:[{artifacts:[{path:"emitter",sha256:"binary"}]}]}),descriptorEmitterRecordedPathV1:(_root:string,path:string)=>path,DESCRIPTOR_EMITTER_MANIFEST_V1:manifest,CurrentPhysicalOwnerV1:class{async measure(){return {sha256:"index",byteLength:1};}},cargoProvenancePhysicalControlV1:()=>({}),checkResourceLeaseControl:()=>{},lstat:async()=>({mode:0o644}),recheckSealedFilesContinuedV1:async()=>{},continueCargoProvenancePhysicalControlV1:()=>{},requireDescriptorEmitterToolPinV1:()=>{events.push("pin");if(row.pin==="bad")throw Error("Pin digests differ");}};
 const api=await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["withDescriptorEmitterTaskV1"],bindings);
 const run=()=>api.withDescriptorEmitterTaskV1(token,invocation,async()=>events.push("use"));
 if(row.accepted){await run();expect(events).toEqual(["pin","use"]);}
 else{await expect(run()).rejects.toThrow(row.pin==="bad"?"Pin digests differ":"Actual descriptor executable compiler observation required");expect(events).toEqual(row.pin==="none"?[]:["pin"]);}
});
