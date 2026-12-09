import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,utimesSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {acknowledgeConflictsV1,conflictHashesV1,listConflictsV1,pendingNoticeV1,publishConflictsV1,readLocalConflictsV1,readStoreConflictsV1,replayConflictVectorsV1,retrieveConflictV1} from "../🟦️.ts";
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
 expect(ours).toEqual(fixture.vectors.map(vector=>vector.kept));
 if(python===null)return;
 const result=Bun.spawnSync([python,"-I",oracle,"vectors",fixturePath],{stdout:"pipe",stderr:"pipe"});
 expect(result.stderr.toString()).toBe("");
 expect(JSON.parse(result.stdout.toString())).toEqual(ours);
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
