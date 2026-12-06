/** ⏱️ Measures the actual native output bridge under identical ordered frames. */
import {pathToFileURL} from "node:url";
import {join} from "node:path";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🌊️stream/🟦️.ts";
const {openNativeCheckoutOutputV1}=await import(pathToFileURL(join(process.cwd(),base)).href);
const binary=process.argv[2],nonce="a".repeat(32),bytes=Buffer.from("fleet € output\n"),count=64;
const frames=Array.from({length:count},(_,index)=>Buffer.from(JSON.stringify({version:1,nonce,index,offset:index*bytes.length,origin:"bench",data:bytes.toString("base64"),last:index===count-1})));
async function round(){
 const start=performance.now(),actor=openNativeCheckoutOutputV1(binary,nonce,new AbortController().signal),times=[];let first=0;
 try{for(const [index,frame] of frames.entries()){
  const at=performance.now(),answer=await actor.accept(frame);
  if(!answer?.accepted||answer.index!==index+1||answer.offset!==(index+1)*bytes.length||answer.text!=="fleet € output\n")throw Error("actor mismatch");
  const done=performance.now();if(index===0)first=done-start;else times.push(done-at);
 }}finally{await actor.close();}
 return {first,times};
}
for(let i=0;i<3;i++)await round();
const first=[],steady=[];
for(let i=0;i<30;i++){const r=await round();first.push(r.first);steady.push(...r.times);}
const stat=a=>{a.sort((x,y)=>x-y);return {n:a.length,p50:a[Math.ceil(a.length*.5)-1],p95:a[Math.ceil(a.length*.95)-1]};};
console.log(JSON.stringify({first:stat(first),steady:stat(steady),payloadBytes:bytes.length}));
