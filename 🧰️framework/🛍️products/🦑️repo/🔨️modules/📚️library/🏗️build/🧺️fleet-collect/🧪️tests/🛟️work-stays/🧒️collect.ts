/** 🧒️ Runs, in a process whose `HOME` is the invented one, one form of `repo cache gc` or one class of the fleet collection with the real ledger and the real rules and, where the rule asks, no free byte. usage: bun 🧒️collect.ts <checkout> <home> <gc arguments as JSON | class name> */
import {rm} from "node:fs/promises";
import {join} from "node:path";
import {CACHE_ROOT_IDS_V1,cacheLedgerV1,cacheRootDirectoryV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {runCacheLedgerCommandV1} from "../../../🧹️cache-gc/⌨️command/🟦️.ts";
import {cacheRunnerPortsV1} from "../../../🧹️cache-gc/🏃️runner/🟦️.ts";
import {buildOutputsPortsV1} from "../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs";
import {collectBuildOutputsV1} from "../../🏗️build-outputs/🟦️.ts";
import {collectLeakedImagesV1} from "../../🧹️leaked-images/🟦️.ts";
import {collectWorktreeCacheV1} from "../../🌳️worktree-cache/🟦️.ts";
import {realFleetCollectorsV1} from "../../🔌️real/🟦️.ts";
import type {FleetCollectClassOutcomeV1} from "../../🟦️.ts";

const [root,home,what]=process.argv.slice(2) as [string,string,string],signal=new AbortController().signal,environment={HOME:home,TMPDIR:join(root,"tmp"),SEMIO_LANGUAGE:"en"},ledger=cacheLedgerV1();
if(process.env.HOME!==home)throw new Error("the invented home is not the home of this process");
for(const id of CACHE_ROOT_IDS_V1.filter(name=>name in ledger.roots)){const path=cacheRootDirectoryV1(root,ledger,id,environment);if(!path.startsWith(root)&&!path.startsWith(home))throw new Error(`${id} lies outside: ${path}`);}
const nobody={open:()=>[],mounts:()=>[]},run:Readonly<Record<string,()=>Promise<FleetCollectClassOutcomeV1>>>={
 overlays:()=>realFleetCollectorsV1({root,environment,home}).overlays!({dryRun:false,signal,report:()=>{},advance:()=>{}}),
 "worktree-cache":()=>collectWorktreeCacheV1(root,{free:()=>1,emergency:nobody as never},{dryRun:false,signal,environment,directory:join(home,"mesh")}),
 "build-outputs":()=>collectBuildOutputsV1(root,{...buildOutputsPortsV1(root),ignored:(rows:readonly{rel:string}[])=>new Set(rows.map(row=>row.rel)),tracked:()=>new Set<string>(),holders:()=>new Set<string>()} as never,{dryRun:false,signal,advance:()=>{}}),
 "leaked-images":()=>collectLeakedImagesV1(root,{now:Date.now,attached:async()=>new Map(),detach:async()=>true,holders:async()=>0,alive:()=>false,scratchRoots:()=>[]},{dryRun:false,signal,remove:async path=>{await rm(path,{recursive:true,force:true});}}),
};
if(what.startsWith("[")){
 const lines:string[]=[],code=await runCacheLedgerCommandV1(JSON.parse(what) as string[],{workspace:root,environment,write:line=>{lines.push(line);}},cacheRunnerPortsV1({signal,progress:async()=>{},exclusive:async()=>({release:()=>{}}),mountPoints:async()=>[],atimeReliable:async()=>true}));
 process.stdout.write(lines.join("\n")+"\n");process.exitCode=code;
}else{
 const collect=run[what];if(collect===undefined)throw new Error(`the law does not know the class ${what}`);
 process.stdout.write(JSON.stringify(await collect())+"\n");
}
