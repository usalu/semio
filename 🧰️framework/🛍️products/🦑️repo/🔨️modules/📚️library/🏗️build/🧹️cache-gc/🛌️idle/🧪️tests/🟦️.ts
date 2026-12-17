/** 🧪️ Tests for compaction on idle: the plan against an independent Python model, the stamp rules with scripted ports, and a throwaway APFS image with two short-lived holders. */
import {expect,test} from "bun:test";
import {execFileSync,spawnSync} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync,unlinkSync} from "node:fs";
import {join} from "node:path";
import {testScratchRootV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🟦️.ts";
import {acquireResourceLease} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {createNativeImageDarwinReclaimPortV1,reclaimNativeImageV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import {cacheImageRetirementModeV1,compactOnIdleV1,planIdleCompactionV1,retireOversizeImagesV1,runIdleCacheCollectionV1,type IdleCompactionPortsV1,type OversizeRetirementPortsV1} from "../🟦️.ts";

import idleCollectionCases from "./🔣️idle-run.json" with {type:"json"};
import retirementModes from "./🔣️retirement-mode.json" with {type:"json"};
import scopedIdleCases from "./🔣️scoped-idle.json" with {type:"json"};

test("background selected collections do not queue image retirement",async()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; db=sqlite3.connect(':memory:'); print(json.dumps([db.execute(\"select case when ? or ?='1' then 'idle' else 'foreground' end\",(r['idle'],r['background'])).fetchone()[0] for r in json.load(sys.stdin)]))"],{input:JSON.stringify(retirementModes),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(retirementModes.map(row=>row.mode));
 for(const row of retirementModes){
  const mode=cacheImageRetirementModeV1(row.idle,row.background??undefined),waits:number[]=[];
  expect(mode).toBe(row.mode as typeof mode);
  await retireOversizeImagesV1({partitions:["rust"],mode,ports:{oversize:()=>true,pressureDrain:()=>180000,dismantle:async(_partition,wait)=>{waits.push(wait);return"done";},regrow:async(_partition,wait)=>{waits.push(wait);return"retired";}}});
  expect(waits).toEqual(mode==="idle"?[0,0]:[180000,180000]);
 }
});

const HOUR=3600000;
test("the plan equals the independent Python model on every combination",()=>{
 const rows=[true,false].flatMap(due=>[undefined,0,HOUR-1,HOUR,5*HOUR].map(lastAt=>({partition:"p",due,lastAt}))),now=5*HOUR;
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({rows,now,minimum:HOUR}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(planIdleCompactionV1(rows,now,HOUR).map(row=>row.verdict)).toEqual(JSON.parse(run.stdout));
});

const scripted=(over:Partial<IdleCompactionPortsV1>,log:string[]=[]):IdleCompactionPortsV1=>({now:()=>10*HOUR,due:()=>true,lastAt:()=>undefined,stamp:(partition,at)=>{log.push("stamp "+partition+" "+at);},reclaim:async partition=>{log.push("reclaim "+partition);return{outcome:"reclaimed",beforeBytes:10,afterBytes:4};},...over});

test("a compacted image is stamped, a busy or not due or too recent one is not touched and a failure never throws",async()=>{
 const log:string[]=[];
 const out=await compactOnIdleV1({partitions:["a","b","c","d","e"],minimumIntervalMilliseconds:HOUR,maximumMilliseconds:60000,ports:scripted({
  due:partition=>partition!=="b",lastAt:partition=>partition==="c"?10*HOUR-5:undefined,
  reclaim:async partition=>{log.push("reclaim "+partition);if(partition==="d")return{outcome:"skipped",reason:"lease-timeout"};if(partition==="e")throw Error("cycle failed");return{outcome:"reclaimed",beforeBytes:10,afterBytes:4};},
  stamp:(partition,at)=>{log.push("stamp "+partition+" "+at);}})});
 expect(out.map(row=>row.result)).toEqual(["compacted","not-due","too-soon","busy","failed"]);
 expect(log).toEqual(["reclaim a","stamp a "+10*HOUR,"reclaim d","reclaim e"]);
});

test("the pass stops at its bound and leaves the rest untouched",async()=>{
 const log:string[]=[];
 const out=await compactOnIdleV1({partitions:["a","b"],minimumIntervalMilliseconds:HOUR,maximumMilliseconds:50,ports:scripted({reclaim:async(partition,signal)=>{log.push("reclaim "+partition);await new Promise<void>(done=>signal.addEventListener("abort",()=>done(),{once:true}));return{outcome:"skipped",reason:"lease-timeout"};}},log)});
 expect(out.map(row=>row.result)).toEqual(["busy","busy"]);expect(log).toEqual(["reclaim a"]);
});

const tool=(program:string,args:string[])=>spawnSync(program,args,{encoding:"utf8"});
const detach=(root:string):void=>{tool("/usr/bin/hdiutil",["detach",root,"-force"]);};

test.skipIf(process.platform!=="darwin")("on a throwaway image two short-lived holders keep it busy, the last release compacts it, and an opener that arrives meanwhile waits and succeeds",async()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("idle"),"image-"))),image=join(directory,"fixed.dmg"),root=join(directory,"m"),leases=join(directory,"leases"),resource="native-fixed-image:"+directory;
 try{
  mkdirSync(root);mkdirSync(leases);
  expect(tool("/usr/bin/hdiutil",["create","-size","400m","-fs","APFS","-volname","idle",image]).status).toBe(0);
  const backing=image;
  expect(tool("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",root,backing]).status).toBe(0);
  writeFileSync(join(root,"big"),Buffer.alloc(150*1048576,7));execFileSync("/bin/sync");unlinkSync(join(root,"big"));execFileSync("/bin/sync");
  const blocks=()=>lstatSync(backing).blocks*512,before=blocks();
  expect(before).toBeGreaterThan(100*1048576);
  const events:string[]=[];let opener:Promise<void>|undefined;
  const exec=(program:string,args:readonly string[])=>Promise.resolve(execFileSync(program,[...args],{encoding:"utf8",maxBuffer:67108864}));
  const ports:IdleCompactionPortsV1={now:Date.now,due:()=>true,lastAt:()=>undefined,stamp:()=>undefined,
   reclaim:async(_partition,signal)=>{
    let lease;
    try{lease=await acquireResourceLease({directory:leases,resource,mode:"exclusive",signal,timeoutMs:0});}catch{return{outcome:"skipped",reason:"lease-timeout"};}
    try{
     const port=createNativeImageDarwinReclaimPortV1({image:backing,cwd:directory,mountPoint:root,run:exec,cleanupRun:exec}),start=port.allocatedBytes();
     const result=await reclaimNativeImageV1(port,{check:()=>{},progress:done=>{if(done===1&&opener===undefined){events.push("opener asks");opener=acquireResourceLease({directory:leases,resource,mode:"shared",signal:new AbortController().signal}).then(held=>{events.push("opener holds");held.release();});}}});
     events.push("cycle ends");return{outcome:"reclaimed",beforeBytes:start,afterBytes:result.afterBytes};
    }finally{lease.release();events.push("exclusive released");}
   }};
  const first=await acquireResourceLease({directory:leases,resource,mode:"shared",signal:new AbortController().signal}),second=await acquireResourceLease({directory:leases,resource,mode:"shared",signal:new AbortController().signal});
  const busy=await compactOnIdleV1({partitions:["x"],ports,minimumIntervalMilliseconds:HOUR,maximumMilliseconds:120000});
  expect(busy[0]!.result).toBe("busy");expect(blocks()).toBe(before);expect(tool("/sbin/mount",[]).stdout).toContain(root);
  first.release();
  expect((await compactOnIdleV1({partitions:["x"],ports,minimumIntervalMilliseconds:HOUR,maximumMilliseconds:120000}))[0]!.result).toBe("busy");
  second.release();
  const done=await compactOnIdleV1({partitions:["x"],ports,minimumIntervalMilliseconds:HOUR,maximumMilliseconds:120000});
  expect(done[0]!.result,JSON.stringify(done)).toBe("compacted");
  await opener;
  expect(events.indexOf("opener asks")).toBeGreaterThanOrEqual(0);
  expect(events.indexOf("opener holds")).toBeGreaterThan(events.indexOf("exclusive released"));
  expect(blocks()).toBeLessThan(before-50*1048576);
 }finally{detach(root);rmSync(directory,{recursive:true,force:true});}
},240000);

const ORACLE="import json,sys\nd=json.load(sys.stdin)\nout=[]\nfor p in d['order']:\n    if p not in d['oversize']:continue\n    s=d['script'][p]\n    if s.startswith('throw:'):out.append([p,'refused'])\n    elif s in('busy','partial'):out.append([p,'kept'])\n    elif s=='retired':out.append([p,'retired'])\n    else:out.append([p,'kept'])\nprint(json.dumps(out))";

test("one refused retirement keeps its image and reports why, and the images after it are still retired; the outcomes equal an independent Python model",async()=>{
 const order=["rust","dependencies","graph","products","tools"],oversize=["rust","dependencies","graph","products"],script:Record<string,string>={rust:"retired",dependencies:"throw:Live link /w/node_modules points into the Native image /w/.cache/b/d; retiring it would break every tool that resolves through the link",graph:"busy",products:"retired",tools:"retired"};
 const log:string[]=[],ports:OversizeRetirementPortsV1={oversize:partition=>oversize.includes(partition),dismantle:async partition=>{log.push("dismantle "+partition);if(script[partition]!.startsWith("throw:"))throw Error(script[partition]!.slice(6));return script[partition]==="busy"?"busy":"done";},regrow:async partition=>{log.push("regrow "+partition);return script[partition]!;}};
 const rows=await retireOversizeImagesV1({partitions:order,mode:"foreground",ports});
 const run=spawnSync("python3",["-I","-c",ORACLE],{input:JSON.stringify({order,oversize,script}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(rows.map(row=>[row.partition,row.result])).toEqual(JSON.parse(run.stdout));
 expect(rows.find(row=>row.partition==="dependencies")!.message).toContain("Live link");
 expect(log).toEqual(["dismantle rust","regrow rust","dismantle dependencies","dismantle graph","dismantle products","regrow products"]);
});

test("a cancelled pass stops at once with the cancellation and does not report it as a refusal",async()=>{
 const control=new AbortController(),ports:OversizeRetirementPortsV1={oversize:()=>true,dismantle:async()=>{control.abort();throw Error("aborted");},regrow:async()=>"retired"};
 await expect(retireOversizeImagesV1({partitions:["a","b"],mode:"foreground",ports,signal:control.signal})).rejects.toThrow("aborted");
});

test("idle oversize retirement never requests a writer drain under pressure",async()=>{
 const cases=[{mode:"idle",pressureDrain:180000,expected:0},{mode:"foreground",pressureDrain:180000,expected:180000}] as const;
 const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; rows=json.load(sys.stdin); db=sqlite3.connect(':memory:'); print(json.dumps([db.execute(\"select case when ?='idle' then 0 else ? end\",(row['mode'],row['pressureDrain'])).fetchone()[0] for row in rows]))"],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.expected));
 for(const row of cases){
  const waits:number[]=[];
  await retireOversizeImagesV1({partitions:["rust"],mode:row.mode,ports:{oversize:()=>true,pressureDrain:()=>row.pressureDrain,
   dismantle:async(_partition,wait)=>{waits.push(wait);return"done";},regrow:async(_partition,wait)=>{waits.push(wait);return"retired";}}});
  expect(waits).toEqual([row.expected,row.expected]);
 }
});

test("idle dry-run preserves dependency generations, worker homes and image contents",async()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; rows=json.load(sys.stdin); db=sqlite3.connect(':memory:'); print(json.dumps([[v for (v,) in db.execute(\"select 'dependencies:' || case ? when 1 then 'plan' else 'collect' end union all select 'retire' where ?=0 union all select 'images:' || case ? when 1 then 'plan' else 'reclaim' end\",(row['dryRun'],)*3)] for row in rows]))"],{input:JSON.stringify(idleCollectionCases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(idleCollectionCases.map(row=>row.actions));
 for(const row of idleCollectionCases){
  const actions:string[]=[];
  await runIdleCacheCollectionV1(row.dryRun,{
   collectDependencies:async plan=>{actions.push(plan?"dependencies:plan":"dependencies:collect");},
   retire:async()=>{actions.push("retire");},
   reclaimImages:async plan=>{actions.push(plan?"images:plan":"images:reclaim");},
  });
  expect(actions).toEqual(row.actions);
 }
});

test("scoped idle collection stays inside selected images and preserves a held rust image",async()=>{
 const rows=scopedIdleCases;
 const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; db=sqlite3.connect(':memory:'); rows=json.load(sys.stdin); print(json.dumps([[v for (v,) in db.execute(\"select 'dependencies:collect' where ? is null or exists(select 1 from json_each(?) where value='dependencies') union all select 'retire' where ? is null union all select case when ? then 'plan:' when ? and value='rust' then 'busy:' else 'reclaim:' end || value from json_each(coalesce(?, '[\\\"rust\\\",\\\"dependencies\\\"]'))\",(json.dumps(r['selected']) if r['selected'] is not None else None, json.dumps(r['selected']),json.dumps(r['selected']) if r['selected'] is not None else None,r['dryRun'],r['held'],json.dumps(r['selected']) if r['selected'] is not None else None))] for r in rows]))"],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(rows.map(row=>row.expected));
 for(const row of rows){const actions:string[]=[];await runIdleCacheCollectionV1(row.dryRun,{collectDependencies:async()=>{actions.push("dependencies:collect")},retire:async()=>{actions.push("retire")},reclaimImages:async(plan,selected)=>{const images=selected??["rust","dependencies"];if(plan){for(const image of images)actions.push("plan:"+image);return;}const result=await compactOnIdleV1({partitions:images,minimumIntervalMilliseconds:0,maximumMilliseconds:1000,ports:{now:()=>1,due:()=>true,lastAt:()=>undefined,stamp:()=>{},reclaim:async image=>row.held&&image==="rust"?{outcome:"skipped",reason:"lease-timeout"}:{outcome:"reclaimed",beforeBytes:2,afterBytes:1}}});for(const image of result)actions.push((image.result==="busy"?"busy:":"reclaim:")+image.partition)}},row.selected??undefined);expect(actions).toEqual(row.expected);}
});
