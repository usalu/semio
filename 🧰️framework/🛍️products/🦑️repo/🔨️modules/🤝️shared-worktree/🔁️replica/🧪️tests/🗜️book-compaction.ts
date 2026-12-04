import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {installKillPointsV1,KillPointV1} from "../../🛡️resilience/🧪️tests/💥️killpoints.ts";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🧫️fixtures/🗜️book-compaction.json" with {type:"json"};

setDefaultTimeout(280_000);
const kill=await installKillPointsV1();
const {bookCompactionDueV1,bookLiveV1,closeReplicaV1,compactTablesV1,openReplicaV1,runV1,seedV1,tablesV1,verifyV1}=await import("../🟦️.ts");
const {indexRealmV1}=await import("../../🌿️git/🟦️.ts");
type Tables=import("../🟦️.ts").Tables;
type ReplicaOptionsV1=import("../🟦️.ts").ReplicaOptionsV1;
type ReplicaEventV1=import("../🟦️.ts").ReplicaEventV1;
type StepV1=Readonly<{op:string;path:string}>;

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`book-compaction-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hlc=(index:number):string=>`${1_700_000_000_000+index}-000000-o`,sha=(index:number):string=>(index+1).toString(16).padStart(64,"0");

/** 🎬️ Replays fixture steps on fresh tables the way the state loader stores files and queue entries. */
function build(steps:readonly StepV1[]):Tables{
 const tables=tablesV1(),{book,files,manifest,queue,folds,dirs}=tables;
 steps.forEach((step,index)=>{
  const known=book.find(step.path),id=():number=>book.intern(step.path),fold=(row:number,join:boolean):void=>{if(join&&!indexRealmV1(step.path))folds.add(row);else folds.remove(row);};
  switch(step.op){
   case "intern":id();break;
   case "put":{const row=id();files.write(row,{hlc:hlc(index),operation:"put",sha256:sha(index),bytes:index,executable:index%2===0,mtimeMs:index,seenMs:index+5000});fold(row,true);break;}
   case "link":{const row=id();files.write(row,{hlc:hlc(index),operation:"link",target:`target-${index}`,mtimeMs:index});fold(row,true);break;}
   case "delete":{const row=id();files.write(row,{hlc:hlc(index),operation:"delete",mtimeMs:index});fold(row,false);break;}
   case "forget":if(known!==undefined){files.clearId(known);folds.remove(known);}break;
   case "queue":{const row=id();manifest.write(row,{hlc:hlc(index),operation:"put",sha256:sha(index),bytes:index,executable:false});queue.addId(row);break;}
   case "park":{const row=id();manifest.write(row,{hlc:hlc(index),operation:"link",target:`parked-${index}`});queue.parkId(row);break;}
   case "unqueue":if(known!==undefined)queue.removeId(known);break;
   case "dir":dirs.set(step.path,index);break;
   case "undir":dirs.delete(step.path);break;
   default:throw Error(`unknown step ${step.op}`);
  }
 });
 return tables;
}

/** 🔭️ Everything the tables answer by path: rows, queue, directories with their pass order, case folds and their counts, digests and the sparse id lists. */
function view(tables:Tables,paths:readonly string[]){
 const {book,files,manifest,queue,folds,dirs}=tables,names=(ids:Iterable<number>):string[]=>[...ids].map(id=>book.name(id)),pass:string[]=[];
 dirs.begin();
 for(let id=dirs.next();id>=0;id=dirs.next())pass.push(dirs.nameAt(id));
 return {
  files:[...files.entries()].sort(([left],[right])=>left<right?-1:1),manifest:[...manifest.entries()].sort(([left],[right])=>left<right?-1:1),
  pending:[...queue.keys()].sort(),held:names(queue.heldSnapshot()).sort(),
  dirs:paths.map(path=>dirs.get(path)??null),pass,
  folds:paths.map(path=>[folds.find(path.toUpperCase())??null,folds.inside(path),folds.below(path)]),
  counts:[files.manifestHex(),files.bucketsHex(),files.size,files.shared,manifest.size,queue.size,dirs.size],
  stage:names(book.stageIds()),packs:names(book.packIndexIds())
 };
}

const python=testPythonV1(),fixtureFile=join(import.meta.dirname,"🧫️fixtures","🗜️book-compaction.json"),oracle=python===null?null:Bun.spawnSync([python,join(import.meta.dirname,"🗜️book-compaction.py"),fixtureFile]).stdout.toString().trim().split("\n");
const sqlite=(steps:readonly StepV1[]):string[]=>{
 const database=new Database(":memory:");
 try{
  return (database.query(`with s as (select key as i,json_extract(value,'$.op') as op,json_extract(value,'$.path') as path from json_each(?1)),
   known as (select path,min(i) as first from s where op not in ('forget','unqueue','undir') group by path),
   state as (select path,first,
    (select op from s where s.path=k.path and op in ('put','link','delete','forget') order by i desc limit 1) as file,
    (select count(*) from s where s.path=k.path and op in ('queue','park')) as manifest,
    (select op from s where s.path=k.path and op in ('queue','park','unqueue') order by i desc limit 1) as queued,
    (select op from s where s.path=k.path and op in ('dir','undir') order by i desc limit 1) as listed from known k)
   select path from state where file in ('put','link','delete') or manifest>0 or queued in ('queue','park') or listed='dir' order by first`).all(JSON.stringify(steps)) as {path:string}[]).map(row=>row.path);
 }finally{database.close();}
};

test("compaction drops exactly the paths no table holds, reclaims their ids densely in the old order and leaves every table answering the same, alike with SQLite and the Python oracle",()=>{
 fixture.cases.forEach((item,index)=>{
  const tables=build(item.steps),interned=Array.from({length:tables.book.count},(_,id)=>tables.book.name(id)),probes=[...new Set([...interned,...item.steps.map(step=>step.path)])];
  const live=bookLiveV1(tables),alive=interned.filter((_,id)=>live[id]===1),before=view(tables,probes);
  expect([item.name,alive]).toEqual([item.name,sqlite(item.steps)]);
  const result=compactTablesV1(tables,item.rule);
  expect([item.name,result!==undefined,tables.book.count]).toEqual([item.name,item.expected.due,item.expected.after]);
  if(result!==undefined)expect(result).toEqual({before:item.expected.before,after:item.expected.after});
  const after=Array.from({length:tables.book.count},(_,id)=>tables.book.name(id));
  expect([item.name,after]).toEqual([item.name,item.expected.paths]);
  if(oracle!==null)expect(oracle.filter(line=>line.startsWith(`path:${index}:`)).map(line=>JSON.parse(line.split(":").slice(3).join(":")) as string)).toEqual(item.expected.paths);
  if(oracle!==null)expect(oracle).toContain(`case:${index}:${item.expected.due}:${item.expected.before}:${item.expected.after}`);
  const kept=new Set(after),now=view(tables,probes);
  expect([item.name,now]).toEqual([item.name,{...before,stage:before.stage.filter(path=>kept.has(path)),packs:before.packs.filter(path=>kept.has(path))}]);
  for(const path of interned)if(!kept.has(path))expect([item.name,path,tables.book.find(path)]).toEqual([item.name,path,undefined]);
  after.forEach((path,id)=>{expect(tables.book.find(path)).toBe(id);});
  const fresh=tables.book.intern("after/compaction.txt");
  expect(fresh).toBe(after.length);
  tables.files.write(fresh,{hlc:hlc(999),operation:"put",sha256:sha(999),bytes:1,executable:false,mtimeMs:1});tables.folds.add(fresh);tables.dirs.set("after",1);
  expect([tables.files.get("after/compaction.txt")?.sha256,tables.folds.find("AFTER/COMPACTION.TXT"),tables.dirs.has("after")]).toEqual([sha(999),"after/compaction.txt",true]);
 });
});

test("the book stays bounded across create and forget cycles: it never holds a dead share of the rule or more after a check, while the same cycles without compaction grow it without end",()=>{
 const rule={deadShare:0.2,minimumPaths:0},cycles=40,width=500,compacted=tablesV1(),plain=tablesV1();
 let largest=0,pages=0,runs=0;
 for(let cycle=0;cycle<cycles;cycle++){
  for(const tables of [compacted,plain]){
   for(let index=0;index<width;index++){const id=tables.book.intern(`cycle-${cycle}/${index}.txt`);tables.files.write(id,{hlc:hlc(cycle),operation:"put",sha256:sha(index),bytes:1,executable:false,mtimeMs:cycle});tables.folds.add(id);}
   tables.dirs.set(`cycle-${cycle}`,cycle);
   if(cycle>0){
    for(let index=0;index<width;index++){const id=tables.book.find(`cycle-${cycle-1}/${index}.txt`)!;tables.files.clearId(id);tables.folds.remove(id);}
    tables.dirs.delete(`cycle-${cycle-1}`);
   }
  }
  if(compactTablesV1(compacted,rule)!==undefined)runs++;
  const live=bookLiveV1(compacted).reduce((sum,byte)=>sum+byte,0);
  expect(compacted.book.count-live).toBeLessThan(compacted.book.count*rule.deadShare);
  expect(bookCompactionDueV1(compacted,rule)).toBeUndefined();
  largest=Math.max(largest,compacted.book.count);pages=Math.max(pages,compacted.book.columns().pages.length);
  expect([...compacted.files.keys()].sort()).toEqual([...plain.files.keys()].sort());
  expect(compacted.files.manifestHex()).toBe(plain.files.manifestHex());
 }
 expect(runs).toBeGreaterThan(cycles/4);
 expect(largest).toBeLessThanOrEqual(Math.ceil(2*(width+1)/(1-rule.deadShare)));
 expect(pages).toBe(1);
 expect(plain.book.count).toBe(cycles*(width+1));
});

const fast={pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,logFiles:[] as string[]};
const rule={deadShare:0.2,minimumPaths:0,checkMilliseconds:0};

/** 🌱️ A seeded worktree whose saved state holds `junk` paths no table needs, as hints and ignored paths leave them. */
async function world(junk:number):Promise<{options:ReplicaOptionsV1;live:number}>{
 const store=temp("store"),worktree=temp("a"),options:ReplicaOptionsV1={worktree,storeRoot:store,originId:"a",groupId:"g1",...fast};
 for(const [path,text] of [["keep.txt","keep\n"],["src/🧬️b.ts","b\n"],["docs/deep/c.md","c\n"]] as const){mkdirSync(join(worktree,path,".."),{recursive:true});writeFileSync(join(worktree,path),text);}
 await seedV1(options);
 const replica=await openReplicaV1(options),live=replica.book.count;
 for(let index=0;index<junk;index++)replica.book.intern(`junk/${index}/hint.txt`);
 await closeReplicaV1(replica,{checkpoint:true});
 return {options,live};
}

test("a kill at any filesystem mutation of the compacting open leaves a state that loads without a rebuild, compacts on the next open and verifies clean",async()=>{
 kill.reset();
 const dry=await world(2000),events:ReplicaEventV1[]=[];
 kill.reset();
 const opened=await openReplicaV1({...dry.options,bookCompaction:rule},event=>{events.push(event);});
 const total=kill.count();
 expect(events.filter(event=>event.event==="compacted"&&event.stage==="book").map(event=>[event.count,event.total])).toEqual([[2000,dry.live+2000]]);
 expect(opened.book.count).toBe(dry.live);
 const expected=[...opened.files.entries()].map(([path,entry])=>[path,entry.operation,entry.operation==="put"?entry.sha256:null]).sort();
 await closeReplicaV1(opened);
 expect(total).toBeGreaterThan(3);
 let killed=0;
 for(const mode of ["before","after"] as const)for(let index=0;index<total;index++){
  kill.reset();
  const w=await world(2000);
  kill.reset();kill.arm(index,mode);
  let replica:Awaited<ReturnType<typeof openReplicaV1>>|undefined;
  try{replica=await openReplicaV1({...w.options,bookCompaction:rule});}catch(error){if(!(error instanceof KillPointV1))throw error;killed++;}
  finally{await kill.disarm();}
  if(replica!==undefined)await closeReplicaV1(replica);
  else writeFileSync(join(w.options.worktree,".cache","f","daemon.lock"),JSON.stringify({version:1,pid:2147483646,startMs:1,originId:"a"}));
  const seen:ReplicaEventV1[]=[],again=await openReplicaV1({...w.options,bookCompaction:rule},event=>{seen.push(event);}),context=`${mode} ${index} (${kill.last()[index]??"?"})`;
  expect(seen.filter(event=>event.event==="state-rebuilt"),context).toEqual([]);
  expect(again.book.count,context).toBe(w.live);
  expect([...again.files.entries()].map(([path,entry])=>[path,entry.operation,entry.operation==="put"?entry.sha256:null]).sort(),context).toEqual(expected);
  await closeReplicaV1(again);
  expect((await verifyV1(w.options)).drift,context).toEqual([]);
 }
 expect(killed).toBeGreaterThan(3);
});

test("a running daemon whose book reached the dead share restarts so that the next open compacts it, and a compacted book does not restart it again",async()=>{
 const {options}=await world(0),events:ReplicaEventV1[]=[];
 const run=async(junk:number):Promise<boolean>=>{
  const controller=new AbortController(),timer=setTimeout(()=>{controller.abort();},20_000);
  await runV1({...options,attestMilliseconds:50,entryDirectory:temp("entry"),bookCompaction:rule,opened:replica=>{for(let index=0;index<junk;index++)replica.book.intern(`junk/${index}/late.txt`);}},controller.signal,event=>{events.push(event);});
  clearTimeout(timer);
  return !controller.signal.aborted;
 };
 expect(await run(3000)).toBe(true);
 expect(events.filter(event=>event.event==="compacted"&&event.stage==="book").map(event=>[event.reason,event.count])).toEqual([["restart-due",3000]]);
 expect(events.some(event=>event.event==="restarting")).toBe(true);
 events.length=0;
 const replica=await openReplicaV1({...options,bookCompaction:rule},event=>{events.push(event);});
 expect(events.filter(event=>event.event==="compacted"&&event.stage==="book").map(event=>event.count)).toEqual([3000]);
 await closeReplicaV1(replica);
 expect(existsSync(join(options.worktree,".cache","f"))).toBe(true);
});
