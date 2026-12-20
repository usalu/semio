import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {basename,dirname,join} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./retained-recovery.json" with {type:"json"};
for(const row of cases)test("Green retained recovery "+row.name,async()=>{
 using sql=new Database(":memory:");
 const oracle=sql.query<{record:boolean;publish:boolean},[string]>(`select ?1 = 'ok' as record, ?1 = 'ok' as publish`);
 const workspace="/workspace",root="/short/a",source="/product/repo",cut={root,digest:"a".repeat(64)},control={signal:new AbortController().signal};
 const binary={name:"repo",sha256:"b".repeat(64),bytes:50},dispatcher={name:"repo-dispatch",sha256:"c".repeat(64),bytes:10},receipt={name:"release-source.json",sha256:"d".repeat(64),bytes:5};
 const proof={sourceDigest:cut.digest,binaryDigest:binary.sha256,receiptDigest:receipt.sha256,receiptBytes:receipt.bytes,frontend:binary,dispatcher};
 const retained={sourceClosure:row.fault==="source"?"e".repeat(64):cut.digest,kind:"native-repo",name:"repo-release",identity:row.fault==="identity"?"wrong":"signed",artifacts:[binary,receipt,dispatcher].map(({name,...files})=>({path:name,...files}))};
 const reject=()=>Error("invalid fixture proof");
 const events:string[]=[];
 let held=false,extent=false,committed=false,activeChecks=0;
 const {recoverRetainedGreenContractsV1}=await loadProductFunctionsV1(new URL("../📎️recovery.ts",import.meta.url),["recoverRetainedGreenContractsV1"],{
  basename,dirname,join,identityInputs:["rust-toolchain.toml",".cargo/config.toml"],GREEN_CONTRACTS_V1:[{path:"contract.json"}],
  release:{definitions:{publication:{const:{filename:receipt.name}}}},unavailable:reject,checkResourceLeaseControl:()=>1,
  checkoutSnapshotBaseV1:()=>"/short",checkoutSnapshotIdV1:()=> "a",
  async withNativeRepoReleaseArtifactProofV1(options:unknown,body:(value:unknown,recheck:()=>Promise<void>)=>Promise<unknown>){
   expect(options).toMatchObject({source,expectedRelease:{binaryDigest:binary.sha256,receiptDigest:receipt.sha256}});
   held=true;try{return await body(proof,async()=>{expect(held&&extent).toBe(true);if(row.fault==="artifact")throw reject();});}finally{held=false;}
  },
  async withExistingCheckoutExtentV1(origin:string,path:string,digest:string,selection:unknown,signal:AbortSignal,body:(value:unknown)=>Promise<unknown>){
   expect([origin,path,digest,signal]).toEqual([workspace,root,cut.digest,control.signal]);expect(held).toBe(true);
   expect(selection).toEqual({version:1,entries:["rust-toolchain.toml",".cargo/config.toml","contract.json"].map(path=>({path,kind:"file",required:true}))});
   extent=true;try{return await body(cut);}finally{extent=false;}
  },
  builtArtifactsIdentityV1:(path:string)=>{expect(path).toBe(root);return "raw";},
  readBuiltArtifactsManifestV1:async()=>retained,
  releaseArtifactSigningV1:()=>({identity:(raw:string)=>{expect(raw).toBe("raw");return "signed";},verify:()=>row.fault!=="signer"}),
  requireCheckoutExtentV1:async(value:unknown)=>{expect(held&&extent).toBe(true);expect(value).toBe(cut);if(row.fault==="witness")throw reject();},
  async recordRetainedGreenContractsV1(options:{identity:string;confirm:()=>Promise<void>}){
   events.push("observe");expect(held&&extent).toBe(true);expect(options.identity).toBe("signed");
   await options.confirm();committed=true;return true;
  },
 });
 const request={workspace,binary:source,platform:"darwin",leaseDirectory:"/lease",control,expectedRelease:{binaryDigest:binary.sha256,receiptDigest:receipt.sha256},check:()=>{},checkActive:()=>{
  activeChecks++;if(row.fault==="active"||row.fault==="active-late"&&activeChecks>1)throw reject();
 }};
 const result=await recoverRetainedGreenContractsV1(request,async()=>{expect(committed&&held&&extent).toBe(true);events.push("publish");return "published";}).catch(()=>undefined);
 const expected=oracle.get(row.fault)!;
 expect(Boolean(expected.record)).toBe(committed);
 expect(Boolean(expected.publish)).toBe(result==="published");
 expect(events.includes("observe")).toBe(row.observed);
 expect(held||extent).toBe(false);
});
