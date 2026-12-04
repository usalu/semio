import {listOriginsV1,readCurrentHeadV1,readHeadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {join} from "node:path";
import {readFile} from "node:fs/promises";

const [store,selected]=process.argv.slice(2) as [string,string|undefined];
if(selected===undefined){
 for(let round=0;round<Number(process.env.SEMIO_PROBE_ROUNDS??4);round++){
  const modes=round%2===0?["before","after"]:["after","before"];
  for(const mode of modes){
   const child=Bun.spawn([process.execPath,import.meta.path,store,mode],{stdout:"pipe",stderr:"inherit"});
   process.stdout.write(await new Response(child.stdout).text());
   if(await child.exited!==0)process.exit(1);
  }
 }
}else{
 const origins=await listOriginsV1(store),reader=selected==="after"&&process.env.SEMIO_PROBE_HEADS_SAME_READER!=="1"?readCurrentHeadV1:readHeadV1;
 const started=performance.now(),observations:Awaited<ReturnType<typeof readHeadV1>>[]=new Array(origins.length);
 let next=0;
 await Promise.all(Array.from({length:Number((selected==="after"?process.env.SEMIO_PROBE_HEADS:process.env.SEMIO_PROBE_HEADS_BEFORE)??4)},async()=>{
  for(;;){
   const index=next++,origin=origins[index];
   if(origin===undefined)return;
   observations[index]=await reader(store,origin);
  }
 }));
 const elapsedMs=Math.round(performance.now()-started);
 let exact=0,advanced=0,missing=0;
 for(const [index,origin] of origins.entries()){
  const head=observations[index];
  if(head===undefined){missing++;continue;}
  const current=await readFile(join(store,"v1","origins",origin,"head.json"),"utf8").then(JSON.parse).catch(()=>undefined);
  if(current?.hlc!==head.hlc){advanced++;continue;}
  if(["version","segment","bytes","events","hlc"].some(key=>current[key]!==head[key as keyof typeof head]))throw Error(`Current head fields differ on the same revision of ${origin}`);
  exact++;
 }
 console.log(JSON.stringify({selected,elapsedMs,originDirectories:origins.length,exact,advanced,missing}));
}
