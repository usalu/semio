/** H242 micro-benchmark of the footprint cap: 4 workers, 12 jobs of 250 ms with a scripted footprint of 300 MB and ONE job of 1436 MB (the overrun of the read of 11/29, cap 1400); prints wall time, started children, jobs that ran while the overrunning job ran, per pool (live = before, staged copy = after). usage: bun bench-cap.ts <pool.mjs> <label> */
import{mkdtempSync,readFileSync,rmSync}from"node:fs";import{tmpdir}from"node:os";import{join}from"node:path";import{pathToFileURL}from"node:url";
const root="/Users/ueli/Documents/semio",F=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm";
const pool=await import(process.argv[2]!),label=process.argv[3]!;
const dir=mkdtempSync(join(tmpdir(),"bench-cap-")),events:any[]=[];
const farm=pool.createFarmV1({entry:F+"/👷️worker/🟨️.mjs",service:pathToFileURL(F+"/🧪️tests/🧯️cap/🧫️fixtures/🟨️.mjs").href,session:{identity:"b"},workers:4,megabytes:100000,environment:{...process.env},accept:(i:unknown)=>i==="b",report:(event:string,fields:any)=>{events.push({event,fields});},policy:{...pool.GRAPH_FARM_POLICY_V1,footprintMilliseconds:25,terminateGraceMilliseconds:1000,holdRecheckMilliseconds:20},capMegabytes:1400,aloneCapMegabytes:4200,footprintOf:async(pid:number)=>{try{return Number(readFileSync(join(dir,"pid-"+pid),"utf8"))*1048576;}catch{return undefined;}}});
const t0=Date.now();
const answers:any[]=await Promise.all([...Array.from({length:12},(_,n)=>farm.run({n,name:"job-"+n,megabytes:[300],delay:250,dir})),farm.run({n:99,name:"heavy",megabytes:[1436,1436],delay:250,dir})]);
const heavy=answers[12].reply,beside=answers.slice(0,12).filter(a=>a.reply&&a.reply.start<heavy.end&&a.reply.end>heavy.start).length;
console.log(JSON.stringify({label,wallMilliseconds:Date.now()-t0,startedChildren:farm.stats().started,cappedEvents:events.filter(e=>e.event==="capped").length,heavyRanAlone:events.some(e=>e.event==="capped"&&(e.fields.exclusive===true||(e.fields.exclusive===undefined&&e.fields.alone===false))),jobsRunningBesideTheRetriedJob:beside,escalated:farm.stats().escalated??0}));
await farm.close();rmSync(dir,{recursive:true,force:true});process.exit(0);
