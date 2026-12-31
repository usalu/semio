import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir,mkdtemp,realpath,rm,symlink,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { bindBimBuildLaneV1 } from "./bim-build-dependency-projection.ts";
import vectors from "./bim-build-dependency-projection.vectors.json";

for(const row of vectors) test("build binding "+row.name,async()=>{
  using database=new Database(":memory:");
  expect(Boolean(database.query("select (?1='exact') as valid").get(row.issue).valid)).toBe(row.valid);
  const work=await realpath(await mkdtemp(join(import.meta.dirname,"🗑️generated","bd-")));
  const workspace=join(work,"w"),lane=join(work,"l"),provider=join(work,"p"),copy=join(work,"d");
  try{
    await Promise.all([join(workspace,"source"),join(lane,"source"),join(provider,"third"),join(copy,"third")].map(path=>mkdir(path,{recursive:true})));
    await writeFile(join(lane,"source","index.js"),"export const lane = true;");
    await symlink(join(workspace,"source"),join(provider,"first"),"junction");
    const link=join(workspace,"node_modules");
    await symlink(provider,link,"junction");
    const bindings=new Map([[row.issue==="foreign"?join(lane,"node_modules"):link,row.issue==="changed"?copy:provider]]);
    const expected=new Map(row.issue==="unknown"?[]:[["node_modules/first","source"]]);
    const call=()=>bindBimBuildLaneV1({workspace,lane,bindings,relocations:new Map([[provider,copy]]),
      oldLinks:["node_modules","source/node_modules"],firstParty:async()=>expected,signal:new AbortController().signal});
    if(!row.valid){await expect(call()).rejects.toThrow();return;}
    const projection=await call();
    expect(projection.map(x=>[x.kind,x.path]).sort()).toEqual([["directory","node_modules"],["link","node_modules/first"],
      ["link","node_modules/third"],["removed","source/node_modules"]].sort());
    expect(await realpath(join(lane,"node_modules","first"))).toBe(join(lane,"source"));
    expect(await realpath(join(lane,"node_modules","third"))).toBe(join(copy,"third"));
  }finally{await rm(work,{recursive:true,force:true});}
});
