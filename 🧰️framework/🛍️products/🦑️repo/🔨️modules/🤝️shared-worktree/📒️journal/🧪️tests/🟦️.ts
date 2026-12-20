import {afterAll,describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {appendFileSync,chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {storeBlobV1 as storeReadOnlyBlobV1,largeBlobBytesV1 as readOnlyThresholdV1} from "../🟦️.ts";
import {SEGMENT_POLICY_V1,expiredHorizonV1,expiredTombstoneV1,repairBlobV1,tombstoneLifetimeMillisecondsV1} from "../🟦️.ts";
import {appendEventsV1,blobPathV1,reclaimStagingV1,readEventSpansV1,streamMembersV1,foldEventsV1,formatHlcV1,listOriginsV1,mergeClockV1,parseHlcV1,readEventsV1,quarantineCorruptLineV1,loadKeptCorruptLinesV1,salvageCorruptLineV1,lineStartV1,readHeadV1,readNewestSnapshotV1,replaceOriginFileV1,requireEventV1,requireOriginIdV1,storePathsV1,tickClockV1,winsV1,writeBlobV1,writeSnapshotV1,type FleetEventV1,type FleetManifestEntryV1} from "../🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

type Clock={ms:number;counter:number};
const cases=fixture as unknown as {
 tick:{id:string;last:Clock;wallMs:number;expect:Clock|null}[];
 merge:{id:string;last:Clock;received:string;wallMs:number;expect:Clock|null}[];
 format:{id:string;clock:Clock;originId:string;hlc:string}[];
 parse:{id:string;hlc:string;expect:{ms:number;counter:number;originId:string}|null}[];
 wins:{id:string;candidate:string;current:string|null;expect:boolean}[];
 origins:{valid:string[];invalid:string[]};
 valid:{id:string;value:FleetEventV1}[];
 invalid:{id:string;value:unknown}[];
 fold:{id:string;initial:Record<string,FleetManifestEntryV1>;events:FleetEventV1[];manifest:Record<string,FleetManifestEntryV1>;winners:number[]}[];
};
const roots:string[]=[];
const temporary=():string=>{const root=mkdtempSync(join(tmpdir(),"journal-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const put=(origin:string,ms:number,counter:number,path:string,content="x"):FleetEventV1=>({version:1,hlc:formatHlcV1({ms,counter},origin),operation:"put",path,sha256:sha(content),bytes:content.length,executable:false,base:null});
const link=(origin:string,ms:number,counter:number,path:string,target:string):FleetEventV1=>({version:1,hlc:formatHlcV1({ms,counter},origin),operation:"link",path,target,base:null});
const attempt=(run:()=>unknown):unknown=>{try{return run();}catch{return null;}};
const walk=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?walk(join(directory,entry.name)):[join(directory,entry.name)]);

describe("journal fixture vectors",()=>{
 for(const row of cases.tick)test(`tick ${row.id}`,()=>expect(attempt(()=>tickClockV1(row.last,row.wallMs))).toEqual(row.expect));
 for(const row of cases.merge)test(`merge ${row.id}`,()=>expect(attempt(()=>mergeClockV1(row.last,row.received,row.wallMs))).toEqual(row.expect));
 for(const row of cases.format)test(`format ${row.id}`,()=>{
  expect(formatHlcV1(row.clock,row.originId)).toBe(row.hlc);
  expect(parseHlcV1(row.hlc)).toEqual({...row.clock,originId:row.originId});
 });
 for(const row of cases.parse)test(`parse ${row.id}`,()=>expect(attempt(()=>parseHlcV1(row.hlc))).toEqual(row.expect));
 for(const row of cases.wins)test(`wins ${row.id}`,()=>expect(winsV1(row.candidate,row.current??undefined)).toBe(row.expect));
 for(const origin of cases.origins.valid)test(`origin ${origin} is valid`,()=>expect(requireOriginIdV1(origin)).toBe(origin));
 for(const origin of cases.origins.invalid)test(`origin ${JSON.stringify(origin)} is refused`,()=>expect(()=>requireOriginIdV1(origin)).toThrow());
 for(const row of cases.valid)test(`event ${row.id} is admitted`,()=>expect(requireEventV1(row.value)).toEqual(row.value));
 for(const row of cases.invalid)test(`event ${row.id} is refused`,()=>expect(()=>requireEventV1(row.value)).toThrow());
 for(const row of cases.fold)test(`fold ${row.id}`,()=>{
  const manifest=new Map<string,FleetManifestEntryV1>(Object.entries(row.initial)),won=foldEventsV1(manifest,row.events);
  expect(Object.fromEntries(manifest)).toEqual(row.manifest);
  expect(won).toEqual(row.winners.map(index=>row.events[index]!));
 });
 test("fold is independent of the arrival order",()=>{
  for(const row of cases.fold){
   const forward=new Map<string,FleetManifestEntryV1>(Object.entries(row.initial)),backward=new Map<string,FleetManifestEntryV1>(Object.entries(row.initial));
   foldEventsV1(forward,row.events);foldEventsV1(backward,[...row.events].reverse());
   expect(Object.fromEntries(backward)).toEqual(Object.fromEntries(forward));
  }
 });
 test("fixture events and entries satisfy the closed schema",()=>{
  for(const row of cases.fold){
   for(const entry of Object.values(row.manifest))expect(validateJsonSchemaSubset({$ref:"#/definitions/ManifestEntry"},entry,schema)).toEqual([]);
  }
 });
 test("the python oracle agrees",()=>{
  const result=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
  expect(result.stderr+result.stdout).toContain("ok");
  expect(result.status).toBe(0);
 });
});

describe("journal store",()=>{
 test("a missing store reads as empty",async()=>{
  const root=join(temporary(),"absent");
  expect(await readHeadV1(root,"alpha")).toBeUndefined();
  expect(await listOriginsV1(root)).toEqual([]);
  expect(await readEventsV1(root,"alpha",undefined)).toEqual({events:[],cursor:{segment:0,bytes:0}});
  expect(await readNewestSnapshotV1(root)).toBeUndefined();
 });

 test("store paths and blob paths are fixed",()=>{
  const paths=storePathsV1("/s"),hash=sha("x");
  expect(paths).toEqual({root:join("/s","v1"),origins:join("/s","v1","origins"),blobs:join("/s","v1","blobs"),tmp:join("/s","v1","tmp"),snapshots:join("/s","v1","snapshots"),heads:join("/s","v1","heads")});
  expect(blobPathV1("/s",hash)).toBe(join(paths.blobs,hash.slice(0,2),hash));
  expect(()=>blobPathV1("/s","ABC")).toThrow();
 });

 test("blobs are written once and verified",async()=>{
  const root=temporary(),source=join(root,"source.txt");
  writeFileSync(source,"hello");
  const hash=sha("hello"),store=join(root,"store");
  expect(await writeBlobV1(store,"alpha",hash,source)).toBe(true);
  expect(await writeBlobV1(store,"beta",hash,source)).toBe(false);
  expect(readFileSync(blobPathV1(store,hash),"utf8")).toBe("hello");
  expect(readdirSync(storePathsV1(store).tmp)).toEqual([]);
  await expect(writeBlobV1(store,"alpha",sha("other"),source)).rejects.toThrow();
  expect(readdirSync(storePathsV1(store).tmp)).toEqual([]);
 });

 test("a read-only source still publishes",async()=>{
  const root=temporary(),source=join(root,"readonly.txt");
  writeFileSync(source,"pack");
  chmodSync(source,0o444);
  const hash=sha("pack"),store=join(root,"store");
  expect(await writeBlobV1(store,"alpha",hash,source)).toBe(true);
  expect(readFileSync(blobPathV1(store,hash),"utf8")).toBe("pack");
  expect(statSync(source).mode&0o777).toBe(0o444);
  if(process.platform!=="win32")expect(statSync(blobPathV1(store,hash)).mode&0o777).toBe(0o644);
 });

 test("append and read round trip with cursor resume",async()=>{
  const store=join(temporary(),"store"),first=[put("alpha",1788000000000,0,"a.txt"),put("alpha",1788000000000,1,"b.txt","y")];
  const head=await appendEventsV1(store,"alpha",first);
  expect(head).toEqual({version:1,segment:0,bytes:head.bytes,events:2,hlc:first[1]!.hlc});
  expect(head.bytes).toBe(readFileSync(join(storePathsV1(store).origins,"alpha","segments","000000000000.jsonl")).length);
  expect(await readHeadV1(store,"alpha")).toEqual(head);
  const all=await readEventsV1(store,"alpha",undefined);
  expect(all.events).toEqual(first);
  expect(all.cursor).toEqual({segment:0,bytes:head.bytes});
  expect((await readEventsV1(store,"alpha",all.cursor)).events).toEqual([]);
  const second=[link("alpha",1788000000001,0,"l","a.txt")],next=await appendEventsV1(store,"alpha",second);
  expect(next.events).toBe(3);
  const resumed=await readEventsV1(store,"alpha",all.cursor);
  expect(resumed.events).toEqual(second);
  expect(resumed.cursor).toEqual({segment:0,bytes:next.bytes});
  expect(await listOriginsV1(store)).toEqual(["alpha"]);
 });

 test("append refuses invalid events and foreign origins",async()=>{
  const store=join(temporary(),"store");
  await expect(appendEventsV1(store,"alpha",[put("beta",1788000000000,0,"a.txt")])).rejects.toThrow();
  await expect(appendEventsV1(store,"alpha",[{...put("alpha",1788000000000,0,"a.txt"),path:"../a"}])).rejects.toThrow();
  await expect(appendEventsV1(store,"alpha",[])).rejects.toThrow();
  await expect(appendEventsV1(store,"Alpha",[])).rejects.toThrow();
  expect(await readHeadV1(store,"alpha")).toBeUndefined();
 });

 test("segments seal at 4096 events and reads cross segments from any cursor",async()=>{
  const store=join(temporary(),"store"),events=Array.from({length:4100},(_,index)=>put("alpha",1788000000000,index,`f/${index}.txt`));
  const head=await appendEventsV1(store,"alpha",events);
  expect(head.segment).toBe(1);
  expect(head.events).toBe(4);
  const directory=join(storePathsV1(store).origins,"alpha","segments");
  expect(readdirSync(directory).sort()).toEqual(["000000000000.jsonl","000000000001.jsonl"]);
  expect(readFileSync(join(directory,"000000000000.jsonl"),"utf8").split("\n").length-1).toBe(4096);
  const all=await readEventsV1(store,"alpha",undefined);
  expect(all.events).toEqual(events);
  expect(all.cursor).toEqual({segment:1,bytes:head.bytes});
  const middle=await readEventsV1(store,"alpha",{segment:0,bytes:0});
  expect(middle.events.length).toBe(4100);
  const tail=await readEventsV1(store,"alpha",{segment:1,bytes:0});
  expect(tail.events).toEqual(events.slice(4096));
  const more=[put("alpha",1788000000001,0,"later.txt")];
  await appendEventsV1(store,"alpha",more);
  expect((await readEventsV1(store,"alpha",all.cursor)).events).toEqual(more);
  const old=await readEventsV1(store,"alpha",{segment:0,bytes:readFileSync(join(directory,"000000000000.jsonl")).length});
  expect(old.events.length).toBe(5);
 });

 test("a multi-segment append validates before writing and exposes only its committed head",async()=>{
  const store=join(temporary(),"store"),ms=1788000000000,first=[put("alpha",ms,0,"first.txt")],paths=storePathsV1(store);
  const prior=await appendEventsV1(store,"alpha",first),cursor={segment:prior.segment,bytes:prior.bytes};
  const directory=join(paths.origins,"alpha","segments"),segments=[0,1,2].map(index=>join(directory,`00000000000${index}.jsonl`));
  const original=readFileSync(segments[0]!),flat=readdirSync(paths.heads);
  let encoded=0;
  const events=Array.from({length:9000},(_,index)=>{
   const event=put("alpha",ms,index+1,`f/${index}.txt`);
   return Object.defineProperty(event,"toJSON",{value:()=>{encoded++;return event;}});
  });
  await expect(appendEventsV1(store,"alpha",[...events,{...events[0]!,path:"../invalid"}])).rejects.toThrow();
  await expect(appendEventsV1(store,"alpha",[...events,put("beta",ms,0,"foreign.txt")])).rejects.toThrow();
  expect(readFileSync(segments[0]!)).toEqual(original);
  expect(existsSync(segments[1]!)).toBe(false);
  encoded=0;

  mkdirSync(segments[2]!);
  await expect(appendEventsV1(store,"alpha",events)).rejects.toThrow();
  expect(statSync(segments[0]!).size).toBeGreaterThan(prior.bytes);
  expect(statSync(segments[1]!).size).toBeGreaterThan(0);
  expect(encoded).toBeLessThan(events.length);
  expect(await readHeadV1(store,"alpha")).toEqual(prior);
  expect(readdirSync(paths.heads)).toEqual(flat);
  expect(await readEventsV1(store,"alpha",undefined)).toEqual({events:first,cursor});
  expect(await readEventsV1(store,"alpha",cursor)).toEqual({events:[],cursor});

  rmSync(segments[2]!,{recursive:true});
  const retry=events.slice(0,8192).map(event=>({...event,path:`retry/${event.path}`}));
  const head=await appendEventsV1(store,"alpha",retry);
  expect(head).toEqual({version:1,segment:2,bytes:statSync(segments[2]!).size,events:1,hlc:retry.at(-1)!.hlc});
  expect(await readEventsV1(store,"alpha",cursor)).toEqual({events:retry,cursor:{segment:2,bytes:head.bytes}});
  const python=spawnSync(requireTestToolV1("python"),["-c",`import json, sys
for path in sys.argv[1:]:
 with open(path, encoding="utf-8") as segment:
  for line in segment:
   event = json.loads(line)
   print(event["hlc"], event["path"])`,...segments],{encoding:"utf8"});
  expect(python.status,python.stderr).toBe(0);
  expect(python.stdout.replace(/\r\n/gu,"\n")).toBe([...first,...retry].map(event=>`${event.hlc} ${event.path}\n`).join(""));
 });

 test("segments seal after 4 MiB",async()=>{
  const store=join(temporary(),"store"),target="t".repeat(4000),events=Array.from({length:1100},(_,index)=>link("alpha",1788000000000,index,`l${index}`,target));
  const head=await appendEventsV1(store,"alpha",events);
  expect(head.segment).toBe(1);
  const first=statSync(join(storePathsV1(store).origins,"alpha","segments","000000000000.jsonl")).size;
  expect(first).toBeGreaterThan(3*1024*1024);
  expect(first).toBeLessThanOrEqual(4*1024*1024+8192);
  expect((await readEventsV1(store,"alpha",undefined)).events.length).toBe(1100);
 });

 test("bytes beyond head.bytes are ignored and overwritten",async()=>{
  const store=join(temporary(),"store"),first=[put("alpha",1788000000000,0,"a.txt")],directory=join(storePathsV1(store).origins,"alpha","segments"),file=join(directory,"000000000000.jsonl");
  const head=await appendEventsV1(store,"alpha",first);
  appendFileSync(file,`${JSON.stringify(put("alpha",1788000000000,1,"unpublished.txt"))}\n{"version":1,"hl`);
  const seen=await readEventsV1(store,"alpha",undefined);
  expect(seen.events).toEqual(first);
  expect(seen.cursor).toEqual({segment:0,bytes:head.bytes});
  const second=[put("alpha",1788000000001,0,"b.txt")],next=await appendEventsV1(store,"alpha",second);
  expect(readFileSync(file,"utf8")).toBe([...first,...second].map(event=>`${JSON.stringify(event)}\n`).join(""));
  expect((await readEventsV1(store,"alpha",seen.cursor)).events).toEqual(second);
  expect(next.events).toBe(2);
 });

 test("a torn line inside the published bytes is a complete-line boundary",async()=>{
  const store=join(temporary(),"store"),events=[put("alpha",1788000000000,0,"a.txt"),put("alpha",1788000000000,1,"b.txt")];
  const head=await appendEventsV1(store,"alpha",events);
  const file=join(storePathsV1(store).origins,"alpha","segments","000000000000.jsonl");
  const full=readFileSync(file);
  writeFileSync(file,full.subarray(0,full.length-5));
  writeFileSync(join(storePathsV1(store).origins,"alpha","head.json"),JSON.stringify(head));
  const seen=await readEventsV1(store,"alpha",undefined);
  expect(seen.events).toEqual([events[0]!]);
  expect(seen.cursor.bytes).toBe(`${JSON.stringify(events[0])}\n`.length);
 });

 test("a corrupt published line is reported",async()=>{
  const store=join(temporary(),"store");
  await appendEventsV1(store,"alpha",[put("alpha",1788000000000,0,"a.txt")]);
  const origin=join(storePathsV1(store).origins,"alpha"),file=join(origin,"segments","000000000000.jsonl"),text="not json\n";
  writeFileSync(file,text);
  writeFileSync(join(origin,"head.json"),JSON.stringify({version:1,segment:0,bytes:text.length,events:1,hlc:formatHlcV1({ms:1788000000000,counter:0},"alpha")}));
  await expect(readEventsV1(store,"alpha",undefined)).rejects.toThrow();
 });

 test("two origins interleave into one deterministic state",async()=>{
  const store=join(temporary(),"store"),ms=1788000000000;
  await appendEventsV1(store,"alpha",[put("alpha",ms,0,"shared.txt","from alpha"),put("alpha",ms+5,0,"only-alpha.txt")]);
  await appendEventsV1(store,"beta",[put("beta",ms,0,"shared.txt","from beta")]);
  await appendEventsV1(store,"alpha",[put("alpha",ms+10,0,"shared.txt","alpha again")]);
  await appendEventsV1(store,"beta",[put("beta",ms+10,0,"shared.txt","beta again")]);
  expect(await listOriginsV1(store)).toEqual(["alpha","beta"]);
  const gathered:FleetEventV1[]=[];
  for(const origin of await listOriginsV1(store))gathered.push(...(await readEventsV1(store,origin,undefined)).events);
  const forward=new Map<string,FleetManifestEntryV1>(),backward=new Map<string,FleetManifestEntryV1>();
  foldEventsV1(forward,gathered);foldEventsV1(backward,[...gathered].reverse());
  expect(Object.fromEntries(backward)).toEqual(Object.fromEntries(forward));
  expect(forward.get("shared.txt")?.sha256).toBe(sha("beta again"));
  expect(forward.get("shared.txt")?.hlc).toBe(formatHlcV1({ms:ms+10,counter:0},"beta"));
  expect(forward.get("only-alpha.txt")?.operation).toBe("put");
 });

 test("snapshots round trip and the newest across origins wins",async()=>{
  const store=join(temporary(),"store"),manifest=new Map<string,FleetManifestEntryV1>();
  foldEventsV1(manifest,[put("alpha",1788000000000,0,"a.txt"),link("alpha",1788000000001,0,"l","a.txt"),{version:1,hlc:formatHlcV1({ms:1788000000002,counter:0},"alpha"),operation:"delete",path:"gone.txt",base:null},put("alpha",1788000000003,0,"é/ü.txt")]);
  const cursors={alpha:{segment:0,bytes:10},beta:{segment:2,bytes:0}};
  const older=formatHlcV1({ms:1788000000100,counter:0},"alpha"),newer=formatHlcV1({ms:1788000000100,counter:1},"beta");
  const file=await writeSnapshotV1(store,"alpha",older,manifest,cursors);
  expect(file).toBe(join(storePathsV1(store).snapshots,"alpha",`${older}.json`));
  const one=await readNewestSnapshotV1(store);
  expect(one?.hlc).toBe(older);
  expect(Object.fromEntries(one!.manifest)).toEqual(Object.fromEntries(manifest));
  expect(one?.cursors).toEqual(cursors);
  const smaller=new Map(manifest);smaller.delete("a.txt");
  await writeSnapshotV1(store,"beta",newer,smaller,{});
  const two=await readNewestSnapshotV1(store);
  expect(two?.hlc).toBe(newer);
  expect(two?.manifest.has("a.txt")).toBe(false);
  expect(two?.cursors).toEqual({});
  const origin=join(storePathsV1(store).snapshots,"beta");
  writeFileSync(join(origin,`${formatHlcV1({ms:1788000000200,counter:0},"beta")}.json`),"{broken");
  expect((await readNewestSnapshotV1(store))?.hlc).toBe(newer);
 });

 test("a big document streams member by member across chunk boundaries and any formatting",async()=>{
  const root=temporary(),file=join(root,"big.json"),hostile=(index:number):string=>`dir/${"é🧬️".repeat(index%7)}f${index}"\\{[,}]`;
  const members=Object.fromEntries(Array.from({length:3000},(_,index)=>[hostile(index),{hlc:formatHlcV1({ms:1788000000000+index,counter:0},"alpha"),operation:"link",target:`a,b}{${index}\\"]`}]));
  const document={version:1,hlc:"h",manifest:members,cursors:{alpha:{segment:1,bytes:2}},empty:{}};
  for(const text of [JSON.stringify(document),JSON.stringify(document,null,2),JSON.stringify(document,null,"\t").replace(/\n/gu,"\r\n")]){
   writeFileSync(file,text);
   for(const chunk of [7,4096,1<<20]){
    const seen:Record<string,unknown>={},top:Record<string,unknown>={},opened:string[]=[];
    await streamMembersV1(file,new Set(["manifest","empty"]),(outer,inner,piece)=>{if(inner===undefined)top[outer]=JSON.parse(piece);else seen[inner]=JSON.parse(piece);},outer=>opened.push(outer),chunk);
    expect(seen).toEqual(members);
    expect(top).toEqual({version:1,hlc:"h",cursors:{alpha:{segment:1,bytes:2}}});
    expect(opened).toEqual(["manifest","empty"]);
   }
  }
  for(const broken of ["[1]","{","{\"a\" 1}","{\"a\":1} x","{\"a\":{\"b\":1}","",'{"a":1,}x'])
   {writeFileSync(file,broken);await expect(streamMembersV1(file,new Set(["a"]),()=>{})).rejects.toThrow("Closed JSON object required");}
 });

 test("a long journal is read one segment at a time and the cursors chain without gaps",async()=>{
  const store=join(temporary(),"store"),events=Array.from({length:9000},(_,index)=>put("alpha",1788000000000+index,0,`f/${index}.txt`));
  await appendEventsV1(store,"alpha",events);
  const head=(await readHeadV1(store,"alpha"))!;
  expect(head.segment).toBeGreaterThanOrEqual(2);
  const seen:FleetEventV1[]=[];
  let cursor:{segment:number;bytes:number}|undefined,calls=0;
  for(;;){
   const read=await readEventSpansV1(store,"alpha",cursor,1);
   seen.push(...read.events);calls++;
   if(cursor!==undefined&&read.cursor.segment===cursor.segment&&read.cursor.bytes===cursor.bytes)break;
   cursor=read.cursor;
  }
  expect(seen.map(event=>event.path)).toEqual(events.map(event=>event.path));
  expect(cursor).toEqual({segment:head.segment,bytes:head.bytes});
  expect(calls).toBeGreaterThanOrEqual(head.segment+1);
 });

 test("every file name in a store is ASCII",async()=>{
  const root=temporary(),store=join(root,"store"),source=join(root,"é-🧬️.txt");
  writeFileSync(source,"z");
  await writeBlobV1(store,"alpha",sha("z"),source);
  await appendEventsV1(store,"alpha",[put("alpha",1788000000000,0,"🧬️/é.txt","z")]);
  await writeSnapshotV1(store,"alpha",formatHlcV1({ms:1788000000001,counter:0},"alpha"),new Map(),{});
  const names=walk(store).map(file=>file.slice(store.length+1));
  expect(names.length).toBeGreaterThanOrEqual(4);
  for(const name of names)expect(/^[\x20-\x7e]+$/u.test(name)).toBe(true);
 });
 test("a store root that was seen is never rebuilt as a local directory after the share vanished",async()=>{
  const root=temporary(),store=join(root,"store"),source=join(root,"a.txt");
  writeFileSync(source,"z");
  await writeBlobV1(store,"alpha",sha("z"),source);
  renameSync(join(store,"v1"),join(store,"away"));
  await expect(writeBlobV1(store,"alpha",sha("z"),source)).rejects.toThrow();
  await expect(appendEventsV1(store,"alpha",[put("alpha",1788000000000,0,"a.txt","z")])).rejects.toThrow();
  await expect(writeSnapshotV1(store,"alpha",formatHlcV1({ms:1788000000001,counter:0},"alpha"),new Map(),{})).rejects.toThrow();
  expect(existsSync(join(store,"v1"))).toBe(false);
  renameSync(join(store,"away"),join(store,"v1"));
  await appendEventsV1(store,"alpha",[put("alpha",1788000000000,0,"a.txt","z")]);
  expect((await readHeadV1(store,"alpha"))?.events).toBe(1);
 });
 test("a cached origin list notices a new origin directory at once and a removed one",async()=>{
  const root=temporary(),store=join(root,"store"),source=join(root,"a.txt");
  writeFileSync(source,"z");
  await writeBlobV1(store,"alpha",sha("z"),source);
  await appendEventsV1(store,"alpha",[put("alpha",1788000000000,0,"a.txt","z")]);
  expect(await listOriginsV1(store)).toEqual(["alpha"]);
  expect(await listOriginsV1(store)).toEqual(["alpha"]);
  await appendEventsV1(store,"beta",[put("beta",1788000000001,0,"b.txt","z")]);
  expect(await listOriginsV1(store)).toEqual(["alpha","beta"]);
  rmSync(join(store,"v1","origins","beta"),{recursive:true});
  expect(await listOriginsV1(store)).toEqual(["alpha"]);
 });
});

describe("staging files that a killed process left in the store",()=>{
 const hex="0123456789abcdef";
 test("the own origin's leftovers of dead processes and old names go at once, those of a live process, of other origins and of the relay stay",async()=>{
  const store=temporary(),{tmp}=storePathsV1(store),child=spawnSync(process.execPath,["--version"]),dead=child.pid!;
  mkdirSync(tmp,{recursive:true});
  const files=[`a-${dead}-1-${hex}`,`a-${dead}-2-${hex}`,`a-${process.pid}-${ownProcessIdentityV1().startMs}-${hex}`,`b-${dead}-1-${hex}`,`relay-${hex}`,`a-bootstrap-${hex}`];
  for(const name of files)writeFileSync(join(tmp,name),"half");
  expect(await reclaimStagingV1(store,{originId:"a"})).toEqual({files:2,bytes:8});
  expect(readdirSync(tmp).sort()).toEqual(files.slice(2).sort());
 });
 test("by age every file goes whose newest timestamp is older than the limit, except placeholders of the NFS client, and a store without tmp stays untouched",async()=>{
  const store=temporary(),{tmp}=storePathsV1(store);
  expect(await reclaimStagingV1(store,{olderThanMilliseconds:1})).toEqual({files:0,bytes:0});expect(existsSync(tmp)).toBe(false);
  mkdirSync(tmp,{recursive:true});
  for(const name of [`relay-${hex}`,`c-1-${hex}`,".nfs00ff"])writeFileSync(join(tmp,name),"half");
  expect(await reclaimStagingV1(store,{olderThanMilliseconds:3_600_000,now:Date.now()+1000})).toEqual({files:0,bytes:0});
  expect(await reclaimStagingV1(store,{olderThanMilliseconds:3_600_000,now:Date.now()+2*3_600_000})).toEqual({files:2,bytes:8});
  expect(readdirSync(tmp)).toEqual([".nfs00ff"]);
 });
});

test("staging reclamation preserves displaced origin files",async()=>{
 const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures/🛡️displaced-staging.json"),"utf8")) as {files:string[];kept:string[];removed:number};
 const {minimatch}=require("minimatch") as typeof import("minimatch");
 expect(fixture.files.filter(name=>minimatch(name,"{.nfs*,*-displaced,*.displaced}",{dot:true})).sort()).toEqual(fixture.kept);
 const store=temporary(),{tmp}=storePathsV1(store);mkdirSync(tmp,{recursive:true});
 for(const name of fixture.files)writeFileSync(join(tmp,name),"x");
 expect(await reclaimStagingV1(store,{olderThanMilliseconds:1,now:Date.now()+3_600_000})).toEqual({files:fixture.removed,bytes:fixture.removed});
 expect(readdirSync(tmp).sort()).toEqual(fixture.kept);
});

describe("blob repair and tombstone lifetime",()=>{
 test("a blob that does not hash to its name is replaced from a source with the right bytes, an intact blob is left alone and a wrong source writes nothing",async()=>{
  const store=join(temporary(),"store"),source=join(temporary(),"source.txt");
  writeFileSync(source,"right bytes");
  const name=sha("right bytes"),target=blobPathV1(store,name);
  expect(await writeBlobV1(store,"alpha",name,source)).toBe(true);
  expect(await repairBlobV1(store,"alpha",name,source)).toBe("intact");
  writeFileSync(target,"rotten bytes");
  expect(await repairBlobV1(store,"alpha",name,source)).toBe("repaired");
  expect(readFileSync(target,"utf8")).toBe("right bytes");
  rmSync(target);
  expect(await repairBlobV1(store,"alpha",name,source)).toBe("repaired");
  expect(readFileSync(target,"utf8")).toBe("right bytes");
  writeFileSync(target,"rotten again");
  const wrong=join(temporary(),"wrong.txt");writeFileSync(wrong,"other bytes");
  expect(await repairBlobV1(store,"alpha",name,wrong)).toBe("unstable");
  expect(readFileSync(target,"utf8")).toBe("rotten again");
  expect(readdirSync(storePathsV1(store).tmp)).toEqual([]);
 });

 test("a snapshot leaves out the deletes older than the lifetime and keeps younger deletes and every live entry",async()=>{
  const store=join(temporary(),"store"),day=86_400_000,now=1_790_000_000_000,manifest=new Map<string,FleetManifestEntryV1>();
  const remove=(age:number):FleetManifestEntryV1=>({hlc:formatHlcV1({ms:now-age,counter:0},"alpha"),operation:"delete"});
  manifest.set("old-gone.txt",remove(100*day));
  manifest.set("recent-gone.txt",remove(10*day));
  foldEventsV1(manifest,[put("alpha",now-200*day,0,"old-live.txt"),put("alpha",now-day,0,"new-live.txt")]);
  const at=formatHlcV1({ms:now,counter:0},"alpha");
  expect(expiredTombstoneV1(manifest.get("old-gone.txt")!,at)).toBe(true);
  expect(expiredTombstoneV1(manifest.get("recent-gone.txt")!,at)).toBe(false);
  expect(expiredTombstoneV1(manifest.get("old-live.txt")!,at)).toBe(false);
  expect(tombstoneLifetimeMillisecondsV1).toBe(90*day);
  expect(expiredHorizonV1(manifest.get("old-live.txt")!.hlc,at)).toBe(true);
  expect(expiredHorizonV1(manifest.get("new-live.txt")!.hlc,at)).toBe(false);
  await writeSnapshotV1(store,"alpha",at,manifest,{});
  const read=await readNewestSnapshotV1(store);
  expect([...read!.manifest.keys()].sort()).toEqual(["new-live.txt","old-live.txt","recent-gone.txt"]);
 });
});

test("a read-only file above the clone threshold is published: the clone is made writable for the copy pass and the blob is stored with its sha256 (a 4 GiB git pack was refused with EACCES six times a second)",async()=>{
 const root=mkdtempSync(join(tmpdir(),"journal-readonly-"));
 try{
  const store=join(root,"store"),source=join(root,"big.pack");
  mkdirSync(join(store,"v1","tmp"),{recursive:true});mkdirSync(join(store,"v1","blobs"),{recursive:true});
  writeFileSync(source,"pack");
  const size=readOnlyThresholdV1+4096,handle=await import("node:fs/promises").then(module=>module.open(source,"r+"));await handle.truncate(size);await handle.close();
  chmodSync(source,0o444);
  const stored=await storeReadOnlyBlobV1(store,"g1-server",source,{});
  expect(stored.stable).toBe(true);expect(stored.bytes).toBe(size);
  const hash=createHash("sha256");hash.update("pack");hash.update(Buffer.alloc(size-4));
  expect(stored.sha256).toBe(hash.digest("hex"));
  expect(existsSync(blobPathV1(store,stored.sha256))).toBe(true);
 }finally{chmodSync(join(root,"big.pack"),0o644);rmSync(root,{recursive:true,force:true});}
});

test("an origin file that refuses to be replaced in place (read-only on Windows, a stale NFS node) is moved aside, replaced and leaves nothing behind in tmp",async()=>{
 const store=temporary(),directory=join(storePathsV1(store).origins,"g1-m05");
 await replaceOriginFileV1(store,"g1-m05","attest.json",JSON.stringify({wallMs:1}));
 chmodSync(join(directory,"attest.json"),0o444);
 await replaceOriginFileV1(store,"g1-m05","attest.json",JSON.stringify({wallMs:2}));
 expect(JSON.parse(readFileSync(join(directory,"attest.json"),"utf8"))).toEqual({wallMs:2});
 expect(readdirSync(storePathsV1(store).tmp)).toEqual([]);
});

const faults=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🚧️faults.json"),"utf8")) as {stalledEvent:{line:string;hlc:string;bytes:number};unreadableLine:string};

test("the event where a replica stalled is closed and valid, a shape this code does not know holds its origin as upgrade needed, a truncated line is corrupt",async()=>{
 expect(requireEventV1(JSON.parse(faults.stalledEvent.line)).hlc).toBe(faults.stalledEvent.hlc);
 const root=temporary(),segments=join(root,"v1","origins","b","segments");
 mkdirSync(segments,{recursive:true});
 const good=faults.stalledEvent.line.replace("g1-server","b"),shapes=[`{"version":2,"x":1}`,`{"version":1,"hlc":"1-000000-b","operation":"rename"}`];
 for(const line of shapes){
  const text=`${good}\n${line}\n`;
  writeFileSync(join(segments,"000000000000.jsonl"),text);
  writeFileSync(join(root,"v1","origins","b","head.json"),JSON.stringify({version:1,segment:0,bytes:Buffer.byteLength(text),events:2,hlc:"1796807499126-000000-b"}));
  await expect(readEventSpansV1(root,"b",undefined)).rejects.toThrow(/unsupported event version/u);
 }
 const text=`${faults.unreadableLine}\n`;
 writeFileSync(join(segments,"000000000000.jsonl"),text);
 writeFileSync(join(root,"v1","origins","b","head.json"),JSON.stringify({version:1,segment:0,bytes:Buffer.byteLength(text),events:1,hlc:"1796807499126-000000-b"}));
 await expect(readEventSpansV1(root,"b",undefined)).rejects.toThrow(/is corrupt at byte 0/u);
});

describe("quarantine of a corrupt line",()=>{
 const torn='{"version":1,"hlc":"1796807001540-000000-g1-m18","operation":"delete","path":"b.txt","base":"'+"a".repeat(64)+'"}';
 const event=(path:string):string=>JSON.stringify({version:1,hlc:"1796807001541-000000-g1-m18",operation:"delete",path,base:"a".repeat(64)});
 const segment=(root:string,text:string):void=>{const directory=join(root,"v1","origins","w","segments");mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"000000000001.jsonl"),text);};
 test("a torn append that a later append continued is kept aside and the cursor moves over it, the real event after it is read",async()=>{
  const root=temporary(),first=event("a.txt")+"\n",bad='{"ve'+torn+"\n",after=event("c.txt")+"\n";
  segment(root,first+bad+after);
  const failure=await readEventSpansV1(root,"w",{segment:1,bytes:0},undefined,{segment:1,bytes:(first+bad+after).length} as never).catch(error=>error as Error);
  expect(failure).toBeInstanceOf(Error);expect((failure as Error).message).toContain(`is corrupt at byte ${first.length}`);
  const result=await quarantineCorruptLineV1(root,"w",1,first.length,join(root,"kept","w.corrupt.jsonl"));
  expect(result.cursor).toEqual({segment:1,bytes:(first+bad).length});
  expect(result.sha256).toBe(createHash("sha256").update(bad.slice(0,-1)).digest("hex"));
  expect(readFileSync(join(root,"kept","w.corrupt.jsonl"),"utf8")).toBe(bad);
  const resumed=await readEventSpansV1(root,"w",result.cursor,undefined,{segment:1,bytes:(first+bad+after).length} as never);
  expect(resumed.events.map(item=>item.path)).toEqual(["c.txt"]);
 });
 test("the complete event glued behind the torn head is not lost: a read that meets the kept line skips it and returns that event, a prefix of it re-reads the line",async()=>{
  const root=temporary(),first=event("a.txt")+"\n",bad='{"ve'+torn+"\n",after=event("c.txt")+"\n",head={segment:1,bytes:(first+bad+after).length} as never;
  segment(root,first+bad+after);
  const result=await quarantineCorruptLineV1(root,"w",1,first.length,join(root,"kept","w.corrupt.jsonl"));
  const all=await readEventSpansV1(root,"w",{segment:1,bytes:0},undefined,head);
  expect(all.events.map(item=>item.path)).toEqual(["a.txt","b.txt","c.txt"]);
  expect(all.ends.map(end=>end.bytes)).toEqual([first.length,(first+bad).length,(first+bad+after).length]);
  const limited=await readEventSpansV1(root,"w",{segment:1,bytes:0},undefined,head,2);
  expect(limited.events.map(item=>item.path)).toEqual(["a.txt","b.txt"]);expect(limited.cursor).toEqual({segment:1,bytes:(first+bad).length});
  expect(result.sha256).toBe(createHash("sha256").update(bad.slice(0,-1)).digest("hex"));
 });
 test("a line appended to a kept file by hand takes effect in the running process without a reload call",async()=>{
  const root=temporary(),first=event("a.txt")+"\n",bad="l}\n",kept=join(root,"kept");
  segment(root,first+bad+event("c.txt")+"\n");
  const head={segment:1,bytes:(first+bad+event("c.txt")+"\n").length} as never;
  mkdirSync(kept,{recursive:true});writeFileSync(join(kept,"x.corrupt.jsonl"),"unrelated\n");
  await loadKeptCorruptLinesV1(kept);
  await expect(readEventSpansV1(root,"w",{segment:1,bytes:0},undefined,head)).rejects.toThrow("is corrupt");
  writeFileSync(join(kept,"x.corrupt.jsonl"),"unrelated\nl}\n");
  await new Promise(done=>setTimeout(done,1100));
  expect((await readEventSpansV1(root,"w",{segment:1,bytes:0},undefined,head)).events.map(item=>item.path)).toEqual(["a.txt","c.txt"]);
 });
 test("a second corrupt line of the same origin is appended to the kept file, and a fresh process registers the kept lines again",async()=>{
  const root=temporary(),first=event("a.txt")+"\n",bad='{"ve'+torn+"\n",more="}\n",kept=join(root,"kept","w.corrupt.jsonl");
  segment(root,first+bad+more+event("c.txt")+"\n");
  await quarantineCorruptLineV1(root,"w",1,first.length,kept);
  await quarantineCorruptLineV1(root,"w",1,(first+bad).length,kept);
  expect(readFileSync(kept,"utf8")).toBe(bad+more);
  expect(await loadKeptCorruptLinesV1(join(root,"kept"))).toBe(2);
  expect(salvageCorruptLineV1(bad)).toHaveLength(1);expect(salvageCorruptLineV1("}")).toEqual([]);
 });
 test("readable lines, a line without newline and a wrong offset are never skipped",async()=>{
  const root=temporary(),first=event("a.txt")+"\n";
  segment(root,first+'{"ve');
  await expect(quarantineCorruptLineV1(root,"w",1,0,join(root,"k"))).rejects.toThrow("readable event");
  await expect(quarantineCorruptLineV1(root,"w",1,first.length,join(root,"k"))).rejects.toThrow("no newline");
  await expect(quarantineCorruptLineV1(root,"w",1,3,join(root,"k"))).rejects.toThrow("no line starts");
 });
});

describe("an append never leaves a torn line",()=>{
 const put=(path:string,ms:number):FleetEventV1=>({version:1,hlc:`${ms}-000000-w`,operation:"delete",path,base:"a".repeat(64)} as FleetEventV1);
 test("a head that points into the middle of a line seals the segment at its last newline and goes on in the next one",async()=>{
  const root=temporary(),first=JSON.stringify(put("a.txt",1796807001540))+"\n",torn='{"ve';
  const directory=join(root,"v1","origins","w","segments");mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"000000000001.jsonl"),first+torn);
  writeFileSync(join(root,"v1","origins","w","head.json"),JSON.stringify({version:1,segment:1,bytes:first.length+torn.length,events:1,hlc:`1796807001540-000000-w`}));
  const repairs:unknown[]=[];
  const head=await appendEventsV1(root,"w",[put("b.txt",1796807001541)],repair=>repairs.push(repair));
  expect(repairs).toEqual([{segment:1,bytes:first.length,found:1}]);
  expect(head.segment).toBe(2);
  expect(readFileSync(join(directory,"000000000001.jsonl"),"utf8")).toBe(first);
  const read=await readEventsV1(root,"w",{segment:1,bytes:0});
  expect(read.events.map(item=>item.path)).toEqual(["a.txt","b.txt"]);
 });
 test("a clean head appends in place without a repair",async()=>{
  const root=temporary(),repairs:unknown[]=[];
  await appendEventsV1(root,"w",[put("a.txt",1796807001540)],repair=>repairs.push(repair));
  const head=await appendEventsV1(root,"w",[put("b.txt",1796807001541)],repair=>repairs.push(repair));
  expect(repairs).toEqual([]);expect(head.events).toBe(2);
 });
});

