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
 const ack={accepted:true,index:1,offset:1,ended:true,text:"x",origin:"w",checkpoint:{pending:[],started:false}};
 writeFileSync(binary,"#!/bin/sh\nIFS= read -r open\nprintf '%s\\n' '{\"ready\":true}'\nIFS= read -r frame\nprintf '%s\\n' '"+JSON.stringify(ack)+"'\nsleep 1\n",{mode:0o700});
 const chunk={version:1,nonce,index:0,offset:0,origin:"w",data:"eA==",last:true},value=encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:Buffer.from(JSON.stringify(chunk))});
 let shown="";const follower=followCheckoutTestChunksV1({nonce,signal:new AbortController().signal,pollMilliseconds:1,read:async()=>value,onText:text=>shown+=text},binary);
 await follower.stop();
 const suffix=follower.finish(Buffer.from([0xef,0xbb,0xbf,0x7a]));
 console.log(JSON.stringify({shown,suffix,expectedSuffix:"\ufeffz",observedMatches:suffix==="\ufeffz",bytes:follower.bytes()}));
 if(shown!=="x"||suffix!=="\ufeffz")throw Error("checkpoint fallback lost suffix");
}finally{rmSync(directory,{recursive:true,force:true});}
