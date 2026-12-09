/** 🔭️ Contract: a selected scope read with `sealedOnly` is the closure of its projects from the newest sealed generation through a shared reader. It never enters the builder custody, never publishes and never reads a project outside the closure; a cut that is stale inside the closure, an unknown project and a missing generation are typed refusals; a cancellation propagates; a generation published by a peer during the read does not break the read. */
import {expect,test} from "bun:test";
import {mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {loadGenerationGraphV1} from "../../🟨️.mjs";
import {applyOps,createMockHost,seed} from "../../../🧪️tests/🏃️world/🟦️.ts";

const python=testPythonV1(),here=dirname(fileURLToPath(import.meta.url));
const scratch=()=>mkdtempSync(join(realpathSync(tmpdir()),"graph-sealed-slice-")),clean=(dir:string)=>rmSync(dir,{recursive:true,force:true});
const tree=()=>{
 const files:Record<string,string>={};
 for(const[name,imports]of[["a",["@syn/b"]],["b",["@syn/c"]],["c",[]],["d",["@syn/e"]],["e",[]],["f",[]]] as [string,string[]][])files[`pkg/${name}/project.json`]=JSON.stringify({name,package:`@syn/${name}`,uses:[]}),files[`pkg/${name}/src/index.ts`]=imports.map(spec=>`import "${spec}";`).join("\n")+"\nexport const v=1;\n";
 return files;
};
const closureOf=(dir:string,start:string):string[]=>{const result=Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),dir,start]);expect(result.exitCode).toBe(0);return JSON.parse(result.stdout.toString());};
const store=(dir:string):string[]=>readdirSync(join(dir,".gen"),{recursive:true,withFileTypes:true}).filter(entry=>entry.isFile()).map(entry=>join(entry.parentPath,entry.name).slice(dir.length)+":"+readFileSync(join(entry.parentPath,entry.name)).length).sort();
const selection=(project:string)=>({kind:"tasks" as const,tasks:[{project,target:"build"}]});
const sealed=(project:string)=>({policy:"fresh" as const,sealedOnly:true as const,selection:selection(project),slice:{selection:selection(project),roots:[project]}});

test("the closure of one project is read from the sealed generation by a shared reader alone and equals the independent model",async()=>{
 const dir=scratch();
 try{
  await seed(dir,tree());
  await loadGenerationGraphV1(createMockHost(dir).host);
  const mock=createMockHost(dir),before=mock.log.length,answer=(await loadGenerationGraphV1(mock.host,sealed("a"))).graph as any;
  expect(Object.keys(answer.projects).sort()).toEqual(closureOf(dir,"a"));
  expect(mock.events).toEqual(["shared"]);expect(mock.log.length).toBe(before);expect(mock.expanded).toEqual([["a","b","c"]]);
  expect(answer.admission.selection).toEqual(selection("a"));
  const leaf=(await loadGenerationGraphV1(createMockHost(dir).host,sealed("e"))).graph as any;
  expect(Object.keys(leaf.projects).sort()).toEqual(closureOf(dir,"e"));
 }finally{clean(dir);}
},60000);

test("an edit outside the closure leaves the cut valid and an edit inside the closure refuses without building or publishing",async()=>{
 const dir=scratch();
 try{
  await seed(dir,tree());
  await loadGenerationGraphV1(createMockHost(dir).host);
  await applyOps(dir,[{op:"write",path:"pkg/f/src/index.ts",content:"export const other=2;\n"}]);
  const outside=createMockHost(dir),served=(await loadGenerationGraphV1(outside.host,sealed("a"))).graph as any;
  expect(Object.keys(served.projects).sort()).toEqual(closureOf(dir,"a"));expect(outside.events).toEqual(["shared"]);expect(outside.log).toEqual([]);
  await applyOps(dir,[{op:"write",path:"pkg/c/src/index.ts",content:"export const v=2;\n"}]);
  const sealedBefore=store(dir),inside=createMockHost(dir),refusal=await loadGenerationGraphV1(inside.host,sealed("a")).then(()=>undefined,error=>error as Error&{code?:string});
  expect(refusal?.code).toBe("GENERATION_NONE_SEALED");expect(refusal!.message).toContain("a");
  expect(inside.events).toEqual(["shared"]);expect(inside.log).toEqual([]);expect(store(dir)).toEqual(sealedBefore);
  const sibling=(await loadGenerationGraphV1(createMockHost(dir).host,sealed("e"))).graph as any;
  expect(Object.keys(sibling.projects).sort()).toEqual(closureOf(dir,"e"));
 }finally{clean(dir);}
},60000);

test("an unknown project and a missing generation are typed refusals that start no builder",async()=>{
 const dir=scratch();
 try{
  await seed(dir,tree());
  const none=createMockHost(dir),missing=await loadGenerationGraphV1(none.host,sealed("a")).then(()=>undefined,error=>error as Error&{code?:string});
  expect(missing?.code).toBe("GENERATION_NONE_SEALED");expect(none.events).toEqual(["shared"]);expect(none.log).toEqual([]);
  await loadGenerationGraphV1(createMockHost(dir).host);
  const unknown=createMockHost(dir),refusal=await loadGenerationGraphV1(unknown.host,sealed("zz")).then(()=>undefined,error=>error as Error&{code?:string});
  expect(refusal?.code).toBe("GENERATION_UNKNOWN_OWNER");expect(unknown.events).toEqual(["shared"]);expect(unknown.log).toEqual([]);
 }finally{clean(dir);}
},60000);

test("a cancelled read stops with the abort reason and starts nothing",async()=>{
 const dir=scratch();
 try{
  await seed(dir,tree());
  await loadGenerationGraphV1(createMockHost(dir).host);
  const controller=new AbortController(),reason=new Error("cancelled by the caller"),mock=createMockHost(dir,{signal:controller.signal});
  controller.abort(reason);
  await expect(loadGenerationGraphV1(mock.host,sealed("a"))).rejects.toThrow("cancelled by the caller");
  expect(mock.log).toEqual([]);expect(mock.events.includes("builder:held")).toBe(false);
 }finally{clean(dir);}
},60000);

test("a generation a peer publishes during the read neither breaks the read nor enters it",async()=>{
 const dir=scratch();
 try{
  await seed(dir,tree());
  await loadGenerationGraphV1(createMockHost(dir).host);
  const mock=createMockHost(dir),peer=createMockHost(dir),membership=mock.host.membership;let published=false;
  mock.host.membership=async(...input:Parameters<typeof membership>)=>{
   const live=await membership(...input);
   if(!published){published=true;await applyOps(dir,[{op:"write",path:"pkg/f/src/index.ts",content:"export const peer=3;\n"}]);await loadGenerationGraphV1(peer.host);}
   return live;
  };
  const answer=(await loadGenerationGraphV1(mock.host,sealed("a"))).graph as any;
  expect(Object.keys(answer.projects).sort()).toEqual(closureOf(dir,"a"));expect(mock.log).toEqual([]);expect(mock.events).toEqual(["shared"]);expect(peer.log.length).toBe(1);
 }finally{clean(dir);}
},60000);
