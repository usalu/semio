import {afterEach,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,normalize} from "node:path";
import fixture from "./snapshot-missing-import-hints.json" with {type:"json"};
import {settleModuleCutV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧱️module-cut/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧱️module-cut/🧬️schema/🔣️.json" with {type:"json"};

const generated=join(import.meta.dir,"🗑️generated"),policy=schema.definitions.Policy.const;
const temporary:string[]=[];
afterEach(()=>{for(const root of temporary.splice(0))rmSync(root,{recursive:true,force:true});});

test("reacquisition names only distinct existing in-root import targets",async()=>{
  const root=mkdtempSync(join(generated,"cut-hints-")),liveRoot=join(root,"source","live"),snapshotRoot=join(root,"frozen","cut"),directory=policy.directories[1]!;
  temporary.push(root);
  const source=new Map<string,string[]>();
  const write=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
  for(const row of fixture.imports){
    const lines=source.get(row.importer)??[];
    lines.push(`import ${JSON.stringify(row.specifier)};`);
    source.set(row.importer,lines);
    if(row.live)write(normalize(join(liveRoot,directory,row.specifier)),"{}");
  }
  for(const [name,lines] of source)write(join(snapshotRoot,directory,name),lines.join("\n"));
  const repaired=join(root,"repaired");mkdirSync(repaired);
  let time=0;
  const attempts:unknown[]=[];
  const result=await settleModuleCutV1({
    receipt:{liveRoot,snapshotRoot},newestChange:()=>({atMs:-Infinity,path:""}),now:()=>time,
    sleep:async milliseconds=>{time+=milliseconds;},
    reacquire:async (...args)=>{attempts.push(args[0]);return {liveRoot,snapshotRoot:repaired};}
  });
  expect(result.snapshotRoot).toBe(repaired);
  expect(attempts).toEqual([fixture.expectedSuffixes.map(suffix=>directory+"/"+suffix)]);
});

test("a genuinely missing target waits only to the authored refusal",async()=>{
  const root=mkdtempSync(join(generated,"cut-hints-")),liveRoot=join(root,"live"),snapshotRoot=join(root,"cut"),directory=policy.directories[1]!;
  temporary.push(root);
  mkdirSync(join(snapshotRoot,directory),{recursive:true});
  mkdirSync(join(liveRoot,directory),{recursive:true});
  writeFileSync(join(snapshotRoot,directory,"entry.ts"),'import "./missing.json";');
  let time=0;
  const attempts:unknown[]=[];
  await expect(settleModuleCutV1({
    receipt:{liveRoot,snapshotRoot},newestChange:()=>({atMs:-Infinity,path:""}),now:()=>time,
    sleep:async milliseconds=>{time+=milliseconds;},
    reacquire:async (...args)=>{attempts.push(args[0]);}
  })).rejects.toMatchObject({code:policy.code});
  expect(time).toBe(policy.maximumWaitMilliseconds);
  expect(attempts).toHaveLength(policy.maximumWaitMilliseconds/policy.pauseMilliseconds);
  expect(attempts.every(paths=>Array.isArray(paths)&&paths.length===0)).toBe(true);
});

test("cancellation during the wait prevents another capture",async()=>{
  const root=mkdtempSync(join(generated,"cut-hints-")),directory=policy.directories[1]!;
  temporary.push(root);
  mkdirSync(join(root,directory),{recursive:true});
  writeFileSync(join(root,directory,"entry.ts"),'import "./missing.json";');
  const controller=new AbortController(),failure=new Error("fixture cancellation");
  let captures=0;
  await expect(settleModuleCutV1({
    receipt:{liveRoot:root,snapshotRoot:root},newestChange:()=>({atMs:-Infinity,path:""}),signal:controller.signal,
    sleep:async()=>controller.abort(failure),
    reacquire:async()=>{captures++;}
  })).rejects.toBe(failure);
  expect(captures).toBe(0);
});
