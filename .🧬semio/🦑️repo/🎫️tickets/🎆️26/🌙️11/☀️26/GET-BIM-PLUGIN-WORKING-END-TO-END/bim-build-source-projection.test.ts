import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir,mkdtemp,rm,symlink,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { retireCheckoutSnapshotV1,verifyCheckoutProjectionV1,withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { assertBimPrivateBuildViewV1 } from "./bim-private-build-runtime.ts";
import vectors from "./bim-build-source-projection.vectors.json";

for(const row of vectors) test("build lane "+row.name,async()=>{
  using database=new Database(":memory:");
  const oracle=database.query("select (?1 in ('missing','regular') and ?2='none') as valid").get(row.output,row.drift) as {valid:number};
  expect(Boolean(oracle.valid)).toBe(row.valid);
  const directory=await mkdtemp(join(import.meta.dirname,"🗑️generated","bv-")),workspace=join(directory,"source"),lane=join(directory,"lane");
  let id:string|undefined;
  const previousCache=process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE=join(directory,"cache");
  const signal=new AbortController().signal;
  try {
    await mkdir(workspace);await mkdir(lane);await mkdir(join(lane,"node_modules"));
    await Promise.all(["original","provider","other","outside"].map(name=>mkdir(join(directory,name))));
    await writeFile(join(workspace,"model"),"model");
    await symlink(join(directory,"original"),join(workspace,"node_modules"),"junction");
    const privateAlias=join(workspace,"node_modules");
    await writeFile(join(lane,"model"),row.drift==="source"?"changed":"model");
    await symlink(join(directory,row.drift==="binding"?"other":"provider"),join(lane,"node_modules","module"),"junction");
    if(row.output==="link")await symlink(join(directory,"outside"),join(lane,"report"),"junction");
    if(row.output==="regular"||row.output==="unexpected")await writeFile(join(lane,"report"),"result");
    await withCheckoutSnapshotV1({workspace,entries:["model","node_modules"],signal,settle:false,readOnly:true},async source=>{
      id=source.id;
      const result=await verifyCheckoutProjectionV1(source.root,lane,{
        signal,bindingProjection:[{kind:"directory",path:"node_modules"},{kind:"link",path:"node_modules/module",target:join(directory,"provider")}],
        outputFiles:row.output==="regular"||row.output==="link"?["report"]:[],
      });
      expect(result.digest).toBe(source.digest);
      expect(result.ok&&result.extra.length===0).toBe(row.valid);
      await expect(verifyCheckoutProjectionV1(source.root,lane,{signal,bindingProjection:[],outputFiles:["model"]})).rejects.toThrow("overlaps");
      if(row.name==="issued projection"){
        await rm(privateAlias);
        const installed=join(directory,"provider");
        await symlink(installed,privateAlias,"junction");
        const view={workspace,source:source.root,digest:source.digest,bindings:new Map([[privateAlias,installed]]),signal};
        await assertBimPrivateBuildViewV1(view,[]);
        await writeFile(join(workspace,"report"),"native store receipt");
        await expect(assertBimPrivateBuildViewV1(view,[])).rejects.toThrow("differs");
        await assertBimPrivateBuildViewV1(view,["report"]);
        await rm(privateAlias);
        await symlink(join(directory,"other"),privateAlias,"junction");
        await expect(assertBimPrivateBuildViewV1(view,["report"])).rejects.toThrow("issued provider");
      }
    });
  } finally {
    try {if(id)await retireCheckoutSnapshotV1({workspace,id});}
    finally {
      if(previousCache===undefined)delete process.env.SEMIO_LAND_CACHE;
      else process.env.SEMIO_LAND_CACHE=previousCache;
      await rm(directory,{force:true,recursive:true});
    }
  }
});
