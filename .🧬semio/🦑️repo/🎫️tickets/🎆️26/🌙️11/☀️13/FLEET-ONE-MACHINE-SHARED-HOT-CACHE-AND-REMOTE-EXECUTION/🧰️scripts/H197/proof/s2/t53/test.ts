/** ⏳️ Contract of the minimum age of the local unit store: which paths remove an entry younger than the age of the one retention rule the machine shares. The capacity paths (variant cap, stale retirement, the host store's capacity eviction, planned evictions of the host cache budget) never take one; the paths that remove an entry because it cannot serve (a lost object, a damaged file) or because the user asked (forget) are exempt by design, and the eviction rows say which is which.
 * @see ../../../../../💾️storage/🔒️enforcement/📦️budget/🏦️host-budget/🛡️retention/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{HOST_BUDGET_RETENTION_POLICY_V1 as retention,hostBudgetEvictionSummaryV1}from"../m21.ts";
import{declareV1}from"../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../m60.ts";
import{planUnitsByVictimsV1,planUnitsV1,type BuildUnitV1}from"../m78.ts";
import{retireStaleUnitsV1}from"../m80.ts";
import{forgetCrateEntriesV1,pruneEntriesV1,readEvictionRowsV1,writeEntryV1}from"../m52.ts";

const HOUR=3600000,layout=UNIT_CACHE_POLICY_V1.layout,maximumVariants=UNIT_CACHE_POLICY_V1.key.maximumVariants,scratch:string[]=[],previous=process.env.SEMIO_CAS_ROOT;
const directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`unit-age-${label}-`));scratch.push(path);return path;};
const sha=(value:string)=>createHash("sha256").update(value).digest("hex");
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;});
const host=directory("host");process.env.SEMIO_CAS_ROOT=host;
const entryOf=(key:string,createdMs:number,crate="c",outputs:readonly string[]=[])=>({version:1,key,crate,dependencies:[],environment:[],outputs:outputs.map((hash,index)=>({name:"o"+index,sha256:hash,bytes:1,executable:false})),stderr:null,stdout:null,createdMs}) as never;
const files=(root:string,key:string):string[]=>{try{return readdirSync(join(root,layout.entries,key.slice(0,2),key)).sort();}catch{return[];}};
const rowsOf=(root:string)=>readEvictionRowsV1(root),young=(root:string)=>rowsOf(root).filter(row=>row.ageMs!==null&&row.ageMs<retention.minimumAgeMilliseconds);

test("the variant cap drops only variants that are at least a day old: with enough old ones it drops the oldest, with too few the key keeps more than the bound until they age",()=>{
 const enough=directory("cap-enough"),few=directory("cap-few"),now=Date.now();
 const feed=(root:string,key:string,old:number,fresh:number)=>{
  const ages=[...Array.from({length:old},(_,index)=>(48-index*3)*HOUR),...Array.from({length:fresh},(_,index)=>(12-index)*HOUR)];
  for(const age of ages)writeEntryV1(root,entryOf(key,now-age));
 };
 feed(enough,sha("a"),6,6);feed(few,sha("b"),3,9);
 expect(files(enough,sha("a"))).toHaveLength(maximumVariants);
 expect(rowsOf(enough).map(row=>row.reason)).toEqual(["variant-cap","variant-cap","variant-cap","variant-cap"]);
 expect(rowsOf(enough).every(row=>row.ageMs!==null&&row.ageMs>=retention.minimumAgeMilliseconds)).toBe(true);
 expect(files(few,sha("b"))).toHaveLength(9);
 expect(rowsOf(few)).toHaveLength(3);expect(young(few)).toEqual([]);
});

test("a stale entry is retired only once it is a day old: the default grace of the retirement is the minimum age, an explicit grace is the caller's own",async()=>{
 const root=directory("stale"),tree=directory("tree"),now=Date.now();
 mkdirSync(join(tree,"core"),{recursive:true});writeFileSync(join(tree,"core","lib.rs"),"core v2");
 const seed=(name:string,ageMs:number)=>{
  const key=sha("key-"+name),place=join(root,layout.entries,key.slice(0,2),key),created=now-ageMs;mkdirSync(place,{recursive:true});
  const retentionDeclaration=declareV1({kind:"rust-unit",toolchain:sha("t1"),sources:[{path:"core/lib.rs",sha256:sha("core v1")}],externs:[]});
  writeFileSync(join(place,String(created).padStart(15,"0")+"-v0.json"),JSON.stringify({version:1,key,retention:retentionDeclaration,crate:"c",dependencies:[],environment:[],outputs:[{name:"o",sha256:sha("blob:"+name),bytes:1,executable:false}],stderr:null,stdout:null,createdMs:created}));
  return key;
 };
 const fresh=seed("fresh",2*HOUR),old=seed("old",30*HOUR);
 const result=await retireStaleUnitsV1(root,{workspace:tree,mode:"enforce",nowMs:now});
 expect(result.removedKeysList.map(key=>key.split("/")[2])).toEqual([old]);
 expect(readdirSync(join(root,layout.entries)).flatMap(shard=>readdirSync(join(root,layout.entries,shard)))).toEqual([fresh]);
 expect(young(root)).toEqual([]);
 const eager=await retireStaleUnitsV1(root,{workspace:tree,mode:"enforce",nowMs:now,graceMilliseconds:HOUR});
 expect(eager.removedKeysList.map(key=>key.split("/")[2])).toEqual([fresh]);
});

test("the paths that are exempt by design remove young entries and say why: forget on request, a lost object and a damaged file because nothing can serve them",()=>{
 const root=directory("exempt"),now=Date.now(),lost=sha("lost-object-of-a-young-entry");
 writeEntryV1(root,entryOf(sha("forgotten"),now-2*HOUR,"serde"));
 writeEntryV1(root,entryOf(sha("unservable"),now-3*HOUR,"syn",[lost]));
 const broken=join(root,layout.entries,"zz","zzbroken");mkdirSync(broken,{recursive:true});writeFileSync(join(broken,String(now-4*HOUR).padStart(15,"0")+"-x.json"),"{");
 expect(forgetCrateEntriesV1(root,"serde")).toEqual({entries:1});
 expect(pruneEntriesV1(root,now)).toEqual({entries:2,temporary:0});
 const rows=young(root);
 expect(rows.map(row=>row.reason).sort()).toEqual(["damaged","forget","lost-object"]);
 const summary=hostBudgetEvictionSummaryV1(rowsOf(root));
 expect(summary).toMatchObject({rows:3,young:3});expect(Object.keys(summary.byReason).sort()).toEqual(["damaged","forget","lost-object"]);
});

test("a build unit is taken for the free space of its image once it is idle for the unit rule, young by the day rule or not; the planned evictions of the host cache budget never take one younger than the day",()=>{
 const now=10**12,unit=(name:string,idleHours:number):BuildUnitV1=>({path:`/s/debug/build/serde/${name}`,crate:"serde",profile:"debug",bytes:1000,lastUsedMs:now-idleHours*HOUR,held:false});
 const units=[unit("n1",1),unit("n2",2),unit("mid",5),unit("old",30)];
 const pressure=planUnitsV1({nowMs:now,needBytes:2000,units});
 expect(pressure.map(row=>[row.path.split("/").pop(),row.reason])).toEqual([["old","superseded"],["mid","pressure"]]);
 const planned=planUnitsByVictimsV1({nowMs:now,units,evictions:[{purpose:"r",bucket:2,bytes:10**6}],cycleBytes:Infinity,minimumAgeMs:retention.minimumAgeMilliseconds});
 expect(planned.map(row=>row.path.split("/").pop())).toEqual(["old"]);
 expect(planUnitsByVictimsV1({nowMs:now,units,evictions:[{purpose:"r",bucket:2,bytes:10**6}],cycleBytes:Infinity}).map(row=>row.path.split("/").pop())).toEqual(["old","mid"]);
});
