import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🧪️factory-owners.json";
import {playgroundFactoryOwnersV1} from "./🧩️factory-owners.mjs";
import {wire,collectPlaygroundCatalog,playgroundComponentScanV1} from "./🟨️.mjs";

test("declared factory slots preserve only their canonical playground owner", () => {
 const db = new Database(":memory:");
 try { for (const row of fixture.cases) {
  const catalog={}, owner={path:"pdf/owner/Cargo.toml",buildCatalog:catalog,manifest:{package:{name:"pdf-owner",metadata:{component:{package:"semio:pdf"},semio:{role:"hub","component-kind":"plugin",playground:[{variant:"pdf"}],"factory-shards":[{package:"pdf-shard",manifest:"pdf/shard/Cargo.toml",component:"pdf-shard",apps:["pdf#editor"]}]}}}}};
  const shard={path:"pdf/shard/Cargo.toml",buildCatalog:catalog,manifest:{package:{name:"pdf-shard",metadata:{component:{package:"semio:pdf"},semio:{role:"hub","component-kind":"plugin"}}},lib:{"crate-type":["cdylib"]}}};
  const candidates:any[]=[owner,shard], semio=shard.manifest.package.metadata.semio as any;
  if(row.mutation==="reverse")candidates.reverse();
  if(row.mutation==="unrelated")shard.path="other/Cargo.toml";
  if(row.mutation==="package")shard.manifest.package.name="foreign";
  if(row.mutation==="role")semio.role="foreign";
  if(row.mutation==="kind")semio["component-kind"]="extension";
  if(row.mutation==="missing")candidates.push({...shard,path:"other/Cargo.toml"});
  if(row.mutation==="playground")semio.playground=[{variant:"impostor"}];
  if(row.mutation==="lib")shard.manifest.lib["crate-type"]=["rlib"];
  if(row.mutation==="publication")shard.buildCatalog={};
  const oracle=Boolean((db.query("select ? in ('none','reverse')").values(row.mutation)[0] as unknown[])[0]);
  expect(oracle,row.id).toBe(row.accepted);
  if(oracle)expect(playgroundFactoryOwnersV1(candidates),row.id).toEqual([owner]);
  else expect(()=>playgroundFactoryOwnersV1(candidates),row.id).toThrow();
 }} finally {db.close();}
});

test("the authored PDF owner retains all three exact factory shards", () => {
 const path="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml", catalog={};
 const manifest:any=Bun.TOML.parse(readFileSync(path,"utf8"));
 const rows=manifest.package.metadata.semio["factory-shards"];
 expect(rows).toHaveLength(3);
 const owner={path,manifest,buildCatalog:catalog};
 const shards=rows.map((row:any)=>({path:row.manifest,manifest:Bun.TOML.parse(readFileSync(row.manifest,"utf8")),buildCatalog:catalog}));
 expect(playgroundFactoryOwnersV1([shards[2],owner,shards[0],shards[1]])).toEqual([owner]);
});

test("both collectors retain the real PDF owner and its playground rows", async () => {
 const path="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml";
 const manifest:any=Bun.TOML.parse(readFileSync(path,"utf8"));
 const paths=[...manifest.package.metadata.semio["factory-shards"].map((row:any)=>row.manifest),path];
 const catalog=[{publication:{contributions:[{packageRoots:["🌎️hub/🧩️compositions"]}]}}];
 wire({coordinates:{POLICY:{generatedDirectories:[]},buildPath:(value:string)=>value,PROJECT_BASENAME:"📋️project.json"},nativeManifests:{readToml:(value:string)=>Bun.TOML.parse(readFileSync(value,"utf8"))},targetPolicy:{},bootstrap:{},sourceAnalyses:{}} as any);
 const rows=collectPlaygroundCatalog(paths,process.cwd(),catalog);
 const scan=await playgroundComponentScanV1(paths,process.cwd(),catalog,async()=>{});
 expect(rows).toEqual(scan.playgrounds);
 expect(rows.length).toBe(manifest.package.metadata.semio.playground.length);
 expect(rows.every((row:any)=>row.pluginId==="stdio-pdf" && row.cratePath===path.slice(0,-"/Cargo.toml".length))).toBe(true);
 expect(scan.components.get("stdio-pdf").cratePath).toBe(path.slice(0,-"/Cargo.toml".length));
});
