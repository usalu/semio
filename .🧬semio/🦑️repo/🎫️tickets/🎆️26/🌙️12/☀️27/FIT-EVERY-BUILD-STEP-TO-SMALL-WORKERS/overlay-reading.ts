/** 🪟️ Read-only reading of `overlay-collector-stage`: every stage overlay below `~/.l` with what the collector `land-overlays` would do to it and why. Nothing is removed, locked, journaled or rescued. usage: bun overlay-reading.ts [root of the code to ask, default the checkout] [hours ahead, to see what the age rule selects then] [--compare: also ask for open files and read every overlay that would go, counting what would be rescued; several minutes per overlay] */
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";

const checkout="/Users/ueli/Documents/semio",code=process.argv[2]??checkout,build=join(code,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const sweep=await import(join(build,"🧹️cache-gc/🪣️stage-sweep/🟦️.ts"));
if(typeof sweep.stageOverlayBasesV1!=="function"){console.log("NOT LIVE: the stage sweep here has no stageOverlayBasesV1, so land-overlays removes folders without comparing or rescuing / NICHT GELANDET");process.exit(1);}
const bounds=await import(join(build,"🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts")),clean=await import(join(build,"🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts")),retention=await import(join(build,"🚉️land/🎭️stage-run/🧹️retention/🟦️.ts")),land=await import(join(build,"🚉️land/🏷️checkout/🟦️.ts"));
const signal=new AbortController().signal,opened=clean.remoteCleanOpenedV1(signal),bound=bounds.DISK_BOUNDS_V1.landOverlays,now=Date.now()+Number(process.argv[3]??0)*3_600_000,totals:Record<string,number>={};
const journal=join(homedir(),".l",".r","removals.jsonl");
console.log(`as of ${new Date(now).toISOString()}; journal ${journal}: ${existsSync(journal)?readFileSync(journal,"utf8").trim().split("\n").length+" rows":"none yet"}`);
for(const base of sweep.stageOverlayBasesV1(checkout) as string[]){
 let names:string[];try{names=readdirSync(base);}catch{continue;}
 if(!names.some(name=>sweep.stageFolderV1(name)))continue;
 console.error(`asking ${base}`);
 const locked=land.landOverlayBaseLockedV1(base),orphaned=land.landOverlayBaseOrphanedV1(base);
 let entries:{name:string;newestMs:number;bytes:number}[]=[];
 await bounds.applyBoundV1({directory:base,limit:200000,dryRun:true,signal,read:(path:string)=>clean.remoteCleanSurveyV1(path,{signal,...orphaned?{}:{recentMs:bound.maximumAgeMilliseconds}}),candidate:(entry:{name:string})=>!clean.remoteCleanProtectedNameV1(entry.name)&&!clean.remoteWorkerOverlayNameV1(entry.name)&&retention.toolOverlayV1(base,entry.name),select:(found:typeof entries)=>{entries=found;return[];}});
 const selected=new Set<string>(orphaned?entries.map(entry=>entry.name):bounds.selectExpiredV1(entries,now,bound)),remover=await sweep.stageRemoverV1({folder:base,nowMs:now,write:()=>{}});
 console.log(`${base}${locked?" (base locked: all kept)":""}${orphaned?" (checkout gone)":""}`);
 for(const entry of entries.filter(entry=>sweep.stageFolderV1(entry.name)).sort((a,b)=>b.newestMs-a.newestMs)){
  const folder=join(base,entry.name),age=(now-entry.newestMs)/86_400_000;
  let verdict:string;
  if(locked)verdict="KEEP base-locked";
  else if(!selected.has(entry.name))verdict=age*86_400_000<=bound.maximumAgeMilliseconds?"KEEP young":"KEEP newest";
  else if(remover.owners.has(sweep.stageLabelV1(entry.name)))verdict="KEEP session";
  else if(remover.mounted(entry.name))verdict="KEEP mount";
  else if(sweep.cacheStageLockHeldV1(folder+".lock"))verdict="KEEP lock";
  else if(!process.argv.includes("--compare"))verdict="WOULD GO (older than the bound and not held; at removal open files keep it, unequal files are rescued first)";
  else if(await clean.remoteCleanRefusalV1(folder,{opened,signal})!==undefined)verdict="KEEP open";
  else{
   try{
    const found=await sweep.stageDifferencesV1(folder,{live:sweep.stageLiveRootV1(base),staged:remover.staged(entry.name),signal});
    verdict=`WOULD GO (compared ${found.compared}, would rescue ${found.files.length} files and ${found.links.length} links first)`;
   }catch(error){verdict="KEEP not-comparable "+String((error as Error).message??error).split("\n")[0];}
  }
  const key=verdict.split(" (")[0]!.split(" ").slice(0,2).join(" ");totals[key]=(totals[key]??0)+1;
  console.log(`  ${entry.name} ${age.toFixed(1)} d ${verdict}`);
 }
}
console.log("total "+JSON.stringify(totals));
