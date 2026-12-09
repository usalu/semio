import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {lstat,mkdir,readFile,readdir,rm,writeFile} from "node:fs/promises";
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
 const args=["cache","gc","--area=unit-cache","--language=en"];
 const collect=()=>workspace.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"cache:private-cold-gc",0);
  await withRepositoryCommandDiagnosticsV1(root,original,control,phase=>runCacheLedgerV1(root,args.slice(1),original,phase));
 },{owner:"private-cold-cargo-gc",maximumElapsedMilliseconds:45000,arguments:args});
 const names=async(path:string)=>await readdir(path).then(rows=>rows.sort(),error=>{
  if(error.code==="ENOENT")return null;
  throw error;
 });
 try{
  for(const row of fixture.cases){
   if(row.kind!=="absent")await mkdir(mount,{recursive:true});
   if(row.kind==="unpublished")await writeFile(receipt,"{}",{flag:"wx"});
   await collect();
   expect(await names(partition),row.kind).toEqual(row.partitionAfter);
   expect(await names(mount),row.kind).toEqual(row.mountAfter);
   expect(await lstat(join(mount,"u/k")).then(()=>false,error=>error.code==="ENOENT"),row.kind).toBe(true);
   if(row.kind==="unpublished")expect(await readFile(receipt,"utf8")).toBe("{}");
  }
 }finally{
  await rm(receipt,{force:true});
  await rm(mount,{recursive:true,force:true});
 }
},150000);

/** 🔁️ A published image receipt names the device of the boot it was written in; the cargo gc stage re-attests it against the current mount like every other reader instead of refusing a rebooted image forever.
 * @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📸️observation/🧪️tests/🟦️.ts */
test("the cargo gc stage reads the rust image receipt through the reboot-aware mounted capture",()=>{
 const command=readFileSync(new URL("../../⌨️command/🟦️.ts",import.meta.url),"utf8");
 expect(command).toContain("await captureMountedNativeImagePublicationV1(");
 expect(command).not.toContain("captureObservedNativeImagePublicationV1");
});
