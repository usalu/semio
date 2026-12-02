/** 🧭️ The Nx startup guard accepts only the machine-owned cache namespace for the watched workspace. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import * as path from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import fixture from "./🔣️.json";

const patch=readFileSync(new URL("../../nx@23.2.0.patch",import.meta.url),"utf8");
const hunk=patch.split("diff --git a/dist/src/utils/cache-directory.js")[1]?.split("diff --git ")[0]??"";
const body=hunk.split("\n").filter(line=>line.startsWith("+")&&!line.startsWith("+++")).map(line=>line.slice(1)).join("\n");
const guard=new Function("path_1","process","absolutePath","root","cacheDirectory",body+";return true;");

for(const row of fixture.cases)test(row.name,()=>{
 const prior=process.env.SEMIO_MACHINE_STATE_DIRECTORY,root=path.resolve(row.root),state=row.state?.startsWith("/")?path.resolve(row.state):row.state;
 if(state===null)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
 try{
  const cache=machinePathV1(root,".cache/b/r/m/nx/artifacts"),owned=path.dirname(path.dirname(cache)),environment={SEMIO_MACHINE_STATE_DIRECTORY:state??undefined,SEMIO_NX_FIXED_STORAGE:row.bad==="owned"?owned+"-wrong":owned,NX_CACHE_DIRECTORY:row.bad==="cache"?cache+"-wrong":cache};
  const run=()=>guard(path,{env:environment},(root:string,value:string)=>path.isAbsolute(value)?value:path.join(root,value),root,".cache/b/r/m/nx/artifacts");
  if(row.accepted)expect(run()).toBe(true);else expect(run).toThrow("Original bounded Nx namespace required");
 }finally{if(prior===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=prior;}
});
