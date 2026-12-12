import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {rename} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {createReadyMemoryMirrorV1,createReadyStatusV1,createReadyStoreWriterV1,readyWriteStoreFileV1} from "../../🟦️.ts";
import {withProvisionedPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
import {storeGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import latePublications from "./🔣️.json";
import blockedPreparations from "./blocked-preparations.json";

/** 🗃️ Contract: the store writers of the readiness service never block the event loop; per file only the newest pending text is written, in order, through a temporary file renamed over the target; a write that fails leaves the same outcome as the synchronous writer (nothing thrown, no temporary file left). The final contents agree with an independent model in Python. */
const scratch=():string=>mkdtempSync(join(tmpdir(),"ready-store-writer-"));
const gate=():{opened:Promise<void>;open():void}=>{let open!:()=>void;const opened=new Promise<void>(done=>{open=done;});return{opened,open};};
const python=withProvisionedPythonV1(process.env,import.meta.dir).SEMIO_PYTHON??"python3";

function latestText(query:{values():unknown[][]}):string{const value=query.values()[0]?.[0];if(typeof value!=="string")throw Error("A stored text is required");return value;}

test("only the newest pending text of a file is written, the one in flight finishes first, and the order of the texts is kept",async()=>{
 const root=scratch(),file=join(root,"a","status.json"),other=join(root,"b","memory.json"),renames:string[]=[],hold=gate();
 try{
  const writer=createReadyStoreWriterV1({rename:async(from,to)=>{renames.push(to);if(to===file&&renames.filter(path=>path===file).length===1)await hold.opened;await rename(from,to);}});
  writer.write(file,"one");
  for(const text of ["two","three","four","five"])writer.write(file,text);
  writer.write(other,"x");writer.write(other,"y");
  expect(writer.pending()).toBe(2);
  await Bun.sleep(30);
  expect(existsSync(file),"the first write waits for its rename").toBe(false);
  hold.open();await writer.flush();
  expect(readFileSync(file,"utf8")).toBe("five");expect(readFileSync(other,"utf8")).toBe("y");
  expect(renames.filter(path=>path===file).length,"one write in flight plus the newest pending one").toBe(2);
  expect(writer.pending()).toBe(0);
  expect(readdirSync(join(root,"a")),"no temporary file is left").toEqual(["status.json"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a refused rename falls back to a direct write and a total failure is silent, as with the synchronous writer",async()=>{
 const root=scratch(),refused=join(root,"refused.json"),blocked=join(root,"blocked");
 try{
  writeFileSync(blocked,"a file where a directory is needed");
  const writer=createReadyStoreWriterV1({rename:async()=>{throw Object.assign(Error("EPERM"),{code:"EPERM"});}});
  writer.write(refused,"direct");writer.write(join(blocked,"never.json"),"lost");
  await writer.flush();
  expect(readFileSync(refused,"utf8")).toBe("direct");expect(readdirSync(root).sort()).toEqual(["blocked","refused.json"]);
  const synchronous=join(root,"sync.json");readyWriteStoreFileV1(synchronous,"direct",()=>{throw Object.assign(Error("EPERM"),{code:"EPERM"});});
  expect(readFileSync(synchronous,"utf8")).toBe(readFileSync(refused,"utf8"));
  writer.write(refused,"again");await writer.flush();expect(readFileSync(refused,"utf8"),"a failed file does not poison later writes").toBe("again");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a write that takes 400 ms on the store does not delay the timers of the event loop beyond 100 ms",async()=>{
 const root=scratch();
 try{
  const writer=createReadyStoreWriterV1({rename:async(from,to)=>{await Bun.sleep(400);await rename(from,to);}});
  let last=performance.now(),worst=0;
  const timer=setInterval(()=>{const at=performance.now();worst=Math.max(worst,at-last-10);last=at;},10);
  for(let index=0;index<6;index++)writer.write(join(root,`f${index}.json`),String(index));
  await writer.flush();clearInterval(timer);
  expect(worst).toBeLessThan(100);expect(readdirSync(root).length).toBe(6);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the status and the memory mirror written through the writer equal the synchronous ones, and an update burst is one write after the first",async()=>{
 const sync=scratch(),async_=scratch(),clock={now:1_000_000};
 try{
  expect(await storeGateV1.settle(sync)).toBe("ok");
  const writer=createReadyStoreWriterV1(),make=(store:string,asynchronous:boolean)=>createReadyStatusV1({store,origin:"g1-m94",platform:"linux",now:()=>clock.now,...asynchronous?{writer}:{}});
  const first=make(sync,false),second=make(async_,true);
  for(const status of [first,second]){status.update({state:"running",ready:false,stage:"workspace"});status.update({tail:["a"]});status.update({tail:["b"]});}
  clock.now+=60_000;for(const status of [first,second])status.update({state:"ready",ready:true,stage:null});
  await writer.flush();
  const read=(store:string):string=>readFileSync(join(store,"v1","origins","g1-m94","ready.json"),"utf8");
  expect(read(async_)).toBe(read(sync));
  const record=(state:unknown)=>({version:1,atMs:5,level:"normal",counters:{suspended:0,resumed:0,cancelled:0},...state as object});
  const mirror=createReadyMemoryMirrorV1({store:async_,origin:"g1-m94",now:()=>clock.now,ensure:()=>undefined,current:()=>record({}) as never,writer});
  expect(mirror.tick()).toBe(true);await writer.flush();
  expect(JSON.parse(readFileSync(join(async_,"v1","origins","g1-m94","memory.json"),"utf8")).level).toBe("normal");
  expect(existsSync(join(async_,"v1","origins","g1-m94","ready.json.tmp"))).toBe(false);
 }finally{rmSync(sync,{recursive:true,force:true});rmSync(async_,{recursive:true,force:true});}
});

test("the final files agree with an independent model of last-write-wins per file (Python)",async()=>{
 const root=scratch(),writer=createReadyStoreWriterV1(),rows:{file:string;text:string}[]=[];
 try{
  for(let index=0;index<60;index++){const file=`d${index%4}/f${index%7}.json`;rows.push({file,text:`${index}:${"x".repeat(index%5)}`});}
  for(const row of rows){writer.write(join(root,row.file),row.text);if(row.text.startsWith("30:"))await Bun.sleep(5);}
  await writer.flush();
  const run=spawnSync(python,["-I","-c","import json,sys\nrows=json.loads(sys.argv[1]);out={}\nfor r in rows:out[r['file']]=r['text']\nprint(json.dumps(out,sort_keys=True))",JSON.stringify(rows)],{encoding:"utf8"});
  expect(run.status).toBe(0);
  const model=JSON.parse(run.stdout) as Record<string,string>,actual:Record<string,string>={};
  for(const file of Object.keys(model))actual[file]=readFileSync(join(root,file),"utf8");
  const tails=Object.keys(model).filter(file=>actual[file]!==model[file]);
  expect(tails,"files whose newest text was not the last written one").toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a write that never settles is abandoned after its deadline, so the newest text still reaches the file and the record cannot stay silent behind one stuck call",async()=>{
 const root=scratch(),file=join(root,"a","status.json");
 try{
  let calls=0;
  const writer=createReadyStoreWriterV1({deadlineMilliseconds:60,rename:async(from,to)=>{calls++;if(calls===1)await new Promise<void>(()=>undefined);await rename(from,to);}});
  writer.write(file,"stuck");
  await Bun.sleep(20);
  writer.write(file,"newest");
  const settled=await Promise.race([writer.flush().then(()=>true),Bun.sleep(3000).then(()=>false)]);
  expect(settled,"the flush returns although the first rename never does").toBe(true);
  expect(readFileSync(file,"utf8")).toBe("newest");
  expect(writer.pending()).toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an expired private write cannot hold newer readiness records behind its cleanup",async()=>{
 const root=scratch(),file=join(root,"ready.json"),began=gate(),resume=gate(),cleanup=gate(),cleaned=gate(),db=new Database(":memory:");
 const earlier="stale preparation",later="newest readiness";
 let stale:string|undefined;
 try{
  db.run("CREATE TABLE ready (sequence INTEGER, text TEXT)");
  db.query("INSERT INTO ready VALUES (1,?),(2,?)").run(earlier,later);
  const expected=latestText(db.query("SELECT text FROM ready ORDER BY sequence DESC LIMIT 1"));
  const writer=createReadyStoreWriterV1({
   deadlineMilliseconds:60,
   write:async(path,text)=>{
    if(text===earlier){stale=path;began.open();await resume.opened;}
    writeFileSync(path,text);
   },
   remove:async path=>{
    if(path===stale)await cleanup.opened;
    rmSync(path,{force:true});
    if(path===stale)cleaned.open();
   },
  });
  writer.write(file,earlier);
  expect(await Promise.race([began.opened.then(()=>true),Bun.sleep(250).then(()=>false)])).toBe(true);
  writer.write(file,later);
  expect(await Promise.race([writer.flush().then(()=>true),Bun.sleep(750).then(()=>false)])).toBe(true);
  expect(readFileSync(file,"utf8")).toBe(expected);
  resume.open();cleanup.open();
  await cleaned.opened;
  expect(readFileSync(file,"utf8")).toBe(expected);
  expect(readdirSync(root)).toEqual(["ready.json"]);
 }finally{resume.open();cleanup.open();db.close();rmSync(root,{recursive:true,force:true});}
});

test("a late store rename or refusal cannot replace a newer readiness record",async()=>{
 const root=scratch(),db=new Database(":memory:");
 try{
  db.run("CREATE TABLE published (sequence INTEGER, text TEXT)");
  for(const row of latePublications){
   db.run("DELETE FROM published");
   db.query("INSERT INTO published VALUES (1,?),(2,?)").run(row.earlier,row.later);
   const expected=latestText(db.query("SELECT text FROM published ORDER BY sequence DESC LIMIT 1"));
   const file=join(root,row.publication+".json"),hold=gate(),began=gate(),ended=gate();
   let calls=0;
   const writer=createReadyStoreWriterV1({deadlineMilliseconds:60,rename:async(from,to)=>{
    if(++calls!==1){await rename(from,to);return;}
    began.open();
    await hold.opened;
    try{
     if(row.publication==="refused-rename")throw Object.assign(Error("rename refused"),{code:"EPERM"});
     await rename(from,to);
    }finally{ended.open();}
   }});
   writer.write(file,row.earlier);
   await began.opened;
   writer.write(file,row.later);
   await writer.flush();
   expect(readFileSync(file,"utf8")).toBe(expected);
   hold.open();
   await ended.opened;
   await Bun.sleep(40);
   expect(readFileSync(file,"utf8"),row.publication).toBe(expected);
  }
  expect(readdirSync(root).sort()).toEqual(latePublications.map(row=>row.publication+".json").sort());
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("repeated private write timeouts keep bounded custody across deadlines and publish the latest record when a slot reopens",async()=>{
 const root=scratch(),file=join(root,"ready.json"),other=join(root,"memory.json"),db=new Database(":memory:");
 const started=blockedPreparations.blocked.map(gate),release=blockedPreparations.blocked.map(gate),settled=blockedPreparations.blocked.map(gate);
 const deadline=45,attempted:string[]=[],privatePaths:string[]=[];
 const writer=createReadyStoreWriterV1({deadlineMilliseconds:deadline,write:async(path,text)=>{
  const index=blockedPreparations.blocked.indexOf(text);
  if(index!==-1){
   privatePaths[index]=path;
   started[index]!.open();
   await release[index]!.opened;
  }
  writeFileSync(path,text);
  if(path.startsWith(file))attempted.push(text);
 },remove:async path=>{
  rmSync(path,{force:true});
  const index=privatePaths.indexOf(path);
  if(index!==-1)settled[index]!.open();
 }});
 try{
  db.run("CREATE TABLE edits (sequence INTEGER, text TEXT)");
  for(const [index,text] of [...blockedPreparations.blocked,...blockedPreparations.pending].entries())db.query("INSERT INTO edits VALUES (?,?)").run(index,text);
  const expected=latestText(db.query("SELECT text FROM edits ORDER BY sequence DESC LIMIT 1"));
  for(const [index,text] of blockedPreparations.blocked.entries()){
   writer.write(file,text);
   await started[index]!.opened;
  }
  await writer.flush();
  expect(writer.pending()).toBe(0);
  writer.write(other,blockedPreparations.unrelated);
  for(const text of blockedPreparations.pending){
   writer.write(file,text);
   await Bun.sleep(2*deadline);
  }
  expect(attempted).toEqual([]);
  expect(readFileSync(other,"utf8")).toBe(blockedPreparations.unrelated);
  expect(writer.pending()).toBe(1);
  release[0]!.open();
  await writer.flush();
  expect(readFileSync(file,"utf8")).toBe(expected);
  expect(expected).toBe(blockedPreparations.expected);
  expect(writer.pending()).toBe(0);
  release[1]!.open();
  await Promise.all(settled.map(row=>row.opened));
  expect(readdirSync(root).sort()).toEqual(["memory.json","ready.json"]);
  expect(readFileSync(file,"utf8")).toBe(expected);
 }finally{for(const unblock of release)unblock.open();db.close();rmSync(root,{recursive:true,force:true});}
});
