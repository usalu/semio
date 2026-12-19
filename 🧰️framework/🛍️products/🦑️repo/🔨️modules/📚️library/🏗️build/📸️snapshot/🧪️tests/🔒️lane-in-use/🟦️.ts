import {snapshotTestRepoV1} from "../🚪️gate/🟦️.ts";
/** 🔒️ Contract: a lane a live command holds is never removed, recycled or rewritten in place by another command: pruning (by age or by surplus) skips it, a capture or refresh of it refuses, a second command takes the next lane of the pool, and two commands that run at once each read a complete tree of their own to the end; the lane of a dead command is reclaimed and a lane in advance form (a generation file instead of a manifest) lives as long as that file is young.
 * @see ../../🔒️lease/🟦️.ts
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotRefreshLaneV1} from "../../⏩️advance/🟦️.ts";
import {snapshotAdoptOwnV1,snapshotFreezeOwnV1} from "../../🧊️frozen/🟦️.ts";
import {snapshotCaptureV1} from "../../🟦️.ts";
import {snapshotPruneV1,snapshotPruneBackingV1,snapshotPruneInodesV1,snapshotTakeLaneV1} from "../../🪨️lane-store/🟦️.ts";
import {snapshotPruneBackingV1 as pruneLeafBacking} from "../../🧹️lanes/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),main=join(here,"../../🟦️.ts");
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-lane-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const age=(path:string,hours:number)=>{const at=new Date(Date.now()-hours*3600_000);utimesSync(path,at,at);};
const lane=(base:string,name:string,hours:number)=>{write(base,`${name}/marker`,name);write(base,`${name}.lane.json`,'{"generation":1}');age(join(base,`${name}.lane.json`),hours);};
const live=(directory:string)=>{const root=join(directory,"live");write(root,"🧰️framework/a/x.ts","export const x=1;\n");write(root,"package.json","{}");return root;};

test("pressure keeps incremental coordination directories and retires ordinary lanes",scratch(async directory=>{
 const {default:row}=await import("./coordination.vectors.json"),db=new Database(":memory:");
 try{
  const expected=(db.query("select value name from json_each(?) where value not in (?,?,?) order by value").all(JSON.stringify(row.directories),policy.incremental.lane,policy.incremental.lane+policy.incremental.queueSuffix,policy.incremental.lane+".readers") as {name:string}[]).map(item=>item.name);
  expect(expected).toEqual(row.retired);
  for(const [index,prune] of [snapshotPruneBackingV1,pruneLeafBacking].entries()){
   const base=join(directory,String(index)),backing=join(directory,"backing");mkdirSync(backing,{recursive:true});
   for(const name of row.directories)write(base,`${name}/marker`,name);
   expect([...(await prune(base,backing,Date.now()+1000,{targetAvailableBytes:1,quietMs:0,availableBytes:()=>0}))].sort()).toEqual(expected);
   for(const name of row.directories)expect(existsSync(join(base,name,"marker"))).toBe(!expected.includes(name));
  }
 }finally{db.close();}
}));

test("pressure pruning retires only quiet unmounted lanes until measured space recovers",scratch(async directory=>{
 const {default:row}=await import("./pressure.vectors.json"),base=join(directory,"base"),held=[];
 const db=new Database(":memory:");
 try{
  for(const entry of row.lanes){
   lane(base,entry.name,entry.hours);
   if(entry.held)held.push(await snapshotTakeLaneV1(base,entry.name));
  }
  const availableBytes=()=>row.initialBytes+row.lanes.filter(entry=>!existsSync(join(base,entry.name))).reduce((sum,entry)=>sum+entry.bytes,0);
  const expected=db.query("with eligible as (select json_extract(value,'$.name') name, json_extract(value,'$.bytes') bytes, json_extract(value,'$.hours') hours from json_each(?1) where json_extract(value,'$.name')<>'main' and not json_extract(value,'$.held') and not json_extract(value,'$.mounted') and json_extract(value,'$.hours')>=?2), ranked as (select name,hours,coalesce(sum(bytes) over(order by hours desc,name rows between unbounded preceding and 1 preceding),0) prior from eligible) select name from ranked where prior<?3 order by hours desc,name").all(JSON.stringify(row.lanes),row.quietHours,row.targetBytes-row.initialBytes) as {name:string}[];
  expect(expected.map(e=>e.name)).toEqual(row.expected);
  const mounts=row.lanes.filter(entry=>entry.mounted).map(entry=>entry.mountAtRoot?join(base,entry.name):join(base,entry.name,"nested-volume"));
  const gone=await snapshotPruneV1(base,Date.now(),policy,{mountPoints:()=>mounts,pressure:{targetAvailableBytes:row.targetBytes,quietMs:row.quietHours*3600_000,availableBytes}});
  expect(gone).toEqual(row.expected);
  expect(availableBytes()).toBeGreaterThanOrEqual(row.targetBytes);
  for(const entry of row.lanes)expect(existsSync(join(base,entry.name,"marker"))).toBe(!row.expected.includes(entry.name));
 }finally{db.close();for(const entry of held)entry.release();}
}));

test("inode pressure retires idle lanes oldest first until the free inodes recover, never a held, recent or main lane, like the SQLite model",scratch(async directory=>{
 const {default:row}=await import("./inode-pressure.vectors.json"),base=join(directory,"base"),held=[],db=new Database(":memory:");
 try{
  for(const entry of row.lanes){lane(base,entry.name,entry.hours);if(entry.held)held.push(await snapshotTakeLaneV1(base,entry.name));}
  const freeInodes=()=>row.initialFreeInodes+row.lanes.filter(entry=>!existsSync(join(base,entry.name))).reduce((sum,entry)=>sum+entry.files,0);
  const expected=db.query("with eligible as (select json_extract(value,'$.name') name, json_extract(value,'$.files') files, json_extract(value,'$.hours') hours from json_each(?1) where json_extract(value,'$.name')<>'main' and not json_extract(value,'$.held') and json_extract(value,'$.hours')>=?2), ranked as (select name,coalesce(sum(files) over(order by hours desc,name rows between unbounded preceding and 1 preceding),0) before from eligible) select name from ranked where ?3+before<?4 order by before").all(JSON.stringify(row.lanes),row.quietHours,row.initialFreeInodes,row.targetFreeInodes) as {name:string}[];
  expect(expected.map(entry=>entry.name)).toEqual(row.expected);
  const gone=await snapshotPruneInodesV1(base,Date.now(),{targetFreeInodes:row.targetFreeInodes,quietMs:row.quietHours*3600_000,freeInodes},{mountPoints:()=>[]});
  expect(gone).toEqual(row.expected);
  expect(freeInodes()).toBeGreaterThanOrEqual(row.targetFreeInodes);
  for(const entry of row.lanes)expect(existsSync(join(base,entry.name,"marker"))).toBe(!row.expected.includes(entry.name));
  expect(await snapshotPruneInodesV1(base,Date.now(),{targetFreeInodes:1,quietMs:0,freeInodes:()=>null},{mountPoints:()=>[]})).toEqual([]);
 }finally{db.close();for(const entry of held)entry.release();}
}));

test("a missing backing volume cannot retire a lane, and a matching backing can",scratch(async directory=>{
 const base=join(directory,"base"),backing=join(directory,"compiler-backing");
 lane(base,"eligible",7);
 mkdirSync(backing);
 const pressure={targetAvailableBytes:11,quietMs:10,availableBytes:()=>10};
 expect(await snapshotPruneBackingV1(base,join(directory,"missing"),Date.now(),pressure)).toEqual([]);
 expect(existsSync(join(base,"eligible","marker"))).toBe(true);
 expect(await snapshotPruneBackingV1(base,backing,Date.now(),{...pressure,availableBytes:()=>11})).toEqual([]);
 expect(existsSync(join(base,"eligible","marker"))).toBe(true);
 expect(await snapshotPruneBackingV1(base,backing,Date.now(),pressure)).toEqual(["eligible"]);
 expect(existsSync(join(base,"eligible"))).toBe(false);
}));

test("a cancelled pressure census leaves an acquired idle lane intact",scratch(async directory=>{
 const base=join(directory,"base"),abort=new AbortController(),reason=Error("stop pressure pruning");
 lane(base,"eligible",7);
 await expect(snapshotPruneV1(base,Date.now(),policy,{
  signal:abort.signal,pressure:{targetAvailableBytes:11,quietMs:10,availableBytes:()=>{abort.abort(reason);return 10;}},
 })).rejects.toBe(reason);
 expect(readFileSync(join(base,"eligible","marker"),"utf8")).toBe("eligible");
 expect(existsSync(join(base,"eligible.lock"))).toBe(false);
}));

test("pressure recovery progress can cancel before removing the next leased lane",scratch(async directory=>{
 const base=join(directory,"base"),abort=new AbortController(),reason=Error("stop after one retirement"),steps:string[]=[];
 lane(base,"first",7);lane(base,"second",6);
 await expect(snapshotPruneV1(base,Date.now(),policy,{
  signal:abort.signal,pressure:{targetAvailableBytes:11,quietMs:10,availableBytes:()=>10},
  progress:async name=>{steps.push(name);await Promise.resolve();if(name==="second")abort.abort(reason);},
 })).rejects.toBe(reason);
 expect(steps).toEqual(["first","second"]);
 expect(existsSync(join(base,"first"))).toBe(false);
 expect(readFileSync(join(base,"second","marker"),"utf8")).toBe("second");
 expect(existsSync(join(base,"second.lock"))).toBe(false);
}));

test("pruning skips a lane a live command holds however old it is or however many lanes exist, and removes a dead command's lane",scratch(async directory=>{
 const base=join(directory,"base"),small={...policy,storage:{...policy.storage,maximumLanes:2}} as never;
 for(const [name,hours] of [["held",72],["dead",72],["old",30],["a",3],["b",2],["c",1]] as const)lane(base,name,hours);
 mkdirSync(join(base,"held.lock"),{recursive:true});writeFileSync(join(base,"held.lock/owner"),String(process.ppid));
 mkdirSync(join(base,"dead.lock"),{recursive:true});writeFileSync(join(base,"dead.lock/owner"),"999999");
 const gone=await snapshotPruneV1(base,Date.now(),small);
 expect(existsSync(join(base,"held/marker"))).toBe(true);expect(existsSync(join(base,"held.lane.json"))).toBe(true);
 expect(gone).toContain("dead");expect(gone).toContain("old");expect(gone).not.toContain("held");
 expect(existsSync(join(base,"dead"))).toBe(false);expect(existsSync(join(base,"dead.lane.json"))).toBe(false);expect(existsSync(join(base,"dead.lock"))).toBe(false);
 expect(existsSync(join(base,"held.lock"))).toBe(true);
}));

test("the declared policy caps idle lanes by age and by count (language-agnostic vectors in declared-caps.json)",scratch(async directory=>{
 expect(policy.storage.keepHours).toBeLessThanOrEqual(8);expect(policy.storage.maximumLanes).toBeLessThanOrEqual(8);
 const rows=JSON.parse(readFileSync(join(here,"🔣️declared-caps.json"),"utf8")) as {id:string;lanes:{name:string;hours:number}[];gone:string[]}[];
 for(const row of rows){
  const base=join(directory,row.id);
  for(const entry of row.lanes)lane(base,entry.name,entry.hours);
  expect([...await snapshotPruneV1(base,Date.now(),policy as never)].sort(),row.id).toEqual([...row.gone].sort());
 }
}));

test("lane pruning preserves the live owner's frozen writeback backup",scratch(async directory=>{
 const rows=JSON.parse(readFileSync(join(here,"🔣️frozen-prune.json"),"utf8")) as {id:string;maximumLanes:number;lanes:{name:string;hours:number;held:boolean;backup:boolean}[];gone:string[];preservedBackups:string[]}[];
 const schema=JSON.parse(readFileSync(join(here,"🔣️frozen-prune.schema.json"),"utf8"));
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 const oracle=new Database(":memory:");
 try{
  for(const row of rows){
   const base=join(directory,row.id),limits={...policy,storage:{...policy.storage,maximumLanes:row.maximumLanes}} as never;
   const byAge=oracle.query(`
    select json_extract(value,'$.name') as name, json_extract(value,'$.hours') as hours
    from json_each(?) where not json_extract(value,'$.held') order by hours desc, name
   `).all(JSON.stringify(row.lanes)) as Array<{name:string;hours:number}>;
   const surplus=Math.max(0,row.lanes.length-row.maximumLanes);
   const expected=byAge.filter((item,index)=>item.hours>policy.storage.keepHours||index<surplus).map(item=>item.name);
   expect(expected,row.id).toEqual(row.gone);
   const held=[];
   try{
    for(const entry of row.lanes){
     lane(base,entry.name,entry.hours);
     if(entry.held)held.push(await snapshotTakeLaneV1(base,entry.name));
     if(entry.backup)write(base,`${entry.name}.frozen/marker`,entry.name);
    }
    expect(await snapshotPruneV1(base,Date.now(),limits),row.id).toEqual(row.gone);
    const backups=row.lanes.filter(entry=>existsSync(join(base,`${entry.name}.frozen`))).map(entry=>entry.name);
    expect(backups,row.id).toEqual(row.preservedBackups);
    for(const name of backups)expect(readFileSync(join(base,`${name}.frozen/marker`),"utf8")).toBe(name);
   }finally{for(const entry of held)entry.release();}
  }
 }finally{oracle.close();}
}));

test("a writeback restores the exact frozen file after concurrent pruning",scratch(async directory=>{
 const base=join(directory,"base"),snapshotRoot=join(base,"held"),liveRoot=join(directory,"live"),file="Cargo.lock";
 lane(base,"held",72);
 write(snapshotRoot,file,"captured");
 write(liveRoot,file,"captured");
 const owner=await snapshotTakeLaneV1(base,"held");
 try{
  const frozen=snapshotFreezeOwnV1({base,lane:owner.lane,snapshotRoot,owned:[file]});
  write(snapshotRoot,file,"rewritten");
  expect(await snapshotPruneV1(base,Date.now())).toEqual([]);
  const result=snapshotAdoptOwnV1({liveRoot,snapshotRoot,frozen});
  expect(result.conflicts).toEqual([]);
  expect(result.restored).toEqual([file]);
  expect(readFileSync(join(liveRoot,file),"utf8")).toBe("rewritten");
  expect(readFileSync(join(snapshotRoot,file),"utf8")).toBe("captured");
  expect(existsSync(frozen.directory)).toBe(false);
 }finally{owner.release();}
}));

test("the backup suffix is reserved and pruning preserves a directory with independent lane metadata",scratch(async base=>{
 const request=await snapshotTakeLaneV1(base,"other.FROZEN");
 try{expect(request.lane).toBe("other.FROZEN-lane");}finally{request.release();}
 lane(base,"retired",30);
 lane(base,"retired.frozen",72);
 expect(await snapshotPruneV1(base,Date.now())).toEqual(["retired"]);
 expect(readFileSync(join(base,"retired.frozen","marker"),"utf8")).toBe("retired.frozen");
}));

test("a lane in advance form (a generation file and no manifest) lives while that file is young and goes when it is old",scratch(async directory=>{
 const base=join(directory,"base");lane(base,"young",1);lane(base,"stale",30);
 expect(await snapshotPruneV1(base,Date.now())).toEqual(["stale"]);
 expect(existsSync(join(base,"young/marker"))).toBe(true);
}));

test("a second command takes the next lane of the pool, and neither a capture nor a refresh of the held lane rewrites it",scratch(async directory=>{
 const base=join(directory,"base"),root=live(directory);
 const first=await snapshotTakeLaneV1(base,"h95",policy as never,process.ppid),second=await snapshotTakeLaneV1(base,"h95");
 expect([first.lane,second.lane,second.busy]).toEqual(["h95","h95-2",true]);
 write(base,"h95/marker","first");write(base,"h95.lane.json",'{"generation":1}');
 await expect(snapshotCaptureV1({root,lane:"h95"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}})).rejects.toThrow("snapshot-lane-busy: h95");
 await expect(snapshotRefreshLaneV1({base,lane:"h95",generation:2},{clone:async()=>{throw Error("cloned");}})).rejects.toThrow("snapshot-lane-busy: h95");
 expect(readFileSync(join(base,"h95/marker"),"utf8")).toBe("first");
 const own=await snapshotCaptureV1({root,lane:"h95-2"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});
 expect(own.files).toBe(2);expect(readFileSync(join(base,"h95/marker"),"utf8")).toBe("first");
 second.release();first.release();
}));

const script=`import {readFileSync,writeFileSync} from "node:fs";
const path=process.cwd().split("/🧰️framework")[0]+"/🧰️framework/a/x.ts",first=readFileSync(path,"utf8");
await new Promise(done=>setTimeout(done,Number(process.env.WAIT)));
writeFileSync(process.env.PROBE+"."+process.pid,JSON.stringify({root:process.cwd().split("/🧰️framework")[0],first,last:readFileSync(path,"utf8")}));
`;
const runner=(directory:string,root:string,base:string)=>{
 const file=join(directory,"runner.ts");
 writeFileSync(file,`import {snapshotRunV1} from ${JSON.stringify(main)};
const [root,base]=process.argv.slice(2),environment={...process.env};
for(const name of ["SEMIO_SOURCE_SNAPSHOT","SEMIO_LANGUAGE"])delete environment[name];
const outcome=await snapshotRunV1({root,cwd:root,operation:["cargo"],mode:"root",entry:root+"/child.mjs",arguments:[],environment,lane:"h95"},{repoCommand:${JSON.stringify(snapshotTestRepoV1)},base,heavyMembers:[],link:async()=>{},sleep:async()=>{},notice:()=>{}});
process.stdout.write(JSON.stringify({kind:outcome.kind,code:outcome.kind==="spawned"?outcome.code:-1,root:outcome.receipt?.snapshotRoot}));
`);
 return file;
};

test("two commands that run at once read a complete tree of their own to the end, and the one that ends first leaves the other's lane alone",scratch(async directory=>{
 const root=live(directory),base=join(directory,"base"),probe=join(directory,"probe"),file=runner(directory,root,base);
 write(root,"child.mjs",script);
 const start=(wait:number)=>new Promise<{kind:string;code:number;root:string}>(done=>{let out="";const child=spawn(process.execPath,[file,root,base],{env:{...process.env,WAIT:String(wait),PROBE:probe},stdio:["ignore","pipe","inherit"]});child.stdout.on("data",chunk=>{out+=chunk;});child.on("close",()=>done(JSON.parse(out)));});
 const [slow,fast]=await Promise.all([start(2500),start(300)]);
 expect([slow.kind,fast.kind]).toEqual(["spawned","spawned"]);expect(slow.root).not.toBe(fast.root);
 const probes=readdirSync(directory).filter(name=>name.startsWith("probe.")).map(name=>JSON.parse(readFileSync(join(directory,name),"utf8")) as {root:string;first:string;last:string});
 expect(probes).toHaveLength(2);expect(new Set(probes.map(row=>row.root)).size).toBe(2);
 for(const row of probes)expect([row.first,row.last]).toEqual(["export const x=1;\n","export const x=1;\n"]);
}));
