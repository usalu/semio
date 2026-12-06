import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {join,resolve} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from "./retained-native.json" with {type:"json"};

test("retained transpiler borrows only actual compiler bytes from the selected cut",async()=>{
 const workspace=resolve("workspace"),root=resolve("retained"),name="semio-native-transpile",owner="tool/Cargo.toml",manifest=join(root,owner),invocation={},control={signal:new AbortController().signal},db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const events:string[]=[],binary=resolve("captured",name),actual={workspace:row.mutation==="origin"?workspace:root,cwd:root,mode:row.mutation==="mode"?"prototype":"release",manifest:row.mutation==="manifest"?join(workspace,owner):manifest};
  const observation={cwd:actual.cwd,manifest:actual.manifest,status:0,cancelled:false,units:[{message:{manifest_path:actual.manifest},artifacts:[{stagedPath:binary,stagedSha256:row.mutation==="hash"?"foreign":"binary-hash",sha256:"binary-hash"}]}]};
  const compilation={origin:actual,observation:"receipt",observationSha256:"receipt-hash",recheck:async()=>events.push("compiler-check")};
  const view={owner,files:row.mutation==="missing"?new Map():new Map([[name,binary]]),observation:"receipt",observationSha256:row.mutation==="native-receipt"?"foreign":"receipt-hash",control,recheck:async()=>events.push("native-check")};
  const ports={join,basename:(p:string)=>p.split(/[\\/]/u).at(-1),process,retainedNativeTranspileOwnerV1:owner,nativeTranspileBinaryNameV1:()=>name,requireIssuedResourceControlInvocationV1:()=>{},readNativeCallerAuthorityV1:()=>({original:{buildMode:"release"}}),requireNativeCallerCheckoutV1:()=>{},requireCheckoutSnapshotRootV1:async()=>({digest:"cut"}),withExistingCheckoutSnapshotV1:async(_w:unknown,_r:unknown,_s:unknown,body:Function)=>body({root,digest:"cut"}),configureRetainedCompilationBytesV1:100,repositoryCargoNetworkV1:()=>({}),buildRepositoryCargoArtifacts:async(_m:unknown,_a:unknown,_w:unknown,options:any)=>{expect(options.sourceRoot).toBe(root);events.push("compile");await options.consume({});},withCapturedCargoArtifactsTaskV1:async(_t:unknown,body:Function)=>body(view),withCapturedCargoCompilationTaskV1:async(_t:unknown,body:Function)=>body(compilation),decodeCargoProvenanceV1:()=>observation,fileDigest:async()=> "binary-hash"};
  const api=await loadProductFunctionsV1(new URL("./📜️script.ts",import.meta.url),["withRetainedNativeTranspileV1"],ports),allowed=Boolean(db.query("select ?='none'").values(row.mutation)[0]![0]);expect(allowed).toBe(row.accepted);
  const result=api.withRetainedNativeTranspileV1(workspace,invocation,control,root,async(tool:any)=>{expect(tool.path).toBe(binary);expect(tool.sha256).toBe("binary-hash");events.push("consume");return "done";});
  if(allowed){await expect(result).resolves.toBe("done");expect(events.at(-1)).toBe("compiler-check");}else await expect(result).rejects.toThrow();
  expect(events.includes("consume")).toBe(allowed);
 }}finally{db.close();}
});
