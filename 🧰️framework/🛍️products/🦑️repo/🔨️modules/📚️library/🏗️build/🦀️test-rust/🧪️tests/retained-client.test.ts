import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {generateKeyPairSync,sign} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import type {RemoteExecutionContentV1} from "../../🌐️remote-execution/🗄️content/🟦️.ts";
import type {FleetRegistryV1} from "../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {submitRetainedRustTestV1} from "../📸️retained/🚚️transport/🔌️client.ts";
import {readSignedRetainedRustWorkerRequestV1,type RetainedRustWorkerRequestV1} from "../📸️retained/👷️worker/📥️request.ts";
import {retainedRustReceiptTextV1,RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,type RetainedRustExecutionInvocationV1,type RetainedRustHarnessOutcomeV1} from "../📸️retained/🧾️receipt/🟦️.ts";
import vectors from "./retained-client.json" with {type:"json"};
import fixture from "./retained-receipt.json" with {type:"json"};

test("retained Rust client authenticates submission and its one exact terminal",async()=>{
 const sql=new Database(":memory:"),submit=generateKeyPairSync("ed25519"),worker=generateKeyPairSync("ed25519"),now=Date.now();
 const invocation=fixture.invocation as RetainedRustExecutionInvocationV1,harness=fixture.evidence as RetainedRustHarnessOutcomeV1,workspace=resolve(".");
 const request:RetainedRustWorkerRequestV1={version:1,kind:"retained-rust-worker",platform:"darwin-arm64",language:"en",submitter:"g1-sender",worker:invocation.worker,
  nonce:invocation.nonce,issuedAtMs:now,expiresAtMs:now+60_000,budgetSeconds:30,cut:{"g1-sender":{segment:1,bytes:1024}},selector:invocation.selector,
  compilerGeneration:invocation.authority.compiler.generation,implementationDigest:invocation.implementationDigest};
 const registry:FleetRegistryV1={refresh:async()=>{},learn:async()=>{},groupOf:()=>"g1",status:()=>({status:"ok"}),origins:()=>({}),keys:()=>({status:"ok"}),key:(name,role)=>
  name===request.submitter&&role==="submit"?submit.publicKey:name===request.worker&&role==="worker"?worker.publicKey:undefined};
 const signed=(label:string,text:string,key:typeof submit.privateKey)=>sign(null,Buffer.from(["semio-fleet-v1-document",label,text].join("\n")),key).toString("base64url");
 const receipt={version:1,invocation,harness,signature:signed(RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,retainedRustReceiptTextV1(invocation,harness),worker.privateKey)};
 try{
  for(const vector of vectors){
   let ships=0,submits=0,releases=0;
   const result=await submitRetainedRustTestV1({workspace,memoRoot:workspace,environment:{},request,signal:new AbortController().signal,ports:{
    async open(){return {endpoint:"fixture",content:{} as RemoteExecutionContentV1,instance:"main",token:undefined,executionToken:vector.session==="bearer"?"bearer":undefined,
     workspace:vector.session==="other-root"?resolve(workspace,"elsewhere"):workspace,...vector.session==="signed"||vector.session==="other-root"?{executionAuth:"fleet-submit"}:{}};},
    registry:()=>registry,
    document:(_root,role,label,text)=>{expect(role).toBe("submit");return {origin:request.submitter,signature:signed(label,text,submit.privateKey)};},
    headers:(_root,role,audience,method,url)=>{expect([role,audience,method,url]).toEqual(["submit","execution","POST","http://x/Execute"]);return {"fixture-signed":"yes"};},
    async ship({spec}){
     ships++;
     expect(spec.noCache).toBe(true);
     const bytes=readFileSync([...spec.files.values()][0]!,"utf8");
     expect(await readSignedRetainedRustWorkerRequestV1(JSON.parse(bytes),{worker:request.worker,platform:request.platform,now,maximumMilliseconds:60_000},registry)).toEqual(request);
     return {digest:{hash:"0".repeat(64),size_bytes:1},files:1,bytes:1,uploaded:1,release:async()=>{releases++;},repair:async()=>undefined};
    },
    async execute(args){
     submits++;
     expect(args.submission).toBe("once");
     expect(args.token).toBeUndefined();
     expect(args.sign?.("Execute","body")).toEqual({"fixture-signed":"yes"});
     return {kind:"done",origin:request.worker,cached:vector.terminal==="cached",actionResult:{stdout_raw:new TextEncoder().encode(JSON.stringify(
      vector.terminal==="tampered"?{...receipt,invocation:{...invocation,implementationDigest:"a".repeat(64)}}:receipt)),exit_code:vector.terminal==="exit"?101:0}};
    },
   }});
   const expected=sql.query("select (?1='signed' and ?2='verified') as verified, (?1='signed') as ships, (?1='signed') as submits, (?1='signed') as releases").get(vector.session,vector.terminal);
   expect<unknown>({verified:Number(result.kind==="verified"),ships,submits,releases},vector.id).toEqual(expected);
  }
 }finally{sql.close();}
});
