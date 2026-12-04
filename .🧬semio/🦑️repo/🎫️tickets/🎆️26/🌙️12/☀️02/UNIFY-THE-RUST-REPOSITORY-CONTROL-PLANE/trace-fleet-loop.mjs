import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),exe=process.argv[2],rounds=Number(process.argv[3]??2),omit=process.argv[4],section=process.argv[5];
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts";
const {collectFleetFactsV1,FLEET_READERS_V1}=await import(pathToFileURL(join(root,path)).href);
const native={...process.env,SEMIO_FLEET_NATIVE_READER:exe};
for(let i=0;i<rounds;i++){
 const lags=[],pub={},finished={},readers={};
 const began=performance.now();
 let expected=began+20;
 const pulse=setInterval(()=>{
  const at=performance.now(),ms=at-expected;
  if(ms>=10)lags.push({at:Math.round(at-began),ms:Math.round(ms)});
  expected=at+20;
 },20);
 for(const [id,read] of Object.entries(FLEET_READERS_V1)){
  if(id===omit||section&&id!==section)continue;
  readers[id]=async context=>{
   try{return await read({...context,publish(data){(pub[id]??=[]).push(Math.round(performance.now()-began));context.publish(data);}});}
   finally{finished[id]=Math.round(performance.now()-began);}
  };
 }
 const result=await collectFleetFactsV1({root,environment:native,language:"en",now:Date.now},readers);
 const elapsed=Math.round(performance.now()-began);
 await new Promise(done=>setTimeout(done,25));
 clearInterval(pulse);
 console.log(JSON.stringify({elapsed,sources:result.sources.map(row=>({...row,first:pub[row.id]?.[0],last:pub[row.id]?.at(-1),finished:finished[row.id],timeoutLate:row.error==="The reader did not answer within 5 s"?Math.max(0,row.milliseconds-5000):undefined})),lags}));
}
