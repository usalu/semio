import {readFileSync,openSync,writeSync,closeSync,statSync} from "node:fs";
import {join} from "node:path";
import {performance} from "node:perf_hooks";
import {parentPort} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs";
const [mode,folder]=process.argv.slice(2), f=JSON.parse(readFileSync(new URL("./graph-spool-fixture.json",import.meta.url),"utf8"));
if(process.env.SPOOL_SKEW==="1"){f.targetsPerProject*=f.projects;f.projects=1;}
const paths=Array.from({length:f.inputsPerTarget},(_,i)=>"{workspaceRoot}/🧩️/"+String(i).padStart(4,"0")+"x".repeat(f.pathBytes));
const projects={};for(let i=0;i<f.projects;i++){const name="p"+i,targets={};for(let j=0;j<f.targetsPerProject;j++)targets["t"+j]={execution:{kind:"command",command:"build"},inputs:paths.slice(),cache:true};projects[name]={name,root:"fixture/"+name,targets};}
const graph={version:1,projects,dependencies:[{source:"p0",target:f.projects>1?"p1":"p0",type:"static"}],namedInputs:{default:["{projectRoot}/**/*"]},admission:{selection:{kind:"all"},registry:"r",closure:"c"}};
Bun.gc(true);const before=process.memoryUsage().rss,t=performance.now(),file=join(folder,"graph.json");let peak=before;
if(mode==="baseline") {process.env.SEMIO_SLICE_SPOOL=folder;process.send=()=>true;parentPort.postMessage({type:"done",graph,generationPin:"fixture"});peak=Math.max(peak,process.memoryUsage().rss);}
else if(mode==="per-project") {const fd=openSync(file,"wx");try{let first=true;writeSync(fd,'{"version":1,"projects":{');for(const [name,value] of Object.entries(projects)){writeSync(fd,(first?"":",")+JSON.stringify(name)+":"+JSON.stringify(value));first=false;peak=Math.max(peak,process.memoryUsage().rss);}writeSync(fd,'},"dependencies":'+JSON.stringify(graph.dependencies)+',"namedInputs":'+JSON.stringify(graph.namedInputs)+',"admission":'+JSON.stringify(graph.admission)+'}');}finally{closeSync(fd);}}
else throw Error("mode");
console.log(JSON.stringify({mode,before,peak,after:process.memoryUsage().rss,bytes:statSync(file).size,milliseconds:performance.now()-t}));
