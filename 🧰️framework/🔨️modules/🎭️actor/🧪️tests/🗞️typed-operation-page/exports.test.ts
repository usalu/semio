import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {build} from "esbuild";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

test("wire turn public entries bundle and agree with Rust result lanes",async()=>{
 const root=process.cwd(),db=new Database(":memory:");try{
  const maximum=(db.query("select max(json_extract(value,'$.tag')) maximum from json_each(?1)").get(JSON.stringify(fixture.lanes)) as {maximum:number}).maximum;
  expect(maximum).toBe(16);const rust=readFileSync(root+"/🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🦀️.rs","utf8");expect(rust).toContain("Self::CommitWitness => 16");expect(rust).not.toContain("Self::HostReceipt");expect(rust).not.toContain("Self::HostCancel");
  await build({absWorkingDir:root,entryPoints:["./🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts","./🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🖼️wire-turn/🔖️turn-result/🟦️.ts"],bundle:true,outdir:"/virtual",packages:"external",platform:"node",format:"esm",write:false,logLevel:"silent"});
 }finally{db.close();}
});
