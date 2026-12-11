/** 🧪️ Contract: a replica holds back the module whose export set lost a name another module still imports (or whose relative import has no target), never blocks an unrelated file, releases the module the moment the change set is consistent again, and publishes it after the bound with a bilingual finding that names the importer.
 * @see ../🧬️schema/🔣️.json `Policy` */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {closeReplicaV1,followOnceV1,openReplicaV1,publishOnceV1,type ReplicaEventV1,type ReplicaV1} from "../../🟦️.ts";
import {moduleFindingsV1} from "../🔗️replica/🟦️.ts";
import {MODULE_HOLD_POLICY_V1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-module-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

async function world(){
 const store=temp("store"),clock={now:Date.now()},events:ReplicaEventV1[]=[],roots={source:temp("source"),apply:temp("apply")};
 const open=(worktree:string,originId:string,sink:(event:ReplicaEventV1)=>void=()=>{}):Promise<ReplicaV1>=>openReplicaV1({worktree,storeRoot:store,originId,groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>clock.now},sink);
 const source=await open(roots.source,"source",event=>events.push(event)),apply=await open(roots.apply,"apply");
 const write=(name:string,text:string):void=>{mkdirSync(join(roots.source,name,".."),{recursive:true});writeFileSync(join(roots.source,name),text);clock.now+=1000;};
 const read=(name:string):string|undefined=>{try{return readFileSync(join(roots.apply,name),"utf8");}catch{return undefined;}};
 const settle=async():Promise<Awaited<ReturnType<typeof publishOnceV1>>>=>{const result=await publishOnceV1(source);await followOnceV1(apply);return result;};
 return {source,roots,events,clock,write,read,settle,close:async()=>{await closeReplicaV1(source);await closeReplicaV1(apply);}};
}

test("a half-finished export removal is held, an unrelated file is not blocked, the fixed change set releases it at once, and the bound publishes it with a finding",async()=>{
 const {source,events,clock,write,read,settle,close}=await world();
 try{
  write("pkg/lib.ts","export const keep=1;export const gone=2;\n");
  write("pkg/user.ts","import {gone} from \"./lib.ts\";\nexport const used=gone;\n");
  await settle();
  expect(read("pkg/lib.ts")).toContain("gone");
  write("pkg/lib.ts","export const keep=1;\n");
  write("pkg/other.ts","export const other=1;\n");
  const held=await settle();
  expect(held.retry).toContain("pkg/lib.ts");
  expect(read("pkg/lib.ts")).toContain("gone");
  expect(read("pkg/other.ts")).toBe("export const other=1;\n");
  const finding=events.find(event=>event.event==="module-held");
  expect(finding?.path).toBe("pkg/lib.ts");
  expect(finding?.message).toContain("pkg/user.ts");
  expect(finding?.message).toContain(" / ");
  await settle();
  expect(events.filter(event=>event.event==="module-held").length).toBe(1);
  write("pkg/user.ts","import {keep} from \"./lib.ts\";\nexport const used=keep;\n");
  await settle();
  expect(read("pkg/lib.ts")).toBe("export const keep=1;\n");
  expect(moduleFindingsV1(source)).toEqual([]);

  write("pkg/lib.ts","export const other2=1;\n");
  await settle();
  expect(read("pkg/lib.ts")).toBe("export const keep=1;\n");
  clock.now+=MODULE_HOLD_POLICY_V1.holdMilliseconds+1;
  await settle();
  expect(read("pkg/lib.ts")).toBe("export const other2=1;\n");
  const [bound]=moduleFindingsV1(source);
  expect(bound?.kind).toBe("module-inconsistent");
  expect(bound?.sample).toEqual(["pkg/lib.ts","pkg/user.ts"]);
  expect(bound?.en).toContain("pkg/user.ts");
  expect(bound?.de).toContain("pkg/user.ts");
  expect(events.some(event=>event.event==="module-forced"&&event.path==="pkg/lib.ts")).toBe(true);
 }finally{await close();}
});

test("a module that imports a target that does not exist yet is held until the target is written",async()=>{
 const {events,write,read,settle,close}=await world();
 try{
  write("app/main.ts","import {a} from \"./later.ts\";\nexport const b=a;\n");
  write("app/free.ts","export const free=1;\n");
  await settle();
  expect(read("app/main.ts")).toBeUndefined();
  expect(read("app/free.ts")).toBe("export const free=1;\n");
  expect(events.find(event=>event.event==="module-held")?.reason).toBe("missing-import");
  write("app/later.ts","export const a=1;\n");
  await settle();
  expect(read("app/main.ts")).toContain("later.ts");
  expect(read("app/later.ts")).toBe("export const a=1;\n");
 }finally{await close();}
});

test("the delete of a module that another module still imports is held until the importer is fixed",async()=>{
 const {roots,events,write,read,settle,close}=await world();
 try{
  write("pkg/lib.ts","export const keep=1;\n");
  write("pkg/user.ts","import {keep} from \"./lib.ts\";\nexport const used=keep;\n");
  await settle();
  expect(read("pkg/lib.ts")).toBe("export const keep=1;\n");
  rmSync(join(roots.source,"pkg/lib.ts"));
  const held=await settle();
  expect(held.retry).toContain("pkg/lib.ts");
  expect(read("pkg/lib.ts")).toBe("export const keep=1;\n");
  expect(events.find(event=>event.event==="module-held"&&event.reason==="deleted-module")?.message).toContain("pkg/user.ts");
  write("pkg/user.ts","export const used=1;\n");
  await settle();
  expect(read("pkg/lib.ts")).toBeUndefined();
 }finally{await close();}
});

test("a file that does not parse is held until it parses, whatever its kind, and published with a finding after the bound",async()=>{
 const {source,events,clock,write,read,settle,close}=await world();
 try{
  write("pkg/ok.ts","export const ok=(1+2);\n");
  write("pkg/data.json","{\"a\":[1,2}\n");
  write("pkg/lib.rs","fn main(){\n");
  write("pkg/broken.ts","export const a=(1+2;\n");
  const held=await settle();
  expect(read("pkg/ok.ts")).toBe("export const ok=(1+2);\n");
  for(const name of ["pkg/data.json","pkg/lib.rs","pkg/broken.ts"]){expect(read(name),name).toBeUndefined();expect(held.retry).toContain(name);}
  const found=events.filter(event=>event.event==="module-held"&&event.reason==="syntax-error");
  expect(found.map(event=>event.path).sort()).toEqual(["pkg/broken.ts","pkg/data.json","pkg/lib.rs"]);
  expect(found.find(event=>event.path==="pkg/broken.ts")?.message).toContain("unclosed-delimiter ( at 1:16");
  write("pkg/broken.ts","export const a=(1+2);\n");
  write("pkg/data.json","{\"a\":[1,2]}\n");
  await settle();
  expect(read("pkg/broken.ts")).toBe("export const a=(1+2);\n");
  expect(read("pkg/data.json")).toBe("{\"a\":[1,2]}\n");
  expect(read("pkg/lib.rs")).toBeUndefined();
  clock.now+=MODULE_HOLD_POLICY_V1.holdMilliseconds+1;
  await settle();
  expect(read("pkg/lib.rs")).toBe("fn main(){\n");
  const finding=moduleFindingsV1(source).find(row=>row.sample[0]==="pkg/lib.rs");
  expect(finding?.reason).toBe("syntax-error");
  expect(finding?.en).toContain("unclosed-delimiter { at 1:10");
  expect(finding?.de).toContain("Syntaxfehler");
 }finally{await close();}
});