test("a cursor in the middle of a line moves to the start of that line and the whole line is read",async()=>{
 const root=temporary(),first=JSON.stringify({version:1,hlc:"1796807001540-000000-w",operation:"delete",path:"a.txt",base:"a".repeat(64)})+"\n",second=JSON.stringify({version:1,hlc:"1796807001541-000000-w",operation:"delete",path:"b.txt",base:"a".repeat(64)})+"\n";
 const directory=join(root,"v1","origins","w","segments");mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"000000000001.jsonl"),first+second);
 expect(await lineStartV1(root,"w",1,first.length+52)).toBe(first.length);
 expect(await lineStartV1(root,"w",1,first.length)).toBe(first.length);
 expect(await lineStartV1(root,"w",1,10)).toBe(0);
 const head={segment:1,bytes:(first+second).length} as never;
 await expect(readEventSpansV1(root,"w",{segment:1,bytes:first.length+52},undefined,head)).rejects.toThrow("is corrupt");
 const read=await readEventSpansV1(root,"w",{segment:1,bytes:first.length},undefined,head);
 expect(read.events.map(item=>item.path)).toEqual(["b.txt"]);
});

test("the segment policy bound into the code equals the schema, so the module never reads the schema while it loads",()=>{
 expect<unknown>(SEGMENT_POLICY_V1).toEqual(schema.definitions.SegmentPolicy.const);
});
