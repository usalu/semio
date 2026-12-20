import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {acknowledgeConflictsV1,conflictHardLimitV1,conflictHashesV1,conflictLimitV1,conflictPressureV1,ConflictLedgerErrorV1,ledgerTextV1,listConflictsV1,pendingNoticeV1,publicConflictV1,publishConflictsV1,readLocalConflictsV1,readStoreConflictsV1,recordConflictStoredV1,replayConflictVectorsV1,retrieveConflictV1,type ConflictHomeV1,type LocalConflictV1} from "../🟦️.ts";
import {runReplicaCommandV1} from "../../⌨️command/🟦️.ts";
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1,type ReplicaV1} from "../../🟦️.ts";

const python=testPythonV1(),oracle=join(import.meta.dirname,"🐍️.py"),fixturePath=join(import.meta.dirname,"🧫️fixtures","🔣️.json");
const ajv=new Ajv({strict:true,allowUnionTypes:true}),scratch:string[]=[],temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`conflicts-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ledger=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Ledger"}),fixtureValidator=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
const fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0};
const sha=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");
let tick=1_700_000_000;

type Machine={options:ReplicaOptionsV1;events:ReplicaEventV1[];replica?:ReplicaV1};
const machine=(name:string,store:string):Machine=>({events:[],options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast}});
const at=(who:Machine,path:string)=>join(who.options.worktree,...path.split("/"));
function write(who:Machine,path:string,text:string):void{mkdirSync(dirname(at(who,path)),{recursive:true});writeFileSync(at(who,path),text);utimesSync(at(who,path),tick,tick++);}
async function fleet(){
 const store=temp("store"),a=machine("a",store),b=machine("b",store);
 write(a,".gitignore",".cache/\n.git/\n");
 await seedV1(a.options);await joinV1(b.options);
 for(const who of [a,b])who.replica=await openReplicaV1(who.options,event=>who.events.push(event));
 return {store,a,b};
}
const home=(who:Machine)=>({directory:who.replica!.paths.directory,storeRoot:who.options.storeRoot,originId:who.options.originId,now:Date.now});

test("the ledger rules match the fixture vectors and the independent Python oracle",()=>{
 expect(fixtureValidator(fixture)).toBe(true);
 const ours=replayConflictVectorsV1(fixture);
 expect(ours).toEqual(fixture.vectors.map(vector=>({kept:vector.kept,refused:vector.refused})));
 if(python===null)return;
 const result=Bun.spawnSync([python,"-I",oracle,"vectors",fixturePath],{stdout:"pipe",stderr:"pipe"});
 expect(result.stderr.toString()).toBe("");
 expect(JSON.parse(result.stdout.toString())).toEqual(ours);
});

const wirePath=join(import.meta.dirname,"🧫️fixtures","📝️wire.json"),wire=JSON.parse(readFileSync(wirePath,"utf8")) as {cases:{originId:string;ackedMs?:number;pressure?:{unacknowledged:number};records:(LocalConflictV1)[]}[]};

test("the ledger text is the canonical text of the independent oracle and the schema accepts it",()=>{
 expect(wire.cases.length).toBeGreaterThan(0);
 for(const kind of ["public","local"] as const){
  const records=(who:typeof wire.cases[number])=>who.records;
  const ours=wire.cases.map(who=>kind==="public"?ledgerTextV1(who.originId,records(who).map(publicConflictV1),who.ackedMs??-1,who.pressure?.unacknowledged):JSON.stringify({version:1,originId:who.originId,conflicts:records(who).map(item=>({...publicConflictV1(item),kept:item.kept}))}));
  if(kind==="public")for(const text of ours)expect(ledger(JSON.parse(text))).toBe(true);
  if(python===null)continue;
  const result=Bun.spawnSync([python,"-I",oracle,"ledger",wirePath,kind],{stdout:"pipe",stderr:"pipe"});
  expect(result.stderr.toString()).toBe("");
  expect(JSON.parse(result.stdout.toString())).toEqual(ours);
 }
});

test("a lost edit is recorded with both origins and hashes, announced, stored by hash in the store and retrievable",async()=>{
 const {store,a,b}=await fleet();
 try{
  write(a,"c.txt","base text");await publishOnceV1(a.replica!);await followOnceV1(b.replica!);
  write(a,"c.txt","A wins");write(b,"c.txt","B loses");
  await publishOnceV1(a.replica!);await followOnceV1(b.replica!);
  expect(readFileSync(at(b,"c.txt"),"utf8")).toBe("B loses");
  const event=b.events.find(item=>item.event==="held-back");
  expect(event).toMatchObject({path:"c.txt",winner:"a"});
  expect(a.events.some(item=>item.event==="held-back")).toBe(false);
  const [local]=await readLocalConflictsV1(home(b));
  expect(local).toMatchObject({path:"c.txt",loserOrigin:"a",winnerOrigin:"b",winnerOperation:"put",winnerSha256:sha("B loses"),loserSha256:sha("A wins"),baseSha256:sha("base text"),loserBytes:6,retrievable:true});
  const text=JSON.parse(readFileSync(join(store,"v1","origins","b","conflicts.json"),"utf8"));
  expect(ledger(text)).toBe(true);
  expect(await listConflictsV1(store)).toEqual(text.conflicts);
  expect(await listConflictsV1(store,"a")).toEqual([]);
  expect((await conflictHashesV1(store)).has(sha("A wins"))).toBe(true);
  const out=join(temp("out"),"lost.txt");
  expect(await retrieveConflictV1(store,sha("A wins"),out)).toBe("ok");
  expect(readFileSync(out,"utf8")).toBe("A wins");
  expect(await retrieveConflictV1(store,sha("nothing"),join(temp("out"),"x"))).toBe("missing");
 if(python!==null)expect(Bun.spawnSync([python,"-I",oracle,"sha256",out],{stdout:"pipe"}).stdout.toString().trim()).toBe(sha("A wins"));
 }finally{for(const who of [a,b])await closeReplicaV1(who.replica!);}
});

test("a repeated round does not record the same loss twice, and the notice counts until it is acknowledged",async()=>{
 const {a,b}=await fleet();
 try{
  write(a,"c.txt","base");await publishOnceV1(a.replica!);await followOnceV1(b.replica!);
  write(a,"c.txt","A wins");write(b,"c.txt","B loses");
  await publishOnceV1(a.replica!);await followOnceV1(b.replica!);await followOnceV1(b.replica!);
  expect(await readLocalConflictsV1(home(b))).toHaveLength(1);
  expect(await pendingNoticeV1(home(b))).toHaveLength(1);
  expect(await acknowledgeConflictsV1(home(b))).toBe(1);
  expect(await pendingNoticeV1(home(b))).toHaveLength(0);
  expect(await publishConflictsV1(home(b))).toMatchObject({records:1,stored:1,pending:0});
 }finally{for(const who of [a,b])await closeReplicaV1(who.replica!);}
});

test("a ledger that is damaged or names another origin reads as empty",async()=>{
 const {store,a,b}=await fleet();
 try{
  write(a,"c.txt","base");await publishOnceV1(a.replica!);await followOnceV1(b.replica!);
  write(a,"c.txt","A wins");write(b,"c.txt","B loses");
  await publishOnceV1(a.replica!);await followOnceV1(b.replica!);
  const file=join(store,"v1","origins","b","conflicts.json"),good=readFileSync(file,"utf8");
  writeFileSync(file,"{not json");expect(await readStoreConflictsV1(store,"b")).toEqual([]);
  writeFileSync(file,good.replace('"originId":"b"','"originId":"a"'));expect(await readStoreConflictsV1(store,"b")).toEqual([]);
  writeFileSync(file,good);expect(await readStoreConflictsV1(store,"b")).toHaveLength(1);
 }finally{for(const who of [a,b])await closeReplicaV1(who.replica!);}
});

test("`repo replica conflicts` lists in both languages, writes the lost bytes by hash, and `status` shows the notice until --ack",async()=>{
 const {store,a,b}=await fleet();
 try{
  write(a,"c.txt","base");await publishOnceV1(a.replica!);await followOnceV1(b.replica!);
  write(a,"c.txt","A wins");write(b,"c.txt","B loses");
  await publishOnceV1(a.replica!);await followOnceV1(b.replica!);
  await closeReplicaV1(b.replica!);b.replica=undefined;
  const run=async(args:string[],language:"en"|"de")=>{
   const lines:string[]=[],notices:string[]=[],result=await runReplicaCommandV1([...args,"--language",language],{root:b.options.worktree,environment:{},signal:new AbortController().signal,write:line=>lines.push(line),notice:line=>notices.push(line)});
   return {code:result.exitCode,lines,text:notices.join("\n")};
  };
  const common=["--worktree",b.options.worktree,"--store",store];
  expect((await run(["touch","c.txt",...common.slice(0,2)],"en")).text).toContain("repo replica conflicts");
  const english=await run(["conflicts",...common],"en"),german=await run(["conflicts",...common],"de");
  expect(english.text).toContain("c.txt: a lost against b (put)");
  expect(german.text).toContain("c.txt: a unterlag b (put)");
  expect(english.text).toContain(sha("A wins").slice(0,12));
  const listed=JSON.parse((await run(["conflicts","--json",...common],"en")).lines[0]!);expect(listed).toHaveLength(1);
  expect((await run(["conflicts","--loser","b",...common],"en")).text).toContain("No conflicts");
  expect((await run(["conflicts","--loser","a",...common],"en")).text).toContain("c.txt: a lost against b");
  const out=join(temp("shown"),"lost.txt");
  expect((await run(["conflicts","--show",sha("A wins"),"--out",out,...common],"en")).code).toBe(0);
  expect(readFileSync(out,"utf8")).toBe("A wins");
  expect((await run(["conflicts","--show",sha("zzz"),"--out",out+"2",...common],"en")).code).toBe(1);
  expect(existsSync(out+"2")).toBe(false);
  await expect(run(["conflicts","--show","nothex","--out",out,...common],"en")).rejects.toThrow();
  expect((await run(["conflicts","--ack",...common],"de")).text).toContain("1 Konflikte quittiert");
  expect((await run(["touch","c.txt",...common.slice(0,2)],"en")).text).not.toContain("repo replica conflicts");
 }finally{for(const who of [a,b])if(who.replica!==undefined)await closeReplicaV1(who.replica);}
});

const hlc1="0000000000001-000000-a",hlc2="0000000000002-000000-a";
const scratchHome=(label:string,at:number=1_700_000_000_000):ConflictHomeV1=>({directory:temp(`${label}-local`),storeRoot:temp(`${label}-store`),originId:"b",now:()=>at});
const losing=(path:string,text:string,winnerHlc:string)=>({path,loserOrigin:"b",loserSha256:sha(text),loserBytes:text.length,winnerOrigin:"a",winnerHlc,winnerOperation:"put" as const,winnerSha256:null,reason:"clash" as const,losing:{bytes:new TextEncoder().encode(text)}});
const storeLedger=(home:ConflictHomeV1)=>join(home.storeRoot,"v1","origins","b","conflicts.json");
const localLedger=(home:ConflictHomeV1)=>join(home.directory,"conflicts.json");
const preload=(home:ConflictHomeV1,count:number,at:(index:number)=>number)=>{
 mkdirSync(home.directory,{recursive:true});
 const records=Array.from({length:count},(_,index)=>({path:`p${index}.txt`,loserOrigin:"b",loserSha256:sha(`old${index}`),loserBytes:4,retrievable:false,winnerOrigin:"a",winnerHlc:`${String(index+1).padStart(13,"0")}-000000-a`,winnerOperation:"put",winnerSha256:null,atMs:at(index),kept:null}));
 writeFileSync(localLedger(home),JSON.stringify({version:1,originId:"b",conflicts:records}));
};
const failure=async(work:Promise<unknown>):Promise<ConflictLedgerErrorV1>=>{try{await work;}catch(error){if(error instanceof ConflictLedgerErrorV1)return error;throw error;}throw Error("expected a refusal");};

test("a lost edit is stored by hash, recorded locally, published and retrievable, and repeating it changes nothing",async()=>{
 const home=scratchHome("record");
 expect(await recordConflictStoredV1(home,losing("c.txt","A wins",hlc1))).toEqual({duplicate:false,unacknowledged:1,overSoftLimit:false,recovered:false});
 expect(readFileSync(join(home.storeRoot,"v1","blobs",sha("A wins").slice(0,2),sha("A wins")),"utf8")).toBe("A wins");
 const [local]=await readLocalConflictsV1(home);
 expect(local).toMatchObject({path:"c.txt",retrievable:true,reason:"clash",kept:null});
 expect(await readStoreConflictsV1(home.storeRoot,"b")).toEqual([publicConflictV1(local!)]);
 expect((await conflictHashesV1(home.storeRoot)).has(sha("A wins"))).toBe(true);
 const before=[readFileSync(localLedger(home),"utf8"),readFileSync(storeLedger(home),"utf8")];
 expect((await recordConflictStoredV1({...home,now:()=>1_800_000_000_000},losing("c.txt","A wins",hlc1))).duplicate).toBe(true);
 expect([readFileSync(localLedger(home),"utf8"),readFileSync(storeLedger(home),"utf8")]).toEqual(before);
});

test("bytes that are not the named content record nothing and store nothing",async()=>{
 const home=scratchHome("mismatch");
 const error=await failure(recordConflictStoredV1(home,{...losing("c.txt","A wins",hlc1),losing:{bytes:new TextEncoder().encode("other")}}));
 expect(error.code).toBe("mismatch");
 expect(existsSync(localLedger(home))||existsSync(storeLedger(home))).toBe(false);
 expect(existsSync(join(home.storeRoot,"v1","blobs",sha("A wins").slice(0,2),sha("A wins")))).toBe(false);
});

test("a store that cannot be written means a refusal and the same call completes once it can",async()=>{
 const home=scratchHome("down"),obstacle=join(home.storeRoot,"v1","origins","b");
 mkdirSync(dirname(obstacle),{recursive:true});writeFileSync(obstacle,"not a directory");
 expect((await failure(recordConflictStoredV1(home,losing("c.txt","A wins",hlc1)))).code).toBe("store");
 expect(await readLocalConflictsV1(home)).toHaveLength(1);
 rmSync(obstacle);
 expect((await recordConflictStoredV1(home,losing("c.txt","A wins",hlc1))).duplicate).toBe(true);
 expect(await readStoreConflictsV1(home.storeRoot,"b")).toHaveLength(1);
});

test("a torn local ledger is moved aside and rebuilt from the published copy, a missing one too, and no record is lost",async()=>{
 const home=scratchHome("torn");
 await recordConflictStoredV1({...home,now:()=>10},losing("c.txt","one",hlc1));
 await recordConflictStoredV1({...home,now:()=>20},losing("d.txt","two",hlc2));
 writeFileSync(localLedger(home),'{"version":1,"originId":"b","conflicts":[{"path":"c.t');
 const done=await recordConflictStoredV1({...home,now:()=>30},losing("e.txt","three",hlc2));
 expect(done.recovered).toBe(true);
 expect((await readLocalConflictsV1(home)).map(item=>item.path)).toEqual(["c.txt","d.txt","e.txt"]);
 const aside=readdirSync(home.directory).filter(name=>name.includes("torn-"));
 expect(aside).toHaveLength(1);
 expect(readFileSync(join(home.directory,aside[0]!),"utf8").endsWith('"path":"c.t')).toBe(true);
 rmSync(localLedger(home));
 await recordConflictStoredV1({...home,now:()=>40},losing("f.txt","four",hlc2));
 expect(await readLocalConflictsV1(home)).toHaveLength(4);
});

test("unacknowledged records are never dropped, the ledger grows and says so, the hard limit refuses and publishes the pressure",async()=>{
 const home=scratchHome("limits");
 preload(home,conflictLimitV1,index=>1_000+index);
 const grown=await recordConflictStoredV1({...home,now:()=>5_000_000},losing("new.txt","n",hlc1));
 expect([grown.unacknowledged,grown.overSoftLimit]).toEqual([conflictLimitV1+1,true]);
 expect(await readLocalConflictsV1(home)).toHaveLength(conflictLimitV1+1);
 expect(JSON.parse(readFileSync(storeLedger(home),"utf8")).pressure).toEqual({unacknowledged:conflictLimitV1+1,soft:conflictLimitV1,hard:conflictHardLimitV1,full:false});
 preload(home,conflictHardLimitV1,index=>1_000+index);
 const error=await failure(recordConflictStoredV1({...home,now:()=>5_000_001},losing("late.txt","late",hlc2)));
 expect([error.code,error.details.count,error.messageIn("de")]).toEqual(["full",conflictHardLimitV1,expect.stringContaining("5000")]);
 expect(existsSync(join(home.storeRoot,"v1","blobs",sha("late").slice(0,2),sha("late")))).toBe(false);
 expect(await readLocalConflictsV1(home)).toHaveLength(conflictHardLimitV1);
 expect((await conflictPressureV1(home.storeRoot))).toEqual([{originId:"b",pressure:{unacknowledged:conflictHardLimitV1,soft:conflictLimitV1,hard:conflictHardLimitV1,full:true}}]);
});

test("an acknowledgement is published and acknowledged records leave first past the soft limit",async()=>{
 const home=scratchHome("ack");
 preload(home,conflictLimitV1,index=>1_000+index);
 expect(await acknowledgeConflictsV1({...home,now:()=>2_000_000})).toBe(conflictLimitV1);
 expect(JSON.parse(readFileSync(storeLedger(home),"utf8")).ackedMs).toBe(2_000_000);
 const done=await recordConflictStoredV1({...home,now:()=>3_000_000},losing("new.txt","n",hlc1));
 expect([done.unacknowledged,done.overSoftLimit]).toEqual([1,false]);
 const paths=(await readLocalConflictsV1(home)).map(item=>item.path);
 expect([paths.length,paths[0],paths.at(-1)]).toEqual([conflictLimitV1,"p1.txt","new.txt"]);
});

test("the reclaim keeps the blob of a published record and the Python oracle names the same hashes",async()=>{
 const home=scratchHome("keep");
 await recordConflictStoredV1(home,losing("c.txt","A wins",hlc1));
 expect([...await conflictHashesV1(home.storeRoot)]).toEqual([sha("A wins")]);
 if(python===null)return;
 const result=Bun.spawnSync([python,"-I",oracle,"keep",storeLedger(home)],{stdout:"pipe",stderr:"pipe"});
 expect(JSON.parse(result.stdout.toString())).toEqual([sha("A wins")]);
});

test("`repo replica conflicts` lists, shows and acknowledges the records of a Rust worker in both languages, and says when its ledger is under pressure",async()=>{
 const store=temp("store"),a=machine("a",store),b=machine("b",store);
 write(a,".gitignore",".cache/\n.git/\n");
 await seedV1(a.options);await joinV1(b.options);
 const lostText="bytes a rust worker lost",lostSha=sha(lostText);
 const record={path:"deep/r.txt",loserOrigin:"r",loserSha256:lostSha,loserBytes:lostText.length,retrievable:true,winnerOrigin:"a",winnerHlc:"1700000000000-000000-a",winnerOperation:"put" as const,winnerSha256:sha("winner"),atMs:1_700_000_000_500,reason:"stale-file" as const};
 mkdirSync(join(store,"v1","origins","r"),{recursive:true});mkdirSync(join(store,"v1","blobs",lostSha.slice(0,2)),{recursive:true});
 writeFileSync(join(store,"v1","blobs",lostSha.slice(0,2),lostSha),lostText);
 writeFileSync(join(store,"v1","origins","r","conflicts.json"),ledgerTextV1("r",[record],-1,conflictLimitV1+1));
 expect(await conflictPressureV1(store)).toEqual([{originId:"r",pressure:{unacknowledged:conflictLimitV1+1,soft:conflictLimitV1,hard:conflictHardLimitV1,full:false}}]);
 const run=async(args:string[],language:"en"|"de")=>{
  const lines:string[]=[],notices:string[]=[],result=await runReplicaCommandV1([...args,"--language",language],{root:b.options.worktree,environment:{},signal:new AbortController().signal,write:line=>lines.push(line),notice:line=>notices.push(line)});
  return {code:result.exitCode,lines,text:notices.join("\n")};
 };
 const common=["--worktree",b.options.worktree,"--store",store];
 expect((await run(["conflicts",...common],"en")).text).toContain("deep/r.txt: r lost against a (put)");
 expect((await run(["conflicts",...common],"de")).text).toContain("deep/r.txt: r unterlag a (put)");
 expect(JSON.parse((await run(["conflicts","--json",...common],"en")).lines[0]!)).toEqual([record]);
 expect((await run(["conflicts","--loser","r",...common],"en")).text).toContain(lostSha.slice(0,12));
 const out=join(temp("shown"),"lost.txt");
 expect((await run(["conflicts","--show",lostSha,"--out",out,...common],"en")).code).toBe(0);
 expect(readFileSync(out,"utf8")).toBe(lostText);
 expect((await run(["conflicts","--ack",...common],"de")).text).toContain("Konflikte quittiert");
}
);
