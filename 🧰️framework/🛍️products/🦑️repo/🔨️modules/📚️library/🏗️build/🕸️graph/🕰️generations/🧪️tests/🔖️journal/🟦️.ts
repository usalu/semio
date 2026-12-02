import{expect,test}from"bun:test";
import{mkdtempSync,readdirSync,realpathSync,rmSync}from"node:fs";
import{writeFile}from"node:fs/promises";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import journalSchema from"../../🔖️journal/🧬️schema/🔣️.json";
import{BUILD_JOURNAL_V1,buildJournalKeyV1,decodeJournalRowsV1,encodeJournalRowsV1,packJournalRowsV1,readBuildJournalV1,unpackJournalRowsV1}from"../../🔖️journal/🟨️.mjs";
import{GENERATION_POLICY_V1,canonicalJsonV1,diskFullFailureV1}from"../../🟨️.mjs";
import{createWorld,ringFiles,seed}from"../🏃️world/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),oracle=join(here,"../🐍️.py"),python=Bun.which("python3")??Bun.which("python");
const COUNT=GENERATION_POLICY_V1.ownerWave*2+7,scratch=()=>mkdtempSync(join(realpathSync(tmpdir()),"graph-journal-")),sleep=(ms:number)=>new Promise(resolve=>setTimeout(resolve,ms));
const pythonGraph=(dir:string)=>JSON.parse(Bun.spawnSync([python!,"-I",oracle,"graph",dir]).stdout.toString());
const edit=async(dir:string,count:number)=>{await sleep(20);for(let at=1;at<=count;at++)await writeFile(join(dir,`pkg/p${at}/src/index.ts`),`import "@syn/p${at+1}";\nexport const waved=${at};\n`);};
const hex=(seed:string)=>buildJournalKeyV1(seed);
const journalFiles=(dir:string)=>{try{return readdirSync(join(dir,".gen","j"));}catch{return[];}};
const killAt=(step:string,seen:string[])=>(done:string)=>{seen.push(done);if(done===step)throw new Error("killed after "+step);};

test("the journal header is closed under its schema and its rows files round-trip, long lists in several lines",()=>{
 const ajv=new Ajv({strict:false}),header={version:1,key:hex("k"),state:"waves",parent:null,generation:0,identity:hex("i"),implementation:hex("m"),steps:[{step:"storing",inputs:hex("a"),output:hex("b")}],names:["a","b"],done:1,owners:{a:{root:"a"}},dropped:[],returned:["a"],derived:[],rows:[{file:hex("k")+".0.rows.br",sha256:hex("r"),bytes:12}],env:{digest:hex("e"),parts:{owners:[],packages:[],modules:[],workspaces:[],lock:null,taxonomy:hex("e")}}};
 expect(ajv.validate(journalSchema,header),JSON.stringify(ajv.errors?.slice(0,2))).toBe(true);
 expect(readBuildJournalV1(Buffer.from(JSON.stringify(header))).done).toBe(1);
 expect(ajv.validate(journalSchema,{...header,state:"half"})).toBe(false);
 expect(()=>readBuildJournalV1(Buffer.from(JSON.stringify({...header,state:"half"})))).toThrow();
 expect(()=>readBuildJournalV1(Buffer.from(JSON.stringify({...header,key:"short"})))).toThrow();
 const rows=Array.from({length:BUILD_JOURNAL_V1.rowsPerLine*2+5},(_unused,at)=>({kind:"file",path:"p/"+at,fact:{size:at}}));
 const bytes=encodeJournalRowsV1([{name:"o",mode:"u",rows},{name:"e",mode:"a",rows:[]},{name:"o2",mode:"u",rows:rows.slice(0,3)}]);
 expect(bytes.toString("utf8").split("\n").filter(Boolean).length).toBe(5);
 expect(decodeJournalRowsV1(bytes)).toEqual([{name:"o",mode:"u",rows},{name:"e",mode:"a",rows:[]},{name:"o2",mode:"u",rows:rows.slice(0,3)}]);
 expect(()=>decodeJournalRowsV1(Buffer.from('{"o":"x","m":"z","r":[]}\n'))).toThrow();
});

