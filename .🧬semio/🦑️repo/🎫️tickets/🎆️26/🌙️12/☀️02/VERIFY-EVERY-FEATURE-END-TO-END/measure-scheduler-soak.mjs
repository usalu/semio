import {spawn} from "node:child_process";
import {once} from "node:events";
import {mkdir,mkdtemp,readdir,readFile,stat} from "node:fs/promises";
import {join,resolve} from "node:path";
const client=resolve(process.argv[2]);
const generated=join(import.meta.dir,"🗑️generated");
await mkdir(generated,{recursive:true});
const directory=await mkdtemp(join(generated,"scheduler-fairness-"));
const startAt=Date.now()+1500;
const children=Array.from({length:16},(_,i)=>spawn(process.execPath,[client,directory,"agent"+String(i).padStart(2,"0"),String(startAt),"4",process.argv[3]??"8"],{stdio:["ignore","ignore","inherit"]}));
const exits=await Promise.all(children.map(child=>once(child,"exit")));
const timings=await Promise.all((await readdir(directory)).filter(x=>x.startsWith("timing.")).map(async file=>{
 const path=join(directory,file),row=JSON.parse(await readFile(path,"utf8"));
 const finished=Math.round((await stat(path)).mtimeMs-startAt);
 return {...row,started:finished-row.elapsedMs,finished};
}));
timings.sort((a,b)=>a.finished-b.finished);
console.log(JSON.stringify({directory,exits,timings,ratio:Math.max(...timings.map(row=>row.elapsedMs))/Math.min(...timings.map(row=>row.elapsedMs))},null,2));
if(exits.some(([code])=>code!==0))process.exitCode=1;
