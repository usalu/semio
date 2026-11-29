/** 🧹️ Law: the holder of the graph custody removes the build journals nothing can resume (never the journal of the running build, never one within the age, oldest first under disk pressure), journal by journal with the header last, cancellable between journals, with typed bilingual results. A Python oracle computes the same selection from the same table. */
import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import schema from"../../🧬️schema/🔣️.json";
import{GENERATION_MESSAGES_V1}from"../../🔌️load/🟨️.mjs";
import{createNodeFilePortV1}from"../../🗃️file-ports/🟨️.mjs";
import{BUILD_JOURNAL_V1,collectBuildJournalsV1,createBuildJournalV1,groupBuildJournalFilesV1,planBuildJournalCollectionV1}from"../../🔖️journal/🟨️.mjs";
import{GENERATION_POLICY_V1}from"../../🟨️.mjs";
import corpus from"./🔣️.json";

const here=dirname(fileURLToPath(import.meta.url)),python=Bun.which("python3")??Bun.which("python"),HOUR=3600000,NOW=2000000000000,key=(letter:string)=>letter.repeat(64);
const ORACLE=join(here,"🐍️.py");

test("the declared policy is the one the table states",()=>{
 const P=GENERATION_POLICY_V1;
 expect({retainMilliseconds:P.journalRetainMilliseconds,pressureRetainMilliseconds:P.journalPressureRetainMilliseconds,highBasisPoints:P.highWatermarkBasisPoints,lowBasisPoints:P.lowWatermarkBasisPoints}).toEqual(corpus.policy);
});

test("the plan matches the hand-stated table and the independent Python oracle",()=>{
 const oracle=JSON.parse(Bun.spawnSync([python!,"-I",ORACLE],{stdin:new TextEncoder().encode(JSON.stringify(corpus))}).stdout.toString());
 for(const row of corpus.cases){
  const mine=planBuildJournalCollectionV1({groups:row.groups,nowMs:corpus.nowMs,keepKey:(row as {keepKey?:string}).keepKey,...corpus.policy,volume:(row as {volume?:{totalBytes:number;freeBytes:number}}).volume,retainMilliseconds:corpus.policy.retainMilliseconds});
  expect(mine.dead.map(group=>group.key),row.id).toEqual(row.expected);
  expect(oracle[row.id].dead,row.id).toEqual(row.expected);
  expect(oracle[row.id].reason,row.id).toBe(mine.reason);
  expect(oracle[row.id].usedBasisPoints,row.id).toBe(mine.usedBasisPoints??null);
  if((row as {reason?:"age"|"pressure"}).reason!==undefined)expect(mine.reason,row.id).toBe((row as {reason:"age"|"pressure"}).reason);
 }
});

test("journal files are grouped by key with the real rows suffix and nothing else is a journal",()=>{
 const groups=groupBuildJournalFilesV1([{name:key("a")+".json",modifiedMs:5,bytes:3},{name:key("a")+".0"+BUILD_JOURNAL_V1.rowsSuffix,modifiedMs:9,bytes:7},{name:key("a")+".0.rows",modifiedMs:99,bytes:1},{name:"unrelated.txt",modifiedMs:1,bytes:1},{name:key("b")+".1"+BUILD_JOURNAL_V1.rowsSuffix,modifiedMs:2,bytes:4}]);
 expect(groups.map(group=>[group.key[0],group.files.length,group.newestMs,group.bytes])).toEqual([["a",2,9,10],["b",1,2,4]]);
});

const world=(files:readonly{letter:string;ageMs:number;rows:number;header:boolean;size?:number}[])=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"graph-collect-")),directory=join(root,BUILD_JOURNAL_V1.directory);mkdirSync(directory,{recursive:true});
 for(const row of files){
  const names=[...Array.from({length:row.rows},(_,at)=>key(row.letter)+"."+at+BUILD_JOURNAL_V1.rowsSuffix),...row.header?[key(row.letter)+".json"]:[]],time=(NOW-row.ageMs)/1000;
  for(const name of names){writeFileSync(join(directory,name),"x".repeat(row.size??10));utimesSync(join(directory,name),time,time);}
 }
 return{root,directory,left:()=>readdirSync(directory).sort(),letters:()=>[...new Set(readdirSync(directory).map(name=>name[0]))].sort()};
};
const storeOf=(root:string,overrides:Record<string,unknown>={})=>{
 const said:{key:string;fields:Record<string,string|number>}[]=[],port=createNodeFilePortV1(),removed:string[]=[];
 const fs={...port,volume:async()=>undefined,remove:async(path:string,options?:object)=>{removed.push(path.slice(path.lastIndexOf("/")+1));await port.remove(path,options);},...overrides};
 return{said,removed,store:{collectJournals:createBuildJournalV1({fs,root,manifestPath:digest=>digest,publish:async()=>undefined,settler:{},now:()=>NOW,say:(name,fields)=>said.push({key:name,fields})}).collect}};
};