test("a rows file is stored Brotli-packed, far below its plain JSON, and unpacks to the same canonical lines; agrees with the independent brotli command line tool when it is installed",()=>{
 const rows=Array.from({length:BUILD_JOURNAL_V1.rowsPerLine*2},(_unused,at)=>({kind:"file",path:"p/"+at,fact:{size:at,mode:420}})),plain=encodeJournalRowsV1([{name:"o",mode:"u",rows}]),packed=packJournalRowsV1(plain);
 expect(packed.length).toBeLessThan(plain.length/4);
 expect(unpackJournalRowsV1(packed).equals(plain)).toBe(true);
 expect(decodeJournalRowsV1(unpackJournalRowsV1(packed))).toEqual([{name:"o",mode:"u",rows}]);
 expect(BUILD_JOURNAL_V1.rowsSuffix).toBe(".rows.br");
 const tool=Bun.which("brotli");
 if(tool){const run=Bun.spawnSync([tool,"-d","-c"],{stdin:packed});expect(run.exitCode).toBe(0);expect(Buffer.from(run.stdout).equals(plain)).toBe(true);}
});

test("a build killed after the index was kept is published by the next try without deriving, storing or indexing again, and the tree is checked against it",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT));
  const first:string[]=[],killed=createWorld(dir,{stepped:killAt("indexing",first)});
  await expect(killed.refresh()).rejects.toThrow("killed after indexing");
  expect(first).toEqual(["storing","indexing"]);
  expect((await killed.store.read())?.manifest).toBeUndefined();
  expect(journalFiles(dir).length).toBe(1);
  const second:string[]=[],again=createWorld(dir,{stepped:step=>{second.push(step);}}),result=await again.refresh();
  expect(second).toEqual(["sealing"]);
  expect(again.log.length).toBe(0);
  expect(result.published).toBe(true);expect(result.served).toBe("built");
  expect((await again.store.read())!.pointer.generation).toBe(0);
  expect(journalFiles(dir)).toEqual([]);
  const{generation:_g,membership:_m,...rest}=await again.store.assemble(result.current,{});
  expect(JSON.parse(canonicalJsonV1(rest))).toEqual(pythonGraph(dir));
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a build that fails because the volume is full retires its own journal at once, any other failure keeps it for the resume",async()=>{
 expect(diskFullFailureV1(Object.assign(new Error("x"),{code:"ENOSPC"}))).toBe(true);
 expect(diskFullFailureV1(new Error("The disk is full: partition /"))).toBe(true);
 expect(diskFullFailureV1(new Error("killed after indexing"))).toBe(false);
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT));
  const full=createWorld(dir,{stepped:step=>{if(step==="indexing")throw Object.assign(new Error("No space left on device"),{code:"ENOSPC"});}});
  await expect(full.refresh()).rejects.toThrow("No space left");
  expect(journalFiles(dir)).toEqual([]);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a sealed build whose tree changed meanwhile is published and then checked: the changed owner is derived again",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT));
  const killed=createWorld(dir,{stepped:killAt("indexing",[])});
  await expect(killed.refresh()).rejects.toThrow("killed after indexing");
  await edit(dir,1);
  const again=createWorld(dir),result=await again.refresh();
  expect(result.published).toBe(true);
  expect(again.log.flatMap(entry=>entry.full)).toEqual(["p1"]);
  const{generation:_g,membership:_m,...rest}=await again.store.assemble(result.current,{});
  expect(JSON.parse(canonicalJsonV1(rest))).toEqual(pythonGraph(dir));
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a read publishes one generation however many waves it derives, tells the host of every wave but the last, and equals the oracle",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  const world=createWorld(dir);
  await world.refresh();
  const before=(await world.store.read())!.pointer.generation;
  await edit(dir,COUNT);
  world.log.length=0;
  const told:number[]=[],published:number[]=[];
  const result=await world.refresh({published:generation=>{published.push(generation);},wave:info=>{told.push(info.done);}});
  expect(result.published).toBe(true);expect(result.computed).toBe(COUNT);
  expect((await world.store.read())!.pointer.generation-before).toBe(1);
  expect(world.log.map(entry=>entry.full.length)).toEqual([GENERATION_POLICY_V1.ownerWave,GENERATION_POLICY_V1.ownerWave,7]);
  expect(told).toEqual([GENERATION_POLICY_V1.ownerWave,GENERATION_POLICY_V1.ownerWave*2]);
  expect(published).toEqual([before+1]);
  expect(journalFiles(dir)).toEqual([]);
  const{generation:_g,membership:_m,...rest}=await world.store.assemble(result.current,{});
  expect(JSON.parse(canonicalJsonV1(rest))).toEqual(pythonGraph(dir));
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a build cut off after a wave derives only the rest on the next try, publishes one generation and equals the oracle; a build of other owners starts over",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  const controller=new AbortController();let calls=0;
  const world=createWorld(dir,{computeWrap:compute=>async(spec,signal)=>{if(++calls===2)controller.abort(new Error("memory pressure"));return compute(spec,signal);}});
  await world.refresh();calls=0;
  const before=(await world.store.read())!.pointer.generation;
  await edit(dir,COUNT);
  world.log.length=0;
  await expect(world.refresh({signal:controller.signal})).rejects.toThrow();
  expect((await world.store.read())!.pointer.generation).toBe(before);
  const finished=new Set(world.log.flatMap(entry=>entry.full).slice(0,GENERATION_POLICY_V1.ownerWave));
  expect(journalFiles(dir).length).toBe(2);
  world.log.length=0;
  const resumed=await world.refresh();
  expect(resumed.published).toBe(true);expect(resumed.computed).toBe(COUNT-GENERATION_POLICY_V1.ownerWave);
  expect(world.log.flatMap(entry=>entry.full).some(name=>finished.has(name))).toBe(false);
  expect((await world.store.read())!.pointer.generation-before).toBe(1);
  expect(journalFiles(dir)).toEqual([]);
  const{generation:_g,membership:_m,...rest}=await world.store.assemble(resumed.current,{});
  expect(JSON.parse(canonicalJsonV1(rest))).toEqual(pythonGraph(dir));
 }finally{rmSync(dir,{recursive:true,force:true});}
});

