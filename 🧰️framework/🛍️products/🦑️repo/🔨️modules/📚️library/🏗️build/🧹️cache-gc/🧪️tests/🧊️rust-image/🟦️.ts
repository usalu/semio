import {expect,test} from "bun:test";
import {lstat,mkdir,readFile,readdir,writeFile} from "node:fs/promises";
import {join} from "node:path";
import Ajv from "ajv";
import {privateRepositoryWorkspaceV1} from "../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRepositoryCommandDiagnosticsV1} from "../../../⌨️command/📥️context/🟦️.ts";
import {runCacheLedgerV1} from "../../⌨️command/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./📋️schema.json" with {type:"json"};

test("Cargo cache GC preserves unowned Rust mount placeholders",async()=>{
 expect(new Ajv({strict:true,allowUnionTypes:true}).compile(schema)(fixture)).toBe(true);
 const workspace=await privateRepositoryWorkspaceV1("store"),root=workspace.root;
 const partition=join(root,".cache/b/r"),mount=join(partition,"m"),receipt=join(partition,"image.json");
 const args=["cache","gc","--area=unit-cache","--lang=en"];
 const collect=()=>workspace.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"cache:private-cold-gc",0);
  await withRepositoryCommandDiagnosticsV1(root,original,control,phase=>runCacheLedgerV1(root,args.slice(1),original,phase));
 },{owner:"private-cold-cargo-gc",maximumElapsedMilliseconds:45000,arguments:args});
 const names=async(path:string)=>await readdir(path).then(rows=>rows.sort(),error=>{
  if(error.code==="ENOENT")return null;
  throw error;
 });
 for(const row of fixture.cases){
  if(row.kind!=="absent")await mkdir(mount,{recursive:true});
  if(row.kind==="unpublished")await writeFile(receipt,"{}",{flag:"wx"});
  await collect();
  expect(await names(partition),row.kind).toEqual(row.partitionAfter);
  expect(await names(mount),row.kind).toEqual(row.mountAfter);
  expect(await lstat(join(mount,"u/k")).then(()=>false,error=>error.code==="ENOENT"),row.kind).toBe(true);
  if(row.kind==="unpublished")expect(await readFile(receipt,"utf8")).toBe("{}");
 }
},150000);
