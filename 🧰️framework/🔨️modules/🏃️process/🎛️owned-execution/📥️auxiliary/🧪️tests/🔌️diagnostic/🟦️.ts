/** 🧪️ The opt-in diagnostic descriptor survives each owned birth without changing normal births. */
import{test,expect}from"bun:test";
import{fstatSync}from"node:fs";
import{runOwnedCommand}from"../../../🟦️.ts";
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../🧪️testing/📥️invocation/🟦️.ts";
import{createIssuedResourceControlV1,scriptInvocationEnvironment}from"../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
declareBuildTestEnvelopeV1({owner:"test:owned-diagnostic-descriptor",maximumElapsedMilliseconds:60000,capabilities:{}});
for(const mode of ["native","auxiliary","ordinary","cancel"] as const)test("owned diagnostic descriptor "+mode,()=>withBuildTestInvocationV1(async original=>{
 if(process.platform==="win32")return;
 const facts=fstatSync(2,{bigint:true}),controller=new AbortController(),control=createIssuedResourceControlV1(original,"process:diagnostic-descriptor",15000,controller.signal),expected=JSON.stringify({dev:String(facts.dev),ino:String(facts.ino)}),child=`const fs=require('node:fs');let row;try{const s=fs.fstatSync(4,{bigint:true});row={dev:String(s.dev),ino:String(s.ino)}}catch{row=null}process.stdout.write(JSON.stringify(row)+'\\n');${mode==="cancel"?"setInterval(()=>{},1000)":""}`;
 let output="",failed=false;
 try{await runOwnedCommand(process.execPath,["--eval",child],process.cwd(),"diagnostic-descriptor",10000,{control,signal:control.signal,env:scriptInvocationEnvironment(original,process.env),...(mode==="ordinary"?{}:{diagnosticDescriptor:2 as const}),...(["auxiliary","cancel"].includes(mode)?{auxiliaryInput:{version:1,text:"witness"}}:{}),stdout:"ignore",output:{maximumBytes:4096,maximumLines:32},outputConsumer:(bytes,stream)=>{if(stream==="stdout"){output+=Buffer.from(bytes).toString();if(mode==="cancel")controller.abort();}}});}catch{failed=true;}
 if(mode==="ordinary")expect(output.trim()).not.toBe(expected);else expect(output.trim()).toBe(expected);expect(failed).toBe(mode==="cancel");
}),25000);
