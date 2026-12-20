/** 🌳️ Contract: the `worktree-cache` class keeps everything while the host has its free-space reserve, and below the reclaim trigger it empties a runaway file by its apparent size and removes the idle, unheld folders no ledger area declares (biggest first below the hard floor), reporting every item and every kept entry with its reason; a dry run lists the same items and changes nothing. The cases are the language-agnostic fixture of the mesh collector, which Python decides independently.
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🧫️fixtures/🧹️worktree-cache.json */
import{afterEach,expect,test}from"bun:test";
import{existsSync,lstatSync,mkdirSync,mkdtempSync,rmSync,truncateSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{collectWorktreeCacheV1,WORKTREE_CACHE_POLICY_V1}from"../../🌳️worktree-cache/🟦️.ts";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1}from"../../🟦️.ts";
import{meshPolicyV1}from"../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import fixture from"../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🧫️fixtures/🧹️worktree-cache.json"with{type:"json"};

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"fleet-collect-worktree-cache-"));scratch.push(path);return path;};
const policy={...meshPolicyV1.disk,emergency:{...meshPolicyV1.disk.emergency,worktreeCacheAgeMilliseconds:fixture.policy.emergencyAgeMs,worktreeCacheMinimumBytes:fixture.policy.emergencyMinimumBytes}};
const world=(entries:readonly{name:string;bytes:number;idleMinutes:number;held?:boolean;mounted?:boolean}[],journalBytes?:number)=>{
 const root=temporary(),now=Date.now(),ledger=join(root,...meshPolicyV1.disk.cacheLedger);mkdirSync(dirname(ledger),{recursive:true});
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache",undeclaredUnusedAgeMs:fixture.ledger.unusedAgeMs,undeclaredQuietMs:fixture.ledger.quietMs,ignored:fixture.ledger.ignored}},areas:[...fixture.ledger.claimed.map(name=>({id:name,root:"native",kind:"tree",directory:name,...name==="t"?{budget:{bytes:fixture.oversize.budgetBytes},collect:{unusedAgeMs:86_400_000,quietMs:600_000,custody:"quiet"}}:{}}))]}));
 const held:string[]=[],mounted:string[]=[];
 for(const entry of entries){const folder=join(root,".cache",entry.name),file=join(folder,"data");mkdirSync(folder,{recursive:true});writeFileSync(file,Buffer.alloc(entry.bytes,1));const at=new Date(now-entry.idleMinutes*60_000);utimesSync(file,at,at);utimesSync(folder,at,at);if(entry.held)held.push(file);if(entry.mounted)mounted.push(folder);}
 const journal=join(root,".cache","t","history.journal");
 if(journalBytes!==undefined){mkdirSync(dirname(journal),{recursive:true});writeFileSync(journal,"x");truncateSync(journal,journalBytes);}
 const reach={open:()=>held.map(path=>({pid:2_000_000_000,command:"holder",fd:"3",path})),mounts:()=>mounted.map(path=>({device:"x",path}))};
 return{root,journal,now,reach,directory:temporary()};
};
const run=(w:ReturnType<typeof world>,free:number,dryRun:boolean)=>collectWorktreeCacheV1(w.root,{free:()=>free,emergency:w.reach as never},{dryRun,signal:new AbortController().signal,nowMs:w.now,directory:w.directory,policy});

test("the class is a routine class, declared before the cache-images class that depends on repo cache gc",()=>{
 expect(FLEET_COLLECT_POLICY_V1.classes).toContain("worktree-cache");
 expect(FLEET_COLLECT_CLASSES_V1).toContain("worktree-cache");
 expect(FLEET_COLLECT_POLICY_V1.classes.indexOf("worktree-cache")).toBeLessThan(FLEET_COLLECT_POLICY_V1.classes.indexOf("cache-images"));
 expect(WORKTREE_CACHE_POLICY_V1.trigger).toBe(meshPolicyV1.disk.floorBytes+meshPolicyV1.disk.reclaimTriggerMarginBytes);
});

test("above the reclaim trigger nothing is taken",async()=>{
 const w=world([{name:"old",bytes:5000,idleMinutes:60_000}]),outcome=await run(w,WORKTREE_CACHE_POLICY_V1.trigger,false);
 expect(outcome.bytes).toBe(0);expect(outcome.kept).toEqual([{reason:"cache-above-trigger",count:1,bytes:0}]);expect(existsSync(join(w.root,".cache","old"))).toBe(true);
});

for(const row of fixture.cases.filter(item=>item.emergency&&item.targetBytes===null))test(`below the hard floor: ${row.name}`,async()=>{
 const w=world(row.entries),outcome=await run(w,1,false);
 expect(outcome.items!.map(item=>item.path.replace("undeclared-cache/","")).sort()).toEqual([...row.expect.removed].sort());
 expect(outcome.items!.every(item=>item.reason==="cache-undeclared")).toBe(true);
 expect(outcome.bytes).toBe(outcome.items!.reduce((sum,item)=>sum+item.bytes,0));
 for(const name of row.expect.removed)expect(existsSync(join(w.root,".cache",name))).toBe(false);
});

test("a dry run lists the same items and changes nothing",async()=>{
 const row=fixture.cases[2]!,wet=world(row.entries),dry=world(row.entries),listed=await run(dry,1,true),done=await run(wet,1,false);
 expect(listed.items!.map(item=>item.path).sort()).toEqual(done.items!.map(item=>item.path).sort());
 for(const entry of row.entries)expect(existsSync(join(dry.root,".cache",entry.name))).toBe(true);
});

test("a sparse runaway journal that holds no allocated block is emptied by its apparent size",async()=>{
 const w=world([],104_857_600),outcome=await run(w,1,false);
 expect(lstatSync(w.journal).size).toBe(0);
 expect(outcome.items!.map(item=>[item.path,item.reason])).toEqual([["t/history.journal","cache-runaway-file"]]);
});

test("the signal ends the class before anything is taken",async()=>{
 const w=world([{name:"old",bytes:5000,idleMinutes:60_000}]),controller=new AbortController();controller.abort();
 await expect(collectWorktreeCacheV1(w.root,{free:()=>1,emergency:w.reach as never},{dryRun:false,signal:controller.signal,nowMs:w.now,directory:w.directory,policy})).rejects.toThrow();
 expect(existsSync(join(w.root,".cache","old"))).toBe(true);
});


test("the worktree sweep preserves both declared graph serving generations",async()=>{
 const w=world([{name:"old",bytes:5000,idleMinutes:60_000}]);
 const ledger=join(w.root,...meshPolicyV1.disk.cacheLedger);
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache",undeclaredUnusedAgeMs:fixture.ledger.unusedAgeMs,undeclaredQuietMs:fixture.ledger.quietMs,ignored:fixture.ledger.ignored}},areas:[{id:"graph",root:"native",kind:"partition",directory:"b/g",partition:"graph",managed:{owner:"image"}}]}));
 const serving=join(w.root,".cache","b","g","serving");mkdirSync(serving,{recursive:true});
 for(const name of ["current","previous"])writeFileSync(join(serving,name),name);
 const outcome=await run(w,1,false);
 expect(outcome.items!.some(item=>item.path.includes("old"))).toBe(true);
 for(const name of ["current","previous"])expect(existsSync(join(serving,name))).toBe(true);
});
