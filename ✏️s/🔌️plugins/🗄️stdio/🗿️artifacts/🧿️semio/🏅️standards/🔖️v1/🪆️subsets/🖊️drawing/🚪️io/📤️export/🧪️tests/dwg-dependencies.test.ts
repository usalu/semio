/** 🖊️ The DWG serializer imports only directly declared packages with their actual public types. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname,resolve,join} from "node:path";
import cases from "./🔣️dwg-dependencies.json" with {type:"json"};

const parse=(path:string)=>Bun.TOML.parse(readFileSync(path,"utf8")) as any;
test("DWG serializer imports are direct dependencies resolving to their public types",()=>{
 const serializer=readFileSync(new URL("../🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs",import.meta.url),"utf8");
 const manifest=resolve(import.meta.dir,"../📦️packages/🦀️rust/Cargo.toml"),packageDir=dirname(manifest),workspace=resolve(packageDir,"../../../../../../../.."),owner=parse(manifest),root=parse(join(workspace,"Cargo.toml")),lock=parse(join(workspace,"Cargo.lock"));
 const deps=owner.dependencies as Record<string,{workspace?:boolean}>,resolved=root.workspace.dependencies as Record<string,{path:string}>,locked=(lock.package as {name:string;dependencies?:string[]}[]).find(row=>row.name===owner.package.name);
 expect(locked).toBeDefined();
 const db=new Database(":memory:");
 try{
  const imports=[...serializer.matchAll(/^use (semio_s_artifact_stdio_dwg_snapshot_objects(?:_entities)?)::(DwgLogicalObjectBody|DwgEntityBody);$/gmu)].map(row=>({crate:row[1]!.replaceAll("_","-"),symbol:row[2]}));
  const oracle=db.query(`SELECT json_extract(value,'$.crate') crate,json_extract(value,'$.symbol') symbol FROM json_each(?1) WHERE json_extract(?2,'$."'||json_extract(value,'$.crate')||'".workspace')=1 ORDER BY crate`).all(JSON.stringify(imports),JSON.stringify(deps));
  expect(oracle).toEqual([...cases].sort((a,b)=>a.crate.localeCompare(b.crate)));
  expect(imports).toEqual(cases);
  for(const row of cases){
   expect(deps[row.crate]?.workspace,row.crate).toBe(true);
   expect(locked?.dependencies?.includes(row.crate),row.crate).toBe(true);
   const target=resolve(workspace,resolved[row.crate]!.path),targetManifest=parse(join(target,"Cargo.toml"));
   expect(targetManifest.package.name).toBe(row.crate);
   const typeSource=readFileSync(resolve(target,targetManifest.lib.path),"utf8");
   expect(typeSource).toMatch(new RegExp("\\bpub\\s+enum\\s+"+row.symbol+"\\b"));
  }
 }finally{db.close();}
});
