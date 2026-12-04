import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {link, mkdtemp, readFile, realpath, rm, writeFile} from "node:fs/promises";
import {isAbsolute, join} from "node:path";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {buildSourceClosureTextV1} from "../../🟦️.ts";
import {captureCompilerBuildSourceInventoryV1} from "../../🏗️compiler/🟦️.ts";
import {withNativeSourceSnapshotV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const executable=process.env.SEMIO_TEST_SOURCE_MATERIALIZER;
const artifacts=process.env.SEMIO_TEST_SOURCE_MATERIALIZER_ROOT;

test.skipIf(!executable||!artifacts)("native materialization is byte-identical and refuses stale source under the same phase",async()=>{
 if(!isAbsolute(executable!)||!isAbsolute(artifacts!))throw Error("Absolute native worker and source fixture root required");
 const root=await mkdtemp(join(await realpath(artifacts!),"m-"));
 try{
  for(const row of fixture.files)await writeFile(join(root,row.path),row.source);
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:source-materialization",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
   const control=createIssuedResourceControlV1(original,"test:source-materialization",5000);
   const inventory=await captureCompilerBuildSourceInventoryV1(root,fixture.entry,original,control);
   const expected=buildSourceClosureTextV1({...inventory,files:inventory.files.map(({path,sha256,imports})=>({path,sha256,base64:Buffer.from(fixture.files.find(row=>row.path===path)!.source).toString("base64"),imports}))});
   let retired="";
   expect(await withNativeSourceSnapshotV1(executable!,inventory,original,control,async receipt=>{
    retired=receipt.file;
    const bytes=await readFile(receipt.file);
    expect(bytes.toString()).toBe(expected.text);
    expect(digest(bytes)).toBe(expected.sha256);
    expect(receipt.sha256).toBe(expected.sha256);
    expect(receipt.bytes).toBe(bytes.length);
   })).toBe(true);
   await expect(readFile(retired)).rejects.toMatchObject({code:"ENOENT"});
   await writeFile(join(root,"a.json"),"null\n");
   expect(await withNativeSourceSnapshotV1(executable!,inventory,original,control,async()=>{throw Error("Stale source published");})).toBe(false);
   await writeFile(join(root,"a.json"),fixture.files[0]!.source);
   await link(join(root,"a.json"),join(root,"duplicate.json"));
   expect(await withNativeSourceSnapshotV1(executable!,inventory,original,control,async()=>{throw Error("Linked source published");})).toBe(false);
  });
 }finally{await rm(root,{force:true,recursive:true});}
},15000);