const cutOff=async(dir:string)=>{
 const controller=new AbortController();let calls=0;
 const world=createWorld(dir,{computeWrap:compute=>async(spec,signal)=>{if(++calls===2)controller.abort(new Error("memory pressure"));return compute(spec,signal);}});
 await world.refresh();calls=0;
 const before=(await world.store.read())!.pointer.generation;
 await edit(dir,COUNT);
 world.log.length=0;
 await expect(world.refresh({signal:controller.signal})).rejects.toThrow();
 const finished=new Set(world.log.flatMap(entry=>entry.full).slice(0,GENERATION_POLICY_V1.ownerWave));
 world.log.length=0;
 return{world,before,finished};
};

test("a build cut off after a wave keeps that wave when other owners are edited meanwhile: only the owners not finished and the newly edited one are derived, and the result equals the oracle",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  const{world,before,finished}=await cutOff(dir);
  await writeFile(join(dir,`pkg/p${COUNT+1}/src/index.ts`),`import "@syn/p${COUNT+2}";\nexport const waved=${COUNT+1};\n`);
  const resumed=await world.refresh();
  expect(resumed.published).toBe(true);
  expect(resumed.computed).toBe(COUNT+1-GENERATION_POLICY_V1.ownerWave);
  const again=world.log.flatMap(entry=>entry.full);
  expect(again.some(name=>finished.has(name))).toBe(false);
  expect(again).toContain("p"+(COUNT+1));
  expect((await world.store.read())!.pointer.generation-before).toBe(1);
  expect(journalFiles(dir)).toEqual([]);
  const{generation:_g,membership:_m,...rest}=await world.store.assemble(resumed.current,{});
  expect(JSON.parse(canonicalJsonV1(rest))).toEqual(pythonGraph(dir));
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a finished wave whose owner changed in the meantime is derived again, the others are kept, in one published generation",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  const{world,before,finished}=await cutOff(dir);
  const moved=[...finished][0];
  await sleep(20);await writeFile(join(dir,`pkg/${moved}/src/index.ts`),`import "@syn/p1";\nexport const moved=1;\n`);
  await writeFile(join(dir,`pkg/p${COUNT+1}/src/index.ts`),`import "@syn/p${COUNT+2}";\nexport const waved=${COUNT+1};\n`);
  const resumed=await world.refresh();
  expect(resumed.published).toBe(true);
  const again=world.log.flatMap(entry=>entry.full);
  expect(again).toContain(moved);
  const redone=again.filter(name=>finished.has(name));
  expect(redone.length).toBeGreaterThan(0);expect(redone.length).toBeLessThan(finished.size);
  expect((await world.store.read())!.pointer.generation-before).toBe(1);
  const{generation:_g,membership:_m,...rest}=await world.store.assemble(resumed.current,{});
  expect(JSON.parse(canonicalJsonV1(rest))).toEqual(pythonGraph(dir));
 }finally{rmSync(dir,{recursive:true,force:true});}
});
