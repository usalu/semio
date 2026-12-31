/** ⏱️ What a fresh process pays for this machine's stored import graph, in elapsed and CPU seconds, and why its stale nodes are stale. Reads only; the trial save goes to a new folder below the system's temporary one and is removed. Run from the checkout root. */
import{mkdtempSync,rmSync,statSync}from"node:fs";import{tmpdir}from"node:os";import{join}from"node:path";
const D=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";let t=performance.now(),c=process.cpuUsage();
const lap=(name:string)=>{const now=performance.now(),used=process.cpuUsage(c);console.log(name,"elapsed",((now-t)/1000).toFixed(1),"s, cpu",((used.user+used.system)/1e6).toFixed(1),"s");t=performance.now();c=process.cpuUsage();};
const inference=await import(D+"🕸️graph/📥️inference/🟨️.mjs") as any;await inference.libraryBootstrap;
const scripts=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs") as any,store=await import(D+"🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs") as any;lap("code");
const directory=scripts.closureGraphDirectoryV1(process.cwd()),saved=statSync(join(directory,"head.json")).mtimeMs,graph=await store.loadClosureGraphV1(directory);lap("load");
const trusted=await scripts.closureGraphWitnessedV1(graph);lap("judge");
const why:Record<string,number>={},names=new Set<string>();for(const r of graph.records()){if(trusted.has(r.key))continue;names.add(r.name);let k="file unchanged since the save";try{const s=statSync(join(process.cwd(),r.name.replace("{workspaceRoot}/","")));if(s.mtimeMs>saved)k="file written after the save";}catch{k="file is gone";}why[k]=(why[k]??0)+1;}
console.log("stale",graph.stats().nodes-trusted.size,"names",names.size,JSON.stringify(why),"saved",new Date(saved).toString().slice(16,24));lap("reasons");
const trial=mkdtempSync(join(tmpdir(),"closure-graph-cost-"));try{await store.saveClosureGraphV1(graph,trial);lap("whole save");await store.saveClosureGraphV1(graph,trial);lap("save with nothing new");}finally{rmSync(trial,{recursive:true,force:true});}
process.exit(0);
