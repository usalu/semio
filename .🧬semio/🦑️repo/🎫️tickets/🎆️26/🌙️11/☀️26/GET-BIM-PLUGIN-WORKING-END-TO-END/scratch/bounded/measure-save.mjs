import{heapStats}from"bun:jsc";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
const suffix="🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs";
const module=await import(import.meta.dirname+"/🗑️check/"+suffix);
const mb=n=>+(n/1048576).toFixed(1),gc=()=>{for(let at=0;at<3;at++)Bun.gc(true);};
const used=()=>{gc();const stats=heapStats();return{heapSize:mb(stats.heapSize),extra:mb(stats.extraMemorySize),live:mb(process.memoryUsage().heapUsed),rss:mb(process.memoryUsage().rss)};};
const before=used();const graph=await module.loadClosureGraphV1(process.argv[2]);const loaded=used();
const out=[];for(let round=0;round<3;round++){const dir=mkdtempSync(join(tmpdir(),"save-"));await module.saveClosureGraphV1(graph,dir);rmSync(dir,{recursive:true,force:true});out.push(used());}
console.log(JSON.stringify({before,loaded,afterSaves:out}));
