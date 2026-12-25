import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {generateKeyPairSync,sign} from "node:crypto";
import type {FleetRegistryV1} from "../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {retainedRustReceiptTextV1,RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,type RetainedRustExecutionInvocationV1,type RetainedRustHarnessOutcomeV1} from "../📸️retained/🧾️receipt/🟦️.ts";
import {retainedRustQualificationTextV1,retainedRustQualifiedOfferV1,retainedRustQualifiedOfferMatchesV1,RETAINED_RUST_QUALIFICATION_POLICY_V1} from "../📸️retained/🚚️transport/🚦️qualification/🟦️.ts";
import vectors from "./retained-qualification.json" with {type:"json"};
import fixture from "./retained-receipt.json" with {type:"json"};

test("retained Rust qualification requires the exact fresh native installation and passing canary",async()=>{
 const sql=new Database(":memory:"),worker=generateKeyPairSync("ed25519"),other=generateKeyPairSync("ed25519"),now=1_000_000;
 const invocation=fixture.invocation as RetainedRustExecutionInvocationV1;
 const registry:FleetRegistryV1={refresh:async()=>{},learn:async()=>{},groupOf:()=>"g1",status:()=>({status:"ok"}),origins:()=>({}),keys:()=>({status:"ok"}),key:(name,role)=>
  name===invocation.worker&&role==="worker"?worker.publicKey:undefined};
 const signed=(label:string,text:string,wrong=false)=>sign(null,Buffer.from(["semio-fleet-v1-document",label,text].join("\n")),(wrong?other:worker).privateKey).toString("base64url");
 const policy=RETAINED_RUST_QUALIFICATION_POLICY_V1;
 try{
  for(const vector of vectors){
   const {change,age,lease}=vector,observedAtMs=now-age,expiresAtMs=observedAtMs+lease;
   const harness:RetainedRustHarnessOutcomeV1=change==="failed"?{...fixture.evidence as RetainedRustHarnessOutcomeV1,verdict:"failed",exitCode:101}:fixture.evidence as RetainedRustHarnessOutcomeV1;
   const terminal={version:1 as const,invocation,harness,signature:signed(RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,retainedRustReceiptTextV1(invocation,harness),change==="terminal-signature")};
   const document={version:1 as const,observedAtMs,expiresAtMs,nativeGeneration:"a".repeat(64),installReceiptDigest:"b".repeat(64),terminal};
   const installed={nativeGeneration:change==="generation"?"c".repeat(64):document.nativeGeneration,
    installReceiptDigest:change==="install"?"c".repeat(64):document.installReceiptDigest,implementationDigest:change==="runtime"?"c".repeat(64):invocation.implementationDigest,
    worker:change==="worker"?"g1-other":invocation.worker,
    authority:{...invocation.authority,triple:change==="triple"?"x86_64-apple-darwin":invocation.authority.triple,
     compiler:{...invocation.authority.compiler,...change==="compiler"?{generation:"c".repeat(64)}:change==="linker"?{linker:"c".repeat(64)}:{}},
     store:{...invocation.authority.store,...change==="allocation"?{allocation:"other"}:change==="backing"?{backing:"c".repeat(64)}:{}}}};
   const original=change==="canary-source"?{...invocation,selector:{...invocation.selector,digest:"c".repeat(64)}}:invocation;
   const value={...document,...change==="shape"?{unrecognised:true}:{},signature:signed(policy.signatureLabel,retainedRustQualificationTextV1(document),change==="signer")};
   let samples=0;
   const offer=retainedRustQualifiedOfferV1(value,installed,{invocation:original,completedAtMs:change==="canary-time"?observedAtMs-1:observedAtMs},registry,()=>change==="clock"&&++samples>1?expiresAtMs:now);
   const oracle=sql.query("select (?1>=0 and ?1<?2 and ?2<=300000 and ?3='none') as ready").get(age,lease,change) as {ready:number};
   if(oracle.ready){
    const properties=await offer;
    expect(properties,vector.id).toEqual([
     {name:"semio-retained-rust-worker",value:"1"},{name:"semio-retained-rust-runtime",value:invocation.implementationDigest},
     {name:"semio-retained-rust-compiler",value:invocation.authority.compiler.generation},{name:"semio-retained-rust-until",value:String(expiresAtMs)},
    ]);
    const required={implementationDigest:invocation.implementationDigest,compilerGeneration:invocation.authority.compiler.generation};
    expect(retainedRustQualifiedOfferMatchesV1(properties,required,now)).toBe(true);
    expect(retainedRustQualifiedOfferMatchesV1(properties,required,expiresAtMs)).toBe(false);
    expect(retainedRustQualifiedOfferMatchesV1([...properties,properties[3]!],required,now)).toBe(false);
    expect(retainedRustQualifiedOfferMatchesV1(properties,{...required,compilerGeneration:"d".repeat(64)},now)).toBe(false);
   }else await expect(offer,vector.id).rejects.toThrow();
  }
 }finally{sql.close();}
});
