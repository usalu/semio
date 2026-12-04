import {execFile} from "node:child_process";
import {promisify} from "node:util";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd(),exe=process.argv[2],rounds=Number(process.argv[3]??3),mode=process.argv[4]??"public";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const call=promisify(execFile),origin="g1-m05";
const median=values=>[...values].sort((a,b)=>a-b)[Math.floor(values.length/2)];
if(mode==="public"){
 const durations={full:[],origin:[]};
 for(let i=0;i<rounds;i++){
  for(const [which,extra] of [["full",["--detail"]],["origin",[`--origin=${origin}`,"--section=workers"]]]){
   const started=performance.now(),{stdout}=await call(exe,["fleet","status","--json","--lang=en",...extra],{cwd:root,maxBuffer:2**21,timeout:25000});
   const ms=Math.round(performance.now()-started),report=JSON.parse(stdout),rows=(report.workers??report.sections?.workers)?.rows??[];
   durations[which].push(ms);
   console.log(JSON.stringify({which,ms,rows:rows.length,workerTrees:rows.filter(row=>row.tree!==undefined).length,sources:report.sources?.map(({id,ok,milliseconds})=>({id,ok,milliseconds}))}));
  }
 }
 console.log(JSON.stringify({medians:Object.fromEntries(Object.entries(durations).map(([key,values])=>[key,median(values)]))}));
}else if(mode==="paint"){
 const durations={summary:[],detail:[]};
 for(let i=0;i<rounds;i++){
  for(const [which,extra] of [["summary",[]],["detail",["--detail"]]]){
   const started=performance.now(),child=Bun.spawn([exe,"fleet","status","--json","--lang=en",...extra],{cwd:root,stdout:"pipe",stderr:"pipe"});
   const stream=child.stdout.getReader(),first=await stream.read(),paint=Math.round(performance.now()-started);
   const decoder=new TextDecoder(),chunks=[decoder.decode(first.value,{stream:true})];
   for(let next=await stream.read();!next.done;next=await stream.read())chunks.push(decoder.decode(next.value,{stream:true}));
   chunks.push(decoder.decode());
   if(await child.exited!==0)throw Error(await new Response(child.stderr).text());
   const output=JSON.parse(chunks.join("")),backlog=Array.isArray(output.sources)?output.sources.find(row=>row.id==="backlog"):output.sources.failed.find(row=>row.id==="backlog")??{ok:true};
   durations[which].push(paint);
   console.log(JSON.stringify({which,paint,backlog}));
  }
 }
 console.log(JSON.stringify({firstOutputMedians:Object.fromEntries(Object.entries(durations).map(([key,values])=>[key,median(values)]))}));
}else{
 const reader=await import(pathToFileURL(join(root,base,"🚢️fleet-status/📥️readers/🟦️.ts")).href);
 const env={...process.env,SEMIO_FLEET_NATIVE_READER:exe};
 const context={root,environment:env,language:"en",now:Date.now},store=await reader.fleetStoreOfReaderV1(context);
 const timed=async(id,fn)=>{const began=performance.now();try{const result=await fn();console.log(JSON.stringify({id,ms:Math.round(performance.now()-began),size:result?.size}));return result;}catch(error){console.log(JSON.stringify({id,ms:Math.round(performance.now()-began),error:String(error)}));}};
 if(store!==undefined){
  await timed("workers",()=>reader.readFleetWorkersV1({...context,signal:AbortSignal.timeout(20000),publish(value){const rows=value.workers?.rows??[];if(rows.length!==1&&rows.length!==16)return;console.log(JSON.stringify({rows:rows.length,hostFacts:rows.filter(row=>row.hostName!==undefined).length,ms:Math.round(performance.now())}));}}));
  await timed("trees",()=>reader.readWorkerTreesV1(store,{...context,signal:AbortSignal.timeout(20000)}));
 }
}
