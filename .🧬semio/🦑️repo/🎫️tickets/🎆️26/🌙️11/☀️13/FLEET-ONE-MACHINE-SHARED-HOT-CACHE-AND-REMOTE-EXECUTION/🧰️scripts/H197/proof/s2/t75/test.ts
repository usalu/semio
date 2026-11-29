/** 📒️ Contract of the eviction rows: every removal of a stored entry, build unit or incremental session writes one row (why, who, lane, crate, age, last use, bytes) to the bounded row log, the log is read back oldest first and summarized for `repo cache status`, and the planned victims of the host cache budget never include a unit younger than the minimum age.
 * @see ../../../💾️store/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{HOST_BUDGET_RETENTION_POLICY_V1 as policy,hostBudgetEvictionSummaryV1}from"../m21.ts";
import{dropSpillObjectsV1,evictEntryFileV1,forgetCrateEntriesV1,pruneEntriesV1,pruneSpillObjectsV1,putSpillObjectV1,readEvictionRowsV1,recordEvictionRowV1}from"../m52.ts";
import{enterLaneV1,lanePathsV1,recordLaneBuildV1,removeLaneV1}from"../m70.ts";
import{pruneLaneUnitsV1}from"../m82.ts";
import{collectIncrementalV1}from"../m71.ts";
import{collectUnitsV1,planUnitsByVictimsV1,type BuildUnitV1}from"../m78.ts";

const hour=3600000,scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const root=():string=>{const path=mkdtempSync(join(realpathSync(tmpdir()),"evict-rows-"));scratch.push(path);return path;};
const entry=(store:string,key:string,createdMs:number,crate:string):string=>{
 const directory=join(store,"e",key.slice(0,2),key);mkdirSync(directory,{recursive:true});
 const file=join(directory,String(createdMs).padStart(15,"0")+"-abc.json");writeFileSync(file,JSON.stringify({crate,key,createdMs,outputs:[{sha256:"0".repeat(64)}]}));return file;
};

test("a removed entry leaves one row with reason, role, key, crate, age, last use and bytes, and a store without removals has no rows",()=>{
 const store=root();expect(readEvictionRowsV1(store)).toEqual([]);
 const now=Date.now(),file=entry(store,"abcdef",now-5*hour,"serde");
 expect(evictEntryFileV1(store,file,"variant-cap","write","serde")).toBe(true);expect(existsSync(file)).toBe(false);
 const rows=readEvictionRowsV1(store);expect(rows).toHaveLength(1);
 expect(rows[0]).toMatchObject({version:1,kind:"entry",reason:"variant-cap",role:"write",key:"abcdef",crate:"serde"});
 expect(rows[0]!.ageMs!).toBeGreaterThanOrEqual(5*hour);expect(rows[0]!.ageMs!).toBeLessThan(6*hour);expect(rows[0]!.bytes).toBeGreaterThan(0);
});

test("forgetting a crate and pruning entries that lost an object write a row per entry with their reasons; the summary counts the ones younger than the minimum age",()=>{
 const store=root(),now=Date.now();
 entry(store,"aa0001",now-30*hour,"serde");entry(store,"bb0002",now-2*hour,"serde");entry(store,"cc0003",now-3*hour,"quote");
 expect(forgetCrateEntriesV1(store,"serde")).toEqual({entries:2});
 expect(pruneEntriesV1(store,now).entries).toBe(1);
 const rows=readEvictionRowsV1(store);expect(rows.map(row=>row.reason).sort()).toEqual(["forget","forget","lost-object"]);
 const summary=hostBudgetEvictionSummaryV1(rows);expect(summary).toMatchObject({rows:3,young:2});expect(summary.byReason).toEqual({forget:2,"lost-object":1});
 expect(policy.minimumAgeMilliseconds).toBe(24*hour);
});

test("thousands of rows are read back in the order they were written and no more than were written",()=>{
 const store=root();
 for(let index=0;index<4000;index++)recordEvictionRowV1(store,{kind:"object",reason:"capacity",role:"test",path:"x".repeat(2000)+index,ageMs:1,lastUseMs:null,bytes:1});
 const rows=readEvictionRowsV1(store);expect(rows.length).toBeGreaterThan(100);expect(rows.length).toBeLessThanOrEqual(4000);expect(rows.at(-1)!.path!.endsWith("3999")).toBe(true);
});

const unit=(path:string,ageHours:number):BuildUnitV1=>({path,crate:"serde",profile:"prototype",bytes:1000,lastUsedMs:Date.now()-ageHours*hour,held:false});
test("the planned victims keep every unit younger than the minimum age and offer the rest least recently read first",()=>{
 const nowMs=Date.now(),units=[unit("/s/u/l/pa/p/build/serde/n1",0.2),unit("/s/u/l/pa/p/build/serde/n2",0.4),unit("/s/u/l/pa/p/build/serde/a",2),unit("/s/u/l/pa/p/build/serde/b",30),unit("/s/u/l/pa/p/build/serde/c",60),unit("/s/u/l/pa/p/build/serde/d",23)],evictions=[{purpose:"r",bucket:1,bytes:10**6}];
 const open=planUnitsByVictimsV1({nowMs,units,evictions,cycleBytes:Infinity}).map(row=>row.path),guarded=planUnitsByVictimsV1({nowMs,units,evictions,cycleBytes:Infinity,minimumAgeMs:policy.minimumAgeMilliseconds}).map(row=>row.path);
 expect(open).toEqual(["/s/u/l/pa/p/build/serde/c","/s/u/l/pa/p/build/serde/b","/s/u/l/pa/p/build/serde/d","/s/u/l/pa/p/build/serde/a"]);expect(guarded).toEqual(["/s/u/l/pa/p/build/serde/c","/s/u/l/pa/p/build/serde/b"]);
});

test("a removed build unit and a removed incremental session each leave a row with their lane and crate",async()=>{
 const store=join(root(),"m"),nowMs=Date.now()+72*hour,free={leases:async()=>({release:()=>undefined}),lock:()=>"unsupported" as const};
 const path=join(store,"u","l","pgone01","prototype","build","serde","h1");mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});
 writeFileSync(join(path,"fingerprint","invoked.timestamp"),"x");writeFileSync(join(path,".lock"),"");writeFileSync(join(path,"out","lib.rlib"),Buffer.alloc(4096,1));
 const old=new Date(Date.now()-200*hour);for(const target of[join(path,"out","lib.rlib"),join(path,"fingerprint","invoked.timestamp"),join(path,"fingerprint"),join(path,"out"),join(path,".lock"),path])utimesSync(target,old,old);
 await collectUnitsV1(store,{dryRun:false,needBytes:()=>10**12,budgetBytes:0,nowMs,...free});
 const session=join(store,"u","l","pgone01","prototype","incremental","serde","s-a-1-hash");mkdirSync(session,{recursive:true});writeFileSync(join(session,"x"),Buffer.alloc(4096,1));utimesSync(session,old,old);
 await collectIncrementalV1(store,{dryRun:false,volumeBytes:1,needBytes:()=>10**12,nowMs,lock:()=>"missing"});
 const rows=readEvictionRowsV1(join(store,"u"));
 expect(rows.map(row=>row.kind).sort()).toEqual(["session","unit"]);
 for(const row of rows){expect(row.lane).toBe("pgone01");expect(row.crate).toBe("serde");expect(row.ageMs).toBeGreaterThan(190*hour);expect(row.bytes).toBeGreaterThan(0);}
});

test("removing a lane, its incremental sets, and a superseded lane unit each leave a row with the lane, its age, last use and the bytes last measured",async()=>{
 const store=join(root(),"m","u"),now=Date.now(),id="p123456",free={release:()=>undefined};
 for(const lane of[id,"p654321"]){const entered=enterLaneV1(store,lane);entered.release();writeFileSync(lanePathsV1(store,lane).size,JSON.stringify({bytes:7000,incrementalBytes:900,measuredMs:now}));}
 expect(removeLaneV1(store,id,"lane",now+hour,undefined,"gc-plan")).toBe(true);expect(removeLaneV1(store,"p654321","incremental",now+hour)).toBe(true);
 const rows=readEvictionRowsV1(store);expect(rows.map(row=>row.kind).sort()).toEqual(["lane","session"]);
 expect(rows.find(row=>row.kind==="lane")).toMatchObject({reason:"gc-plan",role:"lane",lane:id,bytes:7000});expect(rows.find(row=>row.kind==="session")).toMatchObject({reason:"retire",role:"incremental",lane:"p654321",bytes:900});
 expect(rows.every(row=>row.ageMs!==null&&row.ageMs>=0)).toBe(true);
 const lane="p777777",paths=lanePathsV1(store,lane);enterLaneV1(store,lane).release();
 for(const ago of[2,3,4,5])recordLaneBuildV1(store,lane,now-ago*hour);
 const unit=(hash:string,agoHours:number):string=>{const path=join(paths.base,"prototype","build","serde",hash);mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});writeFileSync(join(path,"fingerprint","dep-lib-serde"),"");writeFileSync(join(path,"out","lib.rlib"),"x".repeat(4096));writeFileSync(join(path,".lock"),"");const at=new Date(now-agoHours*hour);for(const target of[join(path,"fingerprint","dep-lib-serde"),join(path,"fingerprint"),join(path,"out","lib.rlib"),join(path,"out"),join(path,".lock"),path])utimesSync(target,at,at);return path;};
 const current=unit("aaaa",1),old=unit("bbbb",30);
 expect(await pruneLaneUnitsV1(store,lane,{nowMs:now,volume:()=>({capacityBytes:100,usedBytes:80}),lock:()=>free})).toMatchObject({kind:"pruned",units:1});
 expect(existsSync(current)).toBe(true);expect(existsSync(old)).toBe(false);
 expect(readEvictionRowsV1(store).filter(row=>row.role==="lane-units")).toEqual([expect.objectContaining({kind:"unit",reason:"superseded-lane",lane,crate:"serde",path:"bbbb",ageMs:null})]);
});

test("an uploaded spill object, an unreferenced one and a spilled entry beyond the bound each leave a row with their bytes",()=>{
 const store=root(),now=Date.now(),sha=putSpillObjectV1(store,"hello"),other=putSpillObjectV1(store,"world!");
 dropSpillObjectsV1(store,{outputs:[{sha256:sha}]});
 let rows=readEvictionRowsV1(store);expect(rows).toEqual([expect.objectContaining({kind:"object",reason:"spill-uploaded",role:"uploader",path:sha,bytes:5})]);
 expect(pruneSpillObjectsV1(store,{nowMs:now+48*hour,boundBytes:0}).removedObjects).toBe(1);
 rows=readEvictionRowsV1(store);expect(rows.map(row=>row.reason)).toEqual(["spill-uploaded","spill-unreferenced"]);expect(rows[1]).toMatchObject({kind:"object",role:"spill",path:other,bytes:6});
 expect(hostBudgetEvictionSummaryV1(rows).rows).toBe(2);
});
