/** 🔬️ Demonstrate an inconsistent acknowledged decoder checkpoint. */
import {mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution";
const load=path=>pathToFileURL(join(root,base,path)).href;
const {followCheckoutTestChunksV1}=await import(load("🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts"));
const {encodeProtobufV1,REAPI_V1}=await import(load("📡️wire/📦️protobuf/🟦️.ts"));
const directory=mkdtempSync(join(process.env.SEMIO_PROOF_DIR,"checkpoint-")),binary=join(directory,"fake"),nonce="a".repeat(32);
try{
 const ack={accepted:true,index:1,offset:0,ended:true,text:"x",origin:"w",checkpoint:{pending:[],started:true}};
 writeFileSync(binary,"#!/bin/sh\nIFS= read -r open\nprintf '%s\\n' '{\"ready\":true}'\nIFS= read -r frame\nprintf '%s\\n' '"+JSON.stringify(ack)+"'\nsleep 1\n",{mode:0o700});
 const chunk={version:1,nonce,index:0,offset:0,origin:"w",data:"eA==",last:true},value=encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:Buffer.from(JSON.stringify(chunk))});
 let shown="";const follower=followCheckoutTestChunksV1({nonce,signal:new AbortController().signal,pollMilliseconds:1,read:async()=>value,onText:text=>shown+=text},binary);
 await follower.stop();
 const full=Buffer.from("xZ"), suffix=follower.bytes()>0?follower.finish(full.subarray(follower.bytes())):full.toString("utf8");
 console.log(JSON.stringify({shown,suffix,expectedSuffix:"Z",observedMatches:suffix==="Z",bytes:follower.bytes()}));
 if(shown!=="x"||suffix!=="Z"||follower.bytes()!==1)throw Error("offset fallback duplicated output");
}finally{rmSync(directory,{recursive:true,force:true});}
