#!/usr/bin/env bun
/** ⏱️ Measures the existing signed terminal admission without any transport or issuer filesystem effects. */
import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";

const sourceModule=process.argv[2];
const {admitNativeSourceEvidenceV1}=await import(pathToFileURL(sourceModule));
const digest=(bytes)=>createHash("sha256").update(bytes).digest("hex");
const source={version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1};
const nonce="b".repeat(32),file="src/ünicode.rs",actual={platform:process.platform,arch:process.arch};
const request={version:1,source,...actual},sha256="d".repeat(64);
const receipt={version:1,token:nonce,sha256,name:`cargo-provisional-${nonce}-${sha256.slice(0,12)}.json`};
const compare=(needsReceipt)=>{
 const result=JSON.stringify({status:"passed",files:[{file,mode:"cargo",status:"passed",pass:1,fail:0,
  ...(needsReceipt?{provisionalCargoReceipt:receipt}:{})}]},null,2);
 const terminal={version:1,token:nonce,snapshotDigest:`sha256:${"c".repeat(64)}`,resultSha256:digest(result),
  ...(needsReceipt?{receiptCount:1,receiptsDigest:digest(JSON.stringify([[file,receipt.name,sha256]]))}:{})};
 const input={request,nonce,file,before:source,after:source,actual,terminal,result,status:0};
 const start=performance.now();
 const first=admitNativeSourceEvidenceV1(input);
 const coldMs=performance.now()-start;
 if(first.terminal!==terminal||first.source!==source) throw Error("Detached terminal or Source");
 const calls=10000,samples=[];
 for(let trial=0;trial<7;trial++){
  const started=performance.now();
  for(let call=0;call<calls;call++) if(admitNativeSourceEvidenceV1(input).terminal!==terminal) throw Error("Detached terminal");
  samples.push((performance.now()-started)/calls);
 }
 return {utf8Bytes:Buffer.byteLength(result),coldMs,samplesMs:samples,medianMs:samples.toSorted((a,b)=>a-b)[3]};
};
console.log(JSON.stringify({held:compare(false),provisional:compare(true)},null,2));
