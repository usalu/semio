/** 🧩️ Contract: a periodic partial publication appends only the owners new since the last one as a small segment, a later read seeds every owner of all segments, and a complete memo compacts the segments away.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./incremental.json";
import priority from "./priority.json";
import segmentSchema from "../🧬️schema/🔣️.json" with { type: "json" };
import Ajv from "ajv";
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createPartialSegmentWriterV1,seedPartialSegmentsV1} from "../🟦️.ts";
const format="f".repeat(64),scope="a".repeat(64),row=(path:string,version:number)=>({kind:"file",path,fact:{version}});
const entry=(name:string,version:number)=>({suffix:name+"\0[[],[]]",facts:{closure:name},rows:[row("/w/"+name+"/project.json",version)]});
test("each append writes only the new owners, a seed reads all segments, compaction removes them",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segments-"));
 try{
  const writer=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20});
  expect(await writer.append([])).toEqual({fresh:0,owners:0,published:undefined});
  const first=await writer.append([entry("a",1),entry("b",2)]);
  expect(first).toEqual({fresh:2,owners:2,published:true});
  const second=await writer.append([entry("a",1),entry("b",2),entry("c",3)]);
  expect(second).toEqual({fresh:1,owners:3,published:true});
  expect(await writer.append([entry("a",1),entry("c",3)])).toEqual({fresh:0,owners:3,published:undefined});
  const files=readdirSync(directory).filter(name=>name.includes(".partial.")).sort();
  expect(files).toEqual([scope+".partial.000000.json",scope+".partial.000001.json"]);
  const suffixesOf=(file:string)=>JSON.parse(readFileSync(join(directory,file),"utf8")).owners.map((owner:{suffix:string})=>owner.suffix).sort();
  expect(suffixesOf(files[0]!)).toEqual(["a\0[[],[]]","b\0[[],[]]"]);
  expect(suffixesOf(files[1]!)).toEqual(["c\0[[],[]]"]);
  expect(JSON.parse(readFileSync(join(directory,files[1]!),"utf8")).partial).toBe(true);
  const seeded:string[]=[];
  const result=await seedPartialSegmentsV1({directory,format,known:new Set(["b\0[[],[]]"]),seed:suffix=>seeded.push(suffix)});
  expect(result).toEqual({segments:2,owners:2});expect(seeded.sort()).toEqual(["a\0[[],[]]","c\0[[],[]]"]);
  const another=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20});
  expect((await another.append([entry("d",4)])).published).toBe(true);
  expect(existsSync(join(directory,scope+".partial.000002.json"))).toBe(true);
  expect(await another.compact()).toBe(3);await writer.release();expect(readdirSync(directory)).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a segment of another format or one that cannot be written is never seeded or thrown",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segments-"));
 try{
  await createPartialSegmentWriterV1({directory,scope,format:"e".repeat(64),maximumBytes:1<<20}).append([entry("a",1)]);
  const seeded:string[]=[];
  expect(await seedPartialSegmentsV1({directory,format,known:new Set(),seed:suffix=>seeded.push(suffix)})).toEqual({segments:0,owners:0});
  const file=join(directory,"regular-file");
  writeFileSync(file,"");
  const blocked=join(file,"segments");
  const broken=await createPartialSegmentWriterV1({directory:blocked,scope,format,maximumBytes:1<<20}).append([entry("a",1)]);
  expect(broken.published).toBeUndefined();expect(typeof broken.error==="string"||broken.published===undefined).toBe(true);
  expect(await seedPartialSegmentsV1({directory:blocked,format,known:new Set(),seed:suffix=>seeded.push(suffix)})).toEqual({segments:0,owners:0});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("interleaved writers never replace another publication at the same sequence",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segments-interleaved-"));
 const writers=[0,1].map(()=>createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20}));
 using db=new Database(":memory:");
 try{
  const {appends,retained}=fixture.interleavedWriters;
  for(const [index,row] of appends.entries())expect((await writers[row.writer]!.append([entry(row.owner,index)])).published).toBe(true);
  const expected=db.query<{owner:string},[string]>("select distinct json_extract(value,'$.owner') owner from json_each(?) order by owner").all(JSON.stringify(appends));
  const seeded:string[]=[];
  await seedPartialSegmentsV1({directory,format,known:new Set(),seed:suffix=>seeded.push(suffix.split("\0")[0]!)});
  expect(seeded.sort()).toEqual(retained);
  expect(seeded).toEqual(expected.map(row=>row.owner));
 }finally{await Promise.all(writers.map(writer=>writer.release()));rmSync(directory,{recursive:true,force:true});}
});

test("a later oversized batch retains already published owners for replay and retry",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segments-")),database=new Database(":memory:");
 try{
  const expected=database.query("select min(?1,?2) as first, (?2+?1-1)/?1 as batches").get(fixture.batch,fixture.owners) as {first:number;batches:number};
  expect(expected.first).toBe(fixture.firstPublished);expect(Math.floor(expected.batches)).toBe(fixture.sequence.length);
  const writer=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20}),entries=Array.from({length:fixture.owners},(_,i)=>entry(String(i).padStart(2,"0"),i));
  entries[fixture.firstPublished]!.facts.closure="x".repeat(2<<20);
  const partial=await writer.append(entries);expect(partial).toMatchObject({fresh:fixture.owners,owners:fixture.firstPublished,published:false});
  const seeded:string[]=[];expect(await seedPartialSegmentsV1({directory,format,known:new Set(),seed:suffix=>seeded.push(suffix)})).toEqual({segments:1,owners:fixture.firstPublished});
  entries[fixture.firstPublished]!.facts.closure="restored";expect(await writer.append(entries)).toMatchObject({fresh:fixture.owners-fixture.firstPublished,owners:fixture.owners,published:true});
  expect(readdirSync(directory).filter(name=>name.includes(".partial.")).sort()).toEqual(fixture.sequence.map(i=>scope+".partial."+String(i).padStart(6,"0")+".json"));
 }finally{database.close();rmSync(directory,{recursive:true,force:true});}
});

test("newer same-scope segment seeds before stale full and respects forgotten rows",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segment-priority-")),db=new Database(":memory:");try{
  const foreign="b".repeat(64);await createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20}).append([entry("new",1)]);await createPartialSegmentWriterV1({directory,scope:foreign,format,maximumBytes:1<<20}).append([entry("foreign",1)]);
  for(const name of readdirSync(directory))utimesSync(join(directory,name),new Date(name.startsWith(scope)?priority.segmentMs:priority.foreignMs),new Date(name.startsWith(scope)?priority.segmentMs:priority.foreignMs));
  const expected=db.query("select ?1 > ?2 and ?3=?4 as accepted").get(priority.segmentMs,priority.memoMs,scope,scope) as {accepted:number};expect(expected.accepted).toBe(1);
  const known=new Set<string>(),seeded:string[]=[];const input={directory,scope,format,known,newerThan:priority.memoMs,seed:(suffix:string)=>seeded.push(suffix.split("\0")[0]!)};
  expect((await seedPartialSegmentsV1(input)).owners).toBe(1);expect(seeded).toEqual(priority.expected);
  expect((await seedPartialSegmentsV1({...input,known:new Set(),accept:()=>false,seed:()=>{throw Error("forgotten owner seeded");}})).owners).toBe(0);
  expect((await seedPartialSegmentsV1({...input,known:new Set(),newerThan:priority.segmentMs})).segments).toBe(0);
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test("a restarted writer republishes facts after loss of a retained payload",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segments-restart-")),db=new Database(":memory:");
 try{
  const restartFixture=fixture.restartRecovery;
  expect(new Ajv().validate(segmentSchema.$defs.RestartRecovery,restartFixture)).toBe(true);
  const {name,first,changed,payloadBytes}=restartFixture;
  const initial=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20});
  const candidate={...entry(name,first),facts:{payload:"x".repeat(payloadBytes)}};
  expect((await initial.append([candidate])).published).toBe(true);
  await initial.release();
  const segments=()=>readdirSync(directory).filter(name=>name.includes(".partial.")).sort();
  const file=join(directory,segments()[0]!);
  const boundary=readFileSync(file).indexOf(Buffer.from(',"admission":'));
  expect(boundary).toBeGreaterThan(0);
  truncateSync(file,boundary+',"admission":'.length);
  expect((await seedPartialSegmentsV1({directory,scope,format,known:new Set(),seed:()=>{throw Error("truncated memo seeded");}})).owners).toBe(0);
  const restarted=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20});
  expect((await restarted.append([candidate])).published).toBe(true);
  expect((await restarted.append([candidate])).fresh).toBe(0);
  expect((await restarted.append([entry(name,changed)])).published).toBe(true);
  expect(segments().length).toBe(restartFixture.segmentCount);
  const at=new Date(1700000000000);
  for(const segment of segments())utimesSync(join(directory,segment),at,at);
  const rows:{suffix:string;version:number}[]=[];
  await seedPartialSegmentsV1({directory,scope,format,known:new Set(),seed:(suffix,_facts,observations)=>rows.push({suffix,version:(observations[0] as {fact:{version:number}}).fact.version})});
  const oracle=db.query("select version from (select 1 as sequence, ?1 as version union all select 2, ?2) order by sequence desc limit 1").get(first,changed) as {version:number};
  expect(rows).toEqual([{suffix:entry(name,changed).suffix,version:oracle.version}]);
  await restarted.release();
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test("cancellation interrupts fingerprinting without publishing a partial segment",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segment-cancel-"));try{
  const controller=new AbortController(),writer=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20,signal:controller.signal}),candidate={suffix:"many",facts:{},rows:Array.from({length:5000},(_,i)=>row("/w/"+i,i))};
  const pending=writer.append([candidate]);setImmediate(()=>controller.abort(Error("cancel witness")));const result=await pending;
  expect(result.published).toBeUndefined();expect(result.error).toContain("cancel witness");expect(readdirSync(directory).filter(name=>name.includes(".partial."))).toEqual([]);await writer.release();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a stable paged identity does not rehash on repeated publication",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segment-stable-"));try{
  const identity={},counts={facts:0,rows:0},candidate={suffix:"stable",stableIdentity:identity,get facts(){counts.facts++;return {v:1}},get rows(){counts.rows++;return [row("/w/a",1)]}};
  const writer=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20});expect((await writer.append([candidate])).published).toBe(true);
  const before={...counts};expect((await writer.append([candidate])).fresh).toBe(0);expect(counts).toEqual(before);await writer.release();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
