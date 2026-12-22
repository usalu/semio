import{bindCargoTargetStoreV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🎯️target/🟦️.ts";
/** 🔐️ Contract: separate OS processes share one pool without ever sharing a lane. The newest free lane of the same crate set is taken again (warm), a different crate set gets a lane of its own, the idle lanes are trimmed to the bound, a trimmer running next to the workers removes no lane a worker holds, and a killed holder frees its lane.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {UNIT_CACHE_POLICY_V1} from "../../../../🔏️key/🟦️.ts";
import {lanePathsV1,laneTargetNamespaceV1,crateKeyV1,enterLaneV1,laneIdsV1,readLaneV1,recordLaneBuildV1,recordLaneSizeV1} from "../../../🟦️.ts";
import {acquirePooledLaneV1,readPoolV1,trimPoolV1,type PoolReportV1} from "../../🟦️.ts";
import fullLane from "./🔣️full-lane.json" with {type:"json"};
import fullLaneSchema from "./📐️full-lane.json" with {type:"json"};
import Ajv from "ajv";

const here=fileURLToPath(new URL(".",import.meta.url)),worker=resolve(here,"📥️worker/🟦️.ts"),base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());mkdirSync(base,{recursive:true});
const scratch=()=>mkdtempSync(join(base,"lp-")),big=Number.MAX_SAFE_INTEGER;
const run=(args:string[])=>new Promise<number|null>(done=>{const child=spawn(process.execPath,[worker,...args],{stdio:["ignore","inherit","inherit"]});child.once("close",code=>done(code));});

test("a full warm lane releases its claim and the next writable lane is taken",async()=>{
 const root=scratch(),db=new Database(":memory:");
 try{
  expect(new Ajv({strict:true}).compile(fullLaneSchema)(fullLane)).toBe(true);
  const stamp=Date.now()/1000;
  for(const row of fullLane.lanes){
   const lane=enterLaneV1(root,row.id,undefined,fullLane.crates);
   lane.release();
   utimesSync(lane.paths.metadata,stamp+row.lastUsed,stamp+row.lastUsed);
  }
  expect(readPoolV1(root,Date.now()).sort((left,right)=>right.lastUsedMs-left.lastUsedMs).map(row=>row.id)).toEqual(fullLane.lanes.map(row=>row.id));
  const expected=db.query("SELECT json_extract(value,'$.id') AS id FROM json_each(?) WHERE json_extract(value,'$.writable') ORDER BY json_extract(value,'$.lastUsed') DESC LIMIT 1").get(JSON.stringify(fullLane.lanes)) as {id:string};
  const refused:string[]=[],lane=await acquirePooledLaneV1(root,{crates:fullLane.crates,quotaBytes:big},{
   enter:(...args)=>{
    const row=fullLane.lanes.find(candidate=>candidate.id===args[1]);
    if(row?.writable===false){refused.push(row.id);throw Object.assign(Error("lane metadata write failed"),{code:"ENOSPC"});}
    return enterLaneV1(...args);
   }
  });
  try{
   expect(refused).toEqual(["p1000"]);
   expect(lane.paths.id).toBe(expected.id);
   expect(readPoolV1(root,Date.now()).find(row=>row.id==="p1000")?.claimed).toBe(false);
  }finally{lane.release();}
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("minimum write space can reject the warm lane and select another",async()=>{
 const root=scratch(),db=new Database(":memory:");
 try{
  expect(new Ajv({strict:true}).compile(fullLaneSchema)(fullLane)).toBe(true);
  const stamp=Date.now()/1000,minimumFreeBytes=1024**2;
  for(const row of fullLane.lanes){
   const lane=enterLaneV1(root,row.id,undefined,fullLane.crates);
   lane.release();
   utimesSync(lane.paths.metadata,stamp+row.lastUsed,stamp+row.lastUsed);
  }
  const expected=db.query("SELECT json_extract(value,'$.id') AS id FROM json_each(?) WHERE json_extract(value,'$.writable') ORDER BY json_extract(value,'$.lastUsed') DESC LIMIT 1").get(JSON.stringify(fullLane.lanes)) as {id:string};
  const sampled:string[]=[],lane=await acquirePooledLaneV1(root,{crates:fullLane.crates,quotaBytes:big,minimumFreeBytes},{
   availableBytes:(id)=>{
    sampled.push(id);
    return fullLane.lanes.find(candidate=>candidate.id===id)?.writable?minimumFreeBytes:minimumFreeBytes-1;
   },
  });
  try{
   expect(lane.paths.id).toBe(expected.id);
   expect(sampled).toEqual(fullLane.lanes.map(row=>row.id));
   expect(readPoolV1(root,Date.now()).find(row=>row.id===sampled[0])?.claimed).toBe(false);
  }finally{lane.release();}
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("a failed lane record replacement removes its temporary file",()=>{
 const root=scratch(),paths=lanePathsV1(root,fullLane.lanes[0]!.id);
 try{
  mkdirSync(paths.builds,{recursive:true});
  const prior=join(paths.builds,"previous");
  writeFileSync(prior,"preserved");
  const before=readdirSync(paths.base).sort();
  recordLaneBuildV1(root,paths.id,fullLane.lanes[0]!.lastUsed);
  expect(readdirSync(paths.base).sort()).toEqual(before);
  expect(readFileSync(prior,"utf8")).toBe("preserved");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a lane below the requested free space releases its claim before entry",async()=>{
 const root=scratch(),crates=["minimum-space"];
 try{
  const warm=await acquirePooledLaneV1(root,{crates,quotaBytes:big});
  const id=warm.paths.id,sampled:string[]=[];
  warm.release();
  await expect(acquirePooledLaneV1(root,{crates,quotaBytes:big,minimumFreeBytes:1},{
   availableBytes:(id)=>{sampled.push(id);return 0;},
   enter:()=>{throw Error("The insufficient lane must not be entered");},
  })).rejects.toThrow(/compiler-lane-has-mib-free-and-requires/u);
  const selected=[...new Set(sampled)];
  expect(selected).toHaveLength(2);
  expect(selected[0]).toBe(id);
  expect(selected[1]).not.toBe(id);
  expect(readPoolV1(root,Date.now()).find(row=>row.id===id)?.claimed).toBe(false);
  expect(readPoolV1(root,Date.now()).find(row=>row.id===selected[1])?.claimed).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the lane of the same crate set is taken again, another crate set gets a lane of its own and the metadata names both",async()=>{
 const root=scratch();
 try{
  const first=await acquirePooledLaneV1(root,{crates:["a","b"],quotaBytes:big,owner:{session:"0123456789ab.p",agent:"alpha"}});
  expect(first.choice).toBe("new");const id=first.paths.id;first.release();
  const again=await acquirePooledLaneV1(root,{crates:["b","a","a"],quotaBytes:big});
  expect(again.choice).toBe("warm");expect(again.paths.id).toBe(id);
  const other=await acquirePooledLaneV1(root,{crates:["c"],quotaBytes:big});
  expect(other.choice).toBe("new");expect(other.paths.id).not.toBe(id);
  expect(readLaneV1(root,id)).toMatchObject({id,crateKey:crateKeyV1(["a","b"]),crates:["a","b"],session:"0123456789ab.p",agent:"alpha"});
  again.release();other.release();
  const warmC=await acquirePooledLaneV1(root,{crates:["c"],quotaBytes:big}),warmAB=await acquirePooledLaneV1(root,{crates:["a","b"],quotaBytes:big});
  expect([warmC.choice,warmAB.choice]).toEqual(["warm","warm"]);expect(warmC.paths.id).toBe(other.paths.id);expect(warmAB.paths.id).toBe(id);
  warmC.release();warmAB.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a fresh acquisition is a lane of its own even while a free lane of the same crate set is warm: the cold Cargo target a probe asks for",async()=>{
 const root=scratch();
 try{
  const first=await acquirePooledLaneV1(root,{crates:["a"],quotaBytes:big});const id=first.paths.id;first.release();
  const fresh=await acquirePooledLaneV1(root,{crates:["a"],quotaBytes:big,fresh:true});
  expect(fresh.choice).toBe("new");expect(fresh.paths.id).not.toBe(id);fresh.release();
  const warm=await acquirePooledLaneV1(root,{crates:["a"],quotaBytes:big});
  expect(warm.choice,"an ordinary acquisition still takes a warm lane").toBe("warm");warm.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the reserved default lane is no part of the pool and is never handed out or trimmed",async()=>{
 const root=scratch();
 try{
  const reserved=UNIT_CACHE_POLICY_V1.pool.reserved[0]!,entered=enterLaneV1(root,reserved,undefined,["x"]);entered.release();recordLaneSizeV1(root,reserved,10**12,0,Date.now());
  expect(readPoolV1(root,Date.now())).toEqual([]);
  const lane=await acquirePooledLaneV1(root,{crates:["x"],quotaBytes:1});
  expect(lane.paths.id).not.toBe(reserved);lane.release();
  expect(laneIdsV1(root)).toContain(reserved);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a busy pool grows beyond its bound up to the live maximum and trims back when its lanes are idle",async()=>{
 const root=scratch(),messages:string[]=[],report:PoolReportV1=(kind,parameters)=>{messages.push(kind+":"+JSON.stringify(parameters));};
 try{
  const bound=UNIT_CACHE_POLICY_V1.pool.maximumLanes,held=[];
  for(let index=0;index<bound+2;index++)held.push(await acquirePooledLaneV1(root,{crates:["k"+index],quotaBytes:big},{report}));
  expect(new Set(held.map(row=>row.paths.id)).size).toBe(bound+2);
  expect(messages.filter(row=>row.startsWith("overflow:")).length).toBe(2);
  for(const row of held)row.release();
  expect(laneIdsV1(root).length).toBe(bound+2);
  const next=await acquirePooledLaneV1(root,{crates:["fresh"],quotaBytes:big},{report});
  expect(laneIdsV1(root).length).toBeLessThanOrEqual(bound);
  expect(messages.some(row=>row.startsWith("trimmed:"))).toBe(true);
  expect(existsSync(next.paths.target)).toBe(true);next.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the recorded bytes bound the idle lanes, least recently used first, and a held lane is never removed",async()=>{
 const root=scratch();
 try{
  const ids=["m1","m2","m3"];
  for(const [index,id] of ids.entries()){const entered=enterLaneV1(root,id,undefined,["x"+index]);entered.release();recordLaneSizeV1(root,id,400,0,Date.now());await new Promise(done=>setTimeout(done,15));}
  const held=enterLaneV1(root,"m1",undefined,["x0"]);
  const result=trimPoolV1(root,{maximumLanes:16,maximumLiveLanes:32,quotaBytes:900},Date.now());
  expect(result.removed).toBe(1);expect(laneIdsV1(root)).toEqual(["m1","m3"]);
  held.release();
  expect(readPoolV1(root,Date.now()).map(row=>[row.id,row.claimed,row.bytes])).toEqual([["m1",false,400],["m3",false,400]]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("six processes and a trimmer share a three-set pool: nobody is ever alone-less in a lane and no held lane vanishes",async()=>{
 const root=scratch();
 try{
  const sets=[["a"],["b","c"],["d"]],codes=await Promise.all([...sets,...sets].map(crates=>run(["work",root,"12",String(big),...crates])).concat([run(["trim",root,"60","2","1"])]));
  expect(codes.every(code=>code===0),JSON.stringify(codes)).toBe(true);
  const rows=readFileSync(join(root,"events.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {kind:string;lane:string;choice:string;alone:boolean;present:boolean});
  expect(rows.length).toBe(72);
  expect(rows.filter(row=>!row.alone).length).toBe(0);
  expect(rows.filter(row=>!row.present).length).toBe(0);
  expect(rows.filter(row=>row.choice==="warm").length).toBeGreaterThan(0);
  expect(new Set(rows.map(row=>row.lane)).size).toBeGreaterThan(1);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);

test("a killed holder frees its lane for the next process",async()=>{
 const root=scratch();
 try{
  const child=spawn(process.execPath,[worker,"die",root,"z"],{stdio:["ignore","pipe","inherit"]});
  await new Promise<void>(done=>child.stdout.once("data",()=>done()));
  const [held]=readPoolV1(join(root,"u"),Date.now());expect(held!.claimed).toBe(true);
  const busy=await acquirePooledLaneV1(join(root,"u"),{crates:["z"],quotaBytes:big});
  expect(busy.paths.id).not.toBe(held!.id);busy.release();
  child.kill("SIGKILL");await new Promise(done=>child.once("close",done));await new Promise(done=>setTimeout(done,1300));
  expect(readPoolV1(join(root,"u"),Date.now()).find(row=>row.id===held!.id)!.claimed).toBe(false);
  const first=await acquirePooledLaneV1(join(root,"u"),{crates:["z"],quotaBytes:big}),second=await acquirePooledLaneV1(join(root,"u"),{crates:["z"],quotaBytes:big});
  expect(new Set([first.paths.id,second.paths.id])).toEqual(new Set([held!.id,busy.paths.id]));
  expect([first.choice,second.choice]).toEqual(["warm","warm"]);first.release();second.release();
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test("a layout-derived target preserves its predecessor and reuses the current binding",async()=>{const root=scratch();try{const old=enterLaneV1(root,"old",undefined,["a"]),target=join(old.paths.base,UNIT_CACHE_POLICY_V1.layout.target),prior=JSON.stringify({version:1,buildDirectory:join(old.paths.base,"b"),targetDirectory:target})+"\n",receipt=join(target,".cargo-store.json");mkdirSync(target,{recursive:true});writeFileSync(receipt,prior);old.release();const lane=await acquirePooledLaneV1(root,{crates:["a"],quotaBytes:big});const current=lane.paths.target;try{expect(lane.choice).toBe("warm");expect(lane.paths.id).toBe("old");expect(current).not.toBe(target);expect(join(current,".cargo-store.json").length).toBeLessThanOrEqual(256);await bindCargoTargetStoreV1({directory:join(root,"locks"),buildDirectory:lane.paths.build,targetDirectory:current,signal:new AbortController().signal});expect(JSON.parse(readFileSync(join(current,".cargo-store.json"),"utf8"))).toEqual({version:1,buildDirectory:lane.paths.build,targetDirectory:current});const changed=join(lane.paths.base,laneTargetNamespaceV1({version:UNIT_CACHE_POLICY_V1.layout.targetIdentityVersion,build:"b",target:UNIT_CACHE_POLICY_V1.layout.target}));expect(changed).not.toBe(current);await bindCargoTargetStoreV1({directory:join(root,"locks"),buildDirectory:join(lane.paths.base,"b"),targetDirectory:changed,signal:new AbortController().signal});expect(JSON.parse(readFileSync(join(changed,".cargo-store.json"),"utf8"))).toEqual({version:1,buildDirectory:join(lane.paths.base,"b"),targetDirectory:changed});expect(readFileSync(receipt,"utf8")).toBe(prior);}finally{lane.release();}const again=await acquirePooledLaneV1(root,{crates:["a"],quotaBytes:big});try{expect(again.paths.target).toBe(current);await bindCargoTargetStoreV1({directory:join(root,"locks"),buildDirectory:again.paths.build,targetDirectory:again.paths.target,signal:new AbortController().signal});expect(readFileSync(receipt,"utf8")).toBe(prior);}finally{again.release();}}finally{rmSync(root,{recursive:true,force:true});}});



test("external recovery claim protects the exact lane without making a normal pool claim live",async()=>{
 const {profileLivePortV1}=await import("../../../../🧹️gc/🧱️units/🟦️.ts"),{compilerActiveInLaneV1}=await import("../../../../🧹️gc/🛡️compilers/🟦️.ts"),{tryClaimV1}=await import("../../../../🔒️lock/🟦️.ts"),{laneRecoveryClaimNameV1}=await import("../../../🟦️.ts");
 const root=scratch(),store=join(root,"store"),cache=join(store,"u");mkdirSync(cache,{recursive:true});
 try{
  const lane=await acquirePooledLaneV1(cache,{crates:["recovery"],quotaBytes:big});const id=lane.paths.id,profile={buildDirectory:lane.paths.build,profileDirectory:join(lane.paths.base,"prototype"),profile:"prototype"};
  try{
   expect(await lane.recoverStorage(1024)).toBe(true);
   expect(readPoolV1(cache,Date.now()).find(row=>row.id===id)?.claimed).toBe(true);
  }finally{lane.release();}
  mkdirSync(join(profile.profileDirectory,"build"),{recursive:true});
  const ordinary=tryClaimV1(join(cache,UNIT_CACHE_POLICY_V1.layout.locks),"lane-"+id)!;
  try{
   expect(profileLivePortV1(store)(profile)).toBe(false);
   const recovery=tryClaimV1(join(cache,UNIT_CACHE_POLICY_V1.layout.locks),laneRecoveryClaimNameV1(id))!;
   try{expect(profileLivePortV1(store)(profile)).toBe(true);expect(compilerActiveInLaneV1(store,id)).toBe(true);}finally{recovery.release();}
   expect(profileLivePortV1(store)(profile)).toBe(false);
  }finally{ordinary.release();}
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("recovery honors cancellation and closes the original lane",async()=>{
 const root=scratch(),stop=new AbortController();
 try{
  const lane=await acquirePooledLaneV1(root,{crates:["cancel-recovery"],quotaBytes:big},{signal:stop.signal});
  stop.abort();
  await expect(lane.recoverStorage(1024)).rejects.toBeDefined();
  expect(readPoolV1(root,Date.now()).find(row=>row.id===lane.paths.id)?.claimed).toBe(true);
  lane.release();
  await expect(lane.recoverStorage(1024)).rejects.toThrow("an-open-idle-lane-is-required-for");
  expect(readPoolV1(root,Date.now()).find(row=>row.id===lane.paths.id)?.claimed).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("new lane headroom sheds only an idle sibling before admission",async()=>{
 const fixture=JSON.parse(readFileSync(join(here,"📉️new-lane-headroom.json"),"utf8")),db=new Database(":memory:");
 try{
  const expected=db.query("SELECT CASE WHEN ? = 0 AND ? + ? >= ? THEN 1 ELSE 0 END AS admitted");
  for(const row of fixture.cases){
   const root=scratch();let sibling:Awaited<ReturnType<typeof acquirePooledLaneV1>>|undefined;
   try{
    sibling=await acquirePooledLaneV1(root,{crates:["sibling"],quotaBytes:big});const siblingBase=sibling.paths.base;
    if(!row.held)sibling.release();
    const oracle=expected.get(Number(row.held),fixture.free,fixture.reclaimed,fixture.minimum) as {admitted:number};
    expect(Boolean(oracle.admitted)).toBe(row.admitted);
    const acquire=()=>acquirePooledLaneV1(root,{crates:["new"],quotaBytes:big,minimumFreeBytes:fixture.minimum,fresh:true},{availableBytes:()=>fixture.free+(existsSync(siblingBase)?0:fixture.reclaimed)});
    if(row.admitted){const lane=await acquire();try{expect(existsSync(siblingBase)).toBe(false);}finally{lane.release();}}
    else{await expect(acquire()).rejects.toMatchObject({code:"ENOSPC"});expect(existsSync(siblingBase)).toBe(true);}
   }finally{sibling?.release();rmSync(root,{recursive:true,force:true});}
  }
 }finally{db.close();}
});
