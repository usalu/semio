/** 🌳️ Tests the watch roots against the language-agnostic plan fixture, a third-party gitignore oracle and real file events. */
import {afterEach,describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import gitignoreOracle from "ignore";
import {consumerListV1} from "../../🟦️.ts";
import {openWatchSetV1,planWatchRootsV1,watchLayoutAcceptsV1,watchLayoutV1,type WatchLayoutV1,type WatchEntryV1,type WatchPlanV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {requireTestToolV1} from "../../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const cases=fixture.plans as unknown as {name:string;layout:WatchLayoutV1;entries:WatchEntryV1[];plan:WatchPlanV1}[];
const sleep=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const until=async(check:()=>boolean,milliseconds=8000):Promise<boolean>=>{const end=Date.now()+milliseconds;while(Date.now()<end){if(check())return true;await sleep(25);}return check();};
const roots:string[]=[];
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const tree=(directories:readonly string[]):string=>{const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"watch-roots-"));roots.push(root);for(const directory of directories)mkdirSync(join(root,directory),{recursive:true});return root;};

describe("the plan",()=>{
 test("matches the language-agnostic fixture",()=>{for(const row of cases)expect(planWatchRootsV1(row.entries,row.layout),row.name).toEqual(row.plan);});
 test("matches the independent python oracle",()=>{
  const run=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
  expect(run.stderr).toBe("");
  expect(run.stdout.trim()).toBe(`ok ${cases.length}`);
 });
 test("leaves out exactly the directories the third-party gitignore matcher ignores",()=>{
  const layout=watchLayoutV1("replica",{".git":["refs","objects"]}),oracle=gitignoreOracle().add(layout.excluded.map(name=>`/${name}/`));
  const names=[".cache",".git","node_modules","target",".nx","dist","units","src",".github","🧰️framework"];
  const plan=planWatchRootsV1(names.map(name=>({name,directory:true})),layout),watched=new Set([...plan.shallow,...plan.recursive].map(path=>path.split("/")[0]!));
  for(const name of names)expect(watched.has(name),name).toBe(!oracle.ignores(`${name}/`));
 });
 test("the replica consumer never watches the build caches the policy names",()=>{
  const layout=watchLayoutV1("replica",{".git":["refs","objects"]}),caches=consumerListV1("replica").names;
  for(const name of [".cache","node_modules","target",".nx","dist"]){expect(caches).toContain(name);expect(layout.excluded).toContain(name);}
  expect(layout.excluded).not.toContain(".git");
 });
});

describe("acceptance",()=>{
 const accepts=watchLayoutAcceptsV1;
 test("the replica layout drops the generated folder of every ticket and nested build trees, and the other consumers drop no nested name",()=>{
  const replica=watchLayoutV1("replica");
  for(const name of ["node_modules","target",".nx",".cache","dist"])expect(replica.nested,name).toContain(name);
  expect(replica.nested).not.toContain("build");
  expect(accepts(replica,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/T/🗑️generated/fe/t1.log")).toBe(false);
  expect(accepts(replica,"🧰️framework/🔨️modules/pkg/node_modules/x/y.js")).toBe(false);
  expect(accepts(replica,"🧰️framework/🔨️modules/pkg/src/a.ts")).toBe(true);
  for(const consumer of ["nx","vite"] as const)expect(watchLayoutV1(consumer).nested).toEqual([]);
 });
 test("matches the language-agnostic vectors and the roots the watch set really opens",()=>{
  for(const row of (fixture as unknown as {accepts:{name:string;layout:WatchLayoutV1;paths:Record<string,boolean>}[]}).accepts)for(const [path,want] of Object.entries(row.paths))expect(accepts(row.layout,path),`${row.name}: ${path}`).toBe(want);
 });
});

describe("real file events",()=>{
 test("deliver the watched trees and never the generated ones",async()=>{
  const root=tree([".cache/b/d",".git/refs/heads",".git/objects/ab",".git/hooks","node_modules/x","src/deep"]),seen:string[]=[],errors:unknown[]=[];
  const set=openWatchSetV1({root,layout:watchLayoutV1("replica",{".git":["refs","objects"]}),listener:(_kind,path)=>{seen.push(path);},onError:error=>errors.push(error)});
  try{
   expect(set.roots()).toEqual(["",".git",".git/objects/**",".git/refs/**","src/**"]);
   await sleep(200);
   writeFileSync(join(root,".cache/b/d/noise"),"1");writeFileSync(join(root,"node_modules/x/noise"),"1");writeFileSync(join(root,".git/hooks/noise"),"1");
   writeFileSync(join(root,"src/deep/file.ts"),"1");writeFileSync(join(root,".git/refs/heads/main"),"1");writeFileSync(join(root,".git/index"),"1");writeFileSync(join(root,"top.md"),"1");
   expect(await until(()=>["src/deep/file.ts",".git/refs/heads/main",".git/index","top.md"].every(path=>seen.includes(path)))).toBe(true);
   await sleep(300);
   expect(seen.filter(path=>path.startsWith(".cache")||path.startsWith("node_modules")||path.startsWith(".git/hooks"))).toEqual([]);
   expect(errors).toEqual([]);
  }finally{set.close();}
 });
 test("a top-level directory that appears later is watched, and again after it was removed",async()=>{
  const root=tree(["src"]),seen:string[]=[],set=openWatchSetV1({root,layout:watchLayoutV1("replica"),listener:(_kind,path)=>{seen.push(path);},onError:error=>{throw error;}});
  try{
   await sleep(200);
   mkdirSync(join(root,"later"));
   expect(await until(()=>set.roots().includes("later/**"))).toBe(true);
   await sleep(200);
   writeFileSync(join(root,"later/a.txt"),"1");
   expect(await until(()=>seen.includes("later/a.txt"))).toBe(true);
   mkdirSync(join(root,".cache"));
   await sleep(300);
   expect(set.roots().includes(".cache/**")).toBe(false);
   rmSync(join(root,"later"),{recursive:true});
   expect(await until(()=>!set.roots().includes("later/**"))).toBe(true);
   mkdirSync(join(root,"later"));
   expect(await until(()=>set.roots().includes("later/**"))).toBe(true);
  }finally{set.close();}
 });
 test("a top-level symbolic link is never watched, at open or when it appears later",async()=>{
  const root=tree(["src"]),outside=tree(["deep"]);
  symlinkSync(outside,join(root,"linked"));
  const set=openWatchSetV1({root,layout:watchLayoutV1("replica"),listener:()=>{},onError:error=>{throw error;}});
  try{
   expect(set.roots()).toEqual(["","src/**"]);
   await sleep(200);
   symlinkSync(join(outside,"deep"),join(root,"later"));
   mkdirSync(join(root,"real"));
   expect(await until(()=>set.roots().includes("real/**"))).toBe(true);
   expect(set.roots().includes("later/**")).toBe(false);
  }finally{set.close();}
 });
 test("a failing watch is reported once and closes the set",()=>{
  const root=tree(["src"]),errors:unknown[]=[],handlers:((error:unknown)=>void)[]=[];
  const fake=((_path:string,_options:unknown,_listener:unknown)=>({on:(_event:string,handler:(error:unknown)=>void)=>{handlers.push(handler);},close:()=>{}}))as unknown as typeof import("node:fs").watch;
  const set=openWatchSetV1({root,layout:watchLayoutV1("replica"),listener:()=>{},onError:error=>errors.push(error),watchImpl:fake});
  for(const handler of handlers)handler(new Error("boom"));
  expect(errors.length).toBe(1);
  set.close();
  expect(set.roots()).toEqual([]);
 });
});
