/** 🔒️ Contract of the lane rule of eviction: every directory below a lane with a live build (a marker naming a process by pid and start time) counts as held whatever its last use, for the unit collector, the incremental collector and the drain of an oversize image, and a reused pid or a dead holder holds nothing. A fake clock stands in for the hours a real build takes; the real cargo build of the same rule is the `a real cargo build in a live lane` test of the unit collector.
 * @see ../../🫀️holder/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{ownProcessIdentityV1}from"../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{lanePathsV1}from"../m57.ts";
import{laneIdOfPathV1,lanePathLivePortV1}from"../m71.ts";
import{collectIncrementalV1,measureIncrementalV1,incrementalRootsV1}from"../m58.ts";
import{collectUnitsV1,withDrainedUnitsV1,type BuildUnitV1}from"../m65.ts";

const hour=3600000,scratch:string[]=[],lock=()=>"missing" as const,free={leases:async()=>({release:()=>undefined}),lock:()=>"unsupported" as const};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const store=():string=>{const root=mkdtempSync(join(realpathSync(tmpdir()),"lane-held-"));scratch.push(root);const path=join(root,"m");mkdirSync(join(path,"u","l"),{recursive:true});return path;};
const marker=(root:string,lane:string,identity:Readonly<{pid:number;startMs:number}>):string=>{const paths=lanePathsV1(join(root,"u"),lane);mkdirSync(paths.live,{recursive:true});const file=join(paths.live,identity.pid+"-abc123");writeFileSync(file,JSON.stringify(identity));return file;};
const session=(root:string,lane:string,crate:string,name:string,ageHours:number):string=>{
 const path=join(root,"u","l",lane,"prototype","incremental",crate,name);mkdirSync(path,{recursive:true});writeFileSync(join(path,"dep-graph.bin"),Buffer.alloc(4096,1));
 const when=(Date.now()-ageHours*hour)/1000;utimesSync(path,when,when);return path;
};
const unit=(root:string,lane:string,crate:string,hash:string,ageHours:number):string=>{
 const path=join(root,"u","l",lane,"prototype","build",crate,hash);mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});
 writeFileSync(join(path,"fingerprint","invoked.timestamp"),"x");writeFileSync(join(path,".lock"),"");writeFileSync(join(path,"out","lib.rlib"),Buffer.alloc(65536,1));
 const when=(Date.now()-ageHours*hour)/1000;for(const target of[join(path,"out","lib.rlib"),join(path,"fingerprint","invoked.timestamp"),join(path,"fingerprint"),join(path,"out"),join(path,".lock"),path])utimesSync(target,when,when);return path;
};

test("the lane of a path is the directory `u/l/<id>` it lies below and nothing else",()=>{
 const root="/cache/b/r/m";
 expect(laneIdOfPathV1(root,join(root,"u","l","p123456","prototype","build","serde","a1"))).toBe("p123456");
 expect(laneIdOfPathV1(root,join(root,"u","l","p123456"))).toBe("p123456");
 expect(laneIdOfPathV1(root,join(root,"u","l"))).toBeUndefined();
 expect(laneIdOfPathV1(root,join(root,"u","b","prototype"))).toBeUndefined();
 expect(laneIdOfPathV1(root,join(root,"x","u","l","p1"))).toBeUndefined();
 expect(laneIdOfPathV1(root,join(root,"u","l","UPPER","a"))).toBeUndefined();
});

test("a holder is live by pid and start time: this process is, the same pid with another start time (a reused pid) and an exited process are not, and the port probes anew at every call",()=>{
 const root=store(),own=ownProcessIdentityV1(),finished=spawnSync(process.execPath,["-e","0"]);
 marker(root,"palive1",own);marker(root,"preuse1",{pid:own.pid,startMs:1});marker(root,"pdead01",{pid:finished.pid!,startMs:Date.now()});
 const now=Date.now(),port=lanePathLivePortV1(root,now),at=(lane:string)=>join(root,"u","l",lane,"prototype","build","serde","x");
 expect(port(at("palive1"))).toBe(true);expect(port(at("preuse1"))).toBe(false);expect(port(at("pdead01"))).toBe(false);expect(port(at("pnone01"))).toBe(false);expect(port(join(root,"u","b","x"))).toBe(false);
 const flip=new Map<string,boolean>(),injected=lanePathLivePortV1(root,now,paths=>flip.get(paths.base)??false);
 expect(injected(at("pfake01"))).toBe(false);flip.set(lanePathsV1(join(root,"u"),"pfake01").base,true);expect(injected(at("pfake01")),"never cached").toBe(true);
});

test("the incremental collector holds every session of a lane with a live build however idle, over budget or unlocked, and an idle lane beside it still loses its sessions",async()=>{
 const root=store(),own=ownProcessIdentityV1(),mine=["a","b","c"].map(name=>session(root,"pmine01","serde","s-"+name+"-1-hash"+name,200)),other=["a","b"].map(name=>session(root,"pidle01","serde","s-"+name+"-1-hash"+name,200));
 const spare=session(root,"pidle01","quote","s-z-1-hashz",200);marker(root,"pmine01",own);
 expect(incrementalRootsV1(root).length).toBe(2);
 const nowMs=Date.now()+72*hour,options={dryRun:false,volumeBytes:1,needBytes:()=>10**12,nowMs,lock};
 const sessions=await measureIncrementalV1(incrementalRootsV1(root),{nowMs,lock,live:lanePathLivePortV1(root,nowMs)});
 for(const path of mine)expect(sessions.find(row=>row.path===path)!.held,path).toBe(true);
 for(const path of[...other,spare])expect(sessions.find(row=>row.path===path)!.held,path).toBe(false);
 const result=await collectIncrementalV1(root,options);
 for(const path of mine)expect(existsSync(path),"held "+path).toBe(true);
 expect(other.some(path=>existsSync(path))||existsSync(spare),"the idle lane's sessions go").toBe(false);
 expect(result.held).toBeGreaterThanOrEqual(mine.length);
});

test("a lane that becomes live between measuring and removing keeps its session, and one whose holder died loses it",async()=>{
 const root=store(),own=ownProcessIdentityV1(),victim=session(root,"pflip01","serde","s-a-1-hash",200);
 marker(root,"pdead02",{pid:own.pid,startMs:1});const gone=session(root,"pdead02","serde","s-b-1-hash",200);
 const nowMs=Date.now()+72*hour;let probes=0;
 const result=await collectIncrementalV1(root,{dryRun:false,volumeBytes:1,needBytes:()=>10**12,nowMs,lock,live:path=>path.includes("pflip01")?++probes>1:false});
 expect(existsSync(victim),"live at the second probe: kept").toBe(true);expect(existsSync(gone),"a reused pid holds nothing: removed").toBe(false);expect(result.removed.map(row=>row.path)).toEqual([gone]);
});

const row=(path:string,ageHours:number,held=false):BuildUnitV1=>({path,crate:"serde",profile:"prototype",bytes:1000,lastUsedMs:Date.now()-ageHours*hour,held});
test("an image that drains loses every unheld unit before the rest of the plan, newest variants included, and never a unit of a live lane",()=>{
 const nowMs=Date.now(),units=[row("/s/u/l/pa/prototype/build/serde/n",1),row("/s/u/l/pa/prototype/build/serde/o",30),row("/s/u/l/pa/prototype/build/serde/h",50,true),row("/s/u/l/pa/prototype/build/serde/y",0.01),row("/s/u/l/pb/prototype/build/serde/o",40)];
 const base=[{path:"/s/u/l/pb/prototype/build/serde/o",bytes:1000,reason:"pressure" as const}];
 const plan=withDrainedUnitsV1(base,units,nowMs,path=>path.includes("/pa/"));
 expect(plan.map(entry=>entry.path)).toEqual(["/s/u/l/pa/prototype/build/serde/o","/s/u/l/pa/prototype/build/serde/n","/s/u/l/pb/prototype/build/serde/o"]);
 expect(withDrainedUnitsV1(base,units,nowMs,()=>false)).toEqual(base);
});

test("the unit collector drains an image through the same lane rule: the drained lane without a live build is emptied, the one with a live build keeps every unit",async()=>{
 const root=store(),own=ownProcessIdentityV1(),keep=["a","b"].map(hash=>unit(root,"plive01","serde",hash,200)),go=["a","b","c"].map(hash=>unit(root,"pdrain1",`serde`,hash,200));marker(root,"plive01",own);
 const nowMs=Date.now()+72*hour,result=await collectUnitsV1(root,{dryRun:false,needBytes:()=>0,nowMs,drain:()=>true,...free});
 for(const path of keep)expect(existsSync(path),path).toBe(true);for(const path of go)expect(existsSync(path),path).toBe(false);
 expect(result.held).toBe(keep.length);
});