test("the holder removes the dead journals, rows files first and the header last, and keeps the running build's journal and the fresh one",async()=>{
 const w=world([{letter:"a",ageMs:30*HOUR,rows:2,header:true},{letter:"b",ageMs:7*HOUR,rows:1,header:false},{letter:"e",ageMs:40*HOUR,rows:1,header:true},{letter:"f",ageMs:HOUR,rows:1,header:true}]);
 try{
  const s=storeOf(w.root),seen:{done:number;total:number}[]=[];
  const result=await s.store.collectJournals({claim:{},keepKey:key("e"),progress:row=>{seen.push({done:row.done,total:row.total});}});
  expect(result).toMatchObject({groups:2,files:4,kept:2,failed:0,cancelled:false,pressed:false,reason:"age"});
  expect(w.letters()).toEqual(["e","f"]);
  expect(s.removed.filter(name=>name.startsWith(key("a")))).toEqual([key("a")+".0.rows.br",key("a")+".1.rows.br",key("a")+".json"]);
  expect(seen).toEqual([{done:1,total:2},{done:2,total:2}]);
  expect(s.said).toEqual([{key:"journalsCollected",fields:{groups:2,files:4,megabytes:0,kept:2,used:"?"}}]);
 }finally{rmSync(w.root,{recursive:true,force:true});}
});

test("a dry run plans without removing, and without the custody nothing is removed",async()=>{
 const w=world([{letter:"a",ageMs:30*HOUR,rows:2,header:true},{letter:"e",ageMs:40*HOUR,rows:1,header:true}]);
 try{
  const s=storeOf(w.root),before=w.left();
  expect(await s.store.collectJournals({claim:{},keepKey:key("e"),dryRun:true})).toMatchObject({groups:1,files:3,dryRun:true});
  expect(s.said.map(row=>row.key)).toEqual(["journalsWouldCollect"]);
  expect(await s.store.collectJournals({keepKey:key("e")})).toBeUndefined();
  expect(w.left()).toEqual(before);expect(s.removed).toEqual([]);
 }finally{rmSync(w.root,{recursive:true,force:true});}
});

test("cancelling stops between two journals and an aborted signal throws before anything is removed",async()=>{
 const w=world([{letter:"a",ageMs:30*HOUR,rows:1,header:true},{letter:"b",ageMs:20*HOUR,rows:1,header:true},{letter:"e",ageMs:40*HOUR,rows:1,header:true}]);
 try{
  const abort=new AbortController(),s=storeOf(w.root,{remove:async(path:string)=>{await createNodeFilePortV1().remove(path);if(path.endsWith(key("a")+".json"))abort.abort(new Error("cancelled"));}});
  await expect(s.store.collectJournals({claim:{},keepKey:key("e"),signal:abort.signal})).rejects.toThrow("cancelled");
  expect(w.letters()).toEqual(["b","e"]);
  const gone=new AbortController();gone.abort(new Error("stop"));
  await expect(storeOf(w.root).store.collectJournals({claim:{},keepKey:key("e"),signal:gone.signal})).rejects.toThrow("stop");
  expect(w.letters()).toEqual(["b","e"]);
 }finally{rmSync(w.root,{recursive:true,force:true});}
});

test("under pressure the oldest journals older than the pressure age go first until the low mark; below the high mark a pressure-only call does not even list",async()=>{
 const w=world([{letter:"1",ageMs:5*HOUR,rows:1,header:true,size:15000},{letter:"2",ageMs:4*HOUR,rows:1,header:true,size:15000},{letter:"3",ageMs:3*HOUR,rows:1,header:true,size:15000},{letter:"4",ageMs:HOUR/2,rows:1,header:true,size:15000},{letter:"e",ageMs:2*HOUR,rows:1,header:true,size:15000}]);
 try{
  let listed=0;const port=createNodeFilePortV1(),calm=storeOf(w.root,{volume:async()=>({totalBytes:100000,freeBytes:50000}),list:async(directory:string)=>{listed++;return port.list(directory);}});
  expect(await calm.store.collectJournals({claim:{},keepKey:key("e"),pressureOnly:true})).toMatchObject({groups:0,pressed:false});expect(listed).toBe(0);
  const tight=storeOf(w.root,{volume:async()=>({totalBytes:200000,freeBytes:10000})});
  const result=await tight.store.collectJournals({claim:{},keepKey:key("e"),pressureOnly:true});
  expect(result).toMatchObject({pressed:true,reason:"pressure",usedBasisPoints:9500});
  expect(w.letters()).toEqual(["3","4","e"]);
  expect(tight.said[0]?.key).toBe("journalsCollected");
 }finally{rmSync(w.root,{recursive:true,force:true});}
});

test("the node file port reports the bytes of a file and the volume of a directory",async()=>{
 const w=world([{letter:"a",ageMs:HOUR,rows:1,header:true,size:123}]);
 try{
  const port=createNodeFilePortV1(),rows=await port.list(w.directory),volume=await port.volume(w.directory);
  expect(rows.map(row=>row.bytes)).toEqual([123,123]);
  expect(volume!.totalBytes).toBeGreaterThan(0);expect(volume!.freeBytes).toBeLessThanOrEqual(volume!.totalBytes);
  expect(await port.volume(join(w.root,"missing"))).toBeUndefined();
  expect(await collectBuildJournalsV1({fs:port,root:w.root,now:()=>NOW,keepKey:key("a")})).toMatchObject({groups:0});
 }finally{rmSync(w.root,{recursive:true,force:true});}
});

test("the collection texts exist in both languages and agree with the schema table",()=>{
 const table=schema.definitions.Messages.const as Record<"en"|"de",Record<string,string>>;
 for(const language of["en","de"] as const)for(const name of["journalsCollected","journalsWouldCollect"]){
  expect(table[language][name],language+" "+name).toContain("{groups}");
  expect((GENERATION_MESSAGES_V1 as Record<string,Record<string,string>>)[language]![name]).toBe(table[language][name]);
 }
 expect(table.en.journalsCollected).toContain("dead build journals");expect(table.de.journalsCollected).toContain("tote Bau-Journale");
});
