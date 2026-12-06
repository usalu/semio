/** ⏱️ Compare local fleet stream actors using identical sequential chunks. */
import {spawn} from "node:child_process";
import {createInterface} from "node:readline";
import {pathToFileURL} from "node:url";
import {join} from "node:path";
const root=process.cwd();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const mod=path=>pathToFileURL(join(build,path)).href;
const {followCheckoutTestChunksV1}=await import(mod("🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts"));
const {encodeProtobufV1,REAPI_V1}=await import(mod("🌐️remote-execution/📡️wire/📦️protobuf/🟦️.ts"));
const nonce="0123456789abcdef0123456789abcdef", text="fleet € output\n", payload=Buffer.from(text), count=32;
const frames=Array.from({length:count},(_,index)=>({version:1,nonce,index,offset:index*payload.length,origin:"bench",data:payload.toString("base64"),last:index===count-1}));
const now=()=>performance.now();
async function actor(binary){
 const started=now(),child=spawn(binary,["--native-fleet-output-stream"],{stdio:["pipe","pipe","pipe"]});
 let err="";child.stderr.on("data",x=>err+=x);
 const lines=createInterface({input:child.stdout})[Symbol.asyncIterator]();
 child.stdin.write(JSON.stringify({nonce})+"\n");
 const ready=await lines.next();if(JSON.parse(ready.value).ready!==true)throw Error("actor not ready: "+err);
 const times=[];let first=0;
 for(const chunk of frames){
  const at=now();child.stdin.write(JSON.stringify({chunk:JSON.stringify(chunk)})+"\n");
  const row=await lines.next(),result=JSON.parse(row.value);if(!result.accepted||result.text!==text)throw Error("actor mismatch");
  const done=now();if(!first)first=done-started;else times.push(done-at);
 }
 child.stdin.end();const code=await new Promise(resolve=>child.once("close",resolve));if(code!==0)throw Error("actor exit "+code+" "+err);
 return {first,times};
}
async function retained(){
 const started=now();let resolveRead,resolveText;
 const follow=followCheckoutTestChunksV1({nonce,signal:new AbortController().signal,pollMilliseconds:1,read:()=>new Promise(resolve=>resolveRead=resolve),onText:value=>resolveText(value)});
 const times=[];let first=0;
 for(const chunk of frames){
  const raw=Buffer.from(JSON.stringify(chunk)),frame=encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:raw});
  const result=new Promise(resolve=>resolveText=resolve),at=now();resolveRead(frame);
  if(await result!==text)throw Error("retained mismatch");
  const done=now();if(!first)first=done-started;else times.push(done-at);
  await Promise.resolve();
 }
 await follow.stop();if(follow.bytes()!==count*payload.length)throw Error("retained offset");
 return {first,times};
}
const binary=process.argv[2];if(!binary)throw Error("candidate required");
for(let i=0;i<2;i++){await retained();await actor(binary);}
const result={retained:{first:[],steady:[]},actor:{first:[],steady:[]}};
for(let i=0;i<24;i++)for(const type of i%2?["actor","retained"]:["retained","actor"]){
 const sample=await (type==="actor"?actor(binary):retained());
 result[type].first.push(sample.first);result[type].steady.push(...sample.times);
}
const stats=values=>{values.sort((a,b)=>a-b);return {n:values.length,p50:values[Math.ceil(values.length*.5)-1],p95:values[Math.ceil(values.length*.95)-1]};};
console.log(JSON.stringify({rounds:24,chunks:count,payloadBytes:payload.length,retained:{first:stats(result.retained.first),steady:stats(result.retained.steady)},actor:{first:stats(result.actor.first),steady:stats(result.actor.steady)}},null,2));
