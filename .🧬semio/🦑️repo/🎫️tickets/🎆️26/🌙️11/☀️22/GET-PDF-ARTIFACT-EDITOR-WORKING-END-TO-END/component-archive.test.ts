import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {gzipSync} from "node:zlib";
import fixture from "./component-archive-fixture.json" with {type:"json"};
import {stripComponentNames} from "./strip-component-names.mjs";
import {selectCustodyComponent,verifiedComponentArchive} from "./component-archive.mjs";

test("component archives verify exact raw receipt before stripping",async()=>{
 const base=join(import.meta.dir,"🗑️generated");mkdirSync(base,{recursive:true});const dir=mkdtempSync(join(base,"archive-test-"));
 try{
  const bytes=Buffer.from(fixture.inputHex,"hex"),expected=Buffer.from(fixture.outputHex,"hex"),gz=gzipSync(bytes),digest=createHash("sha256").update(bytes).digest("hex"),archive=join(dir,"component.gz"),output=join(dir,"stripped.wasm"),raw=join(dir,"raw.wasm"),script=join(import.meta.dir,"strip-component-names.mjs");
  writeFileSync(raw,bytes);writeFileSync(archive,gz);
  const row={sha256:digest,stamp:{size:String(bytes.length)}};expect(await selectCustodyComponent(dir,"raw.wasm",row)).toEqual({path:raw,compressed:false,row});
  expect(await selectCustodyComponent(dir,"component",row)).toEqual({path:archive,compressed:true,row});
  await expect(selectCustodyComponent(dir,"absent",undefined)).rejects.toThrow();
  const python=Bun.spawnSync(["python3","-c","import sys,gzip,hashlib; b=gzip.decompress(open(sys.argv[1],'rb').read()); print(len(b),hashlib.sha256(b).hexdigest(),b.hex())",archive],{stdout:"pipe",stderr:"pipe"});
  expect(python.exitCode).toBe(0);expect(python.stdout.toString().trim()).toBe(bytes.length+" "+digest+" "+fixture.inputHex);
  const plain=Bun.spawnSync(["node",script,raw,output],{stdout:"pipe",stderr:"pipe"});expect(plain.exitCode).toBe(0);expect(readFileSync(output)).toEqual(expected);expect(stripComponentNames(bytes).output).toEqual(expected);rmSync(output);
  for(const name of fixture.cases){
   let path=archive,size=bytes.length,sha=digest;writeFileSync(archive,name==="truncated"?gz.subarray(0,gz.length-4):name==="malformed"?Buffer.from("bad"):gz);
   if(name==="small-size")size--;if(name==="large-size")size++;if(name==="bad-digest")sha="0".repeat(64);
   if(name==="symlink"){path=join(dir,"link.gz");symlinkSync(archive,path);}
   const run=Bun.spawnSync(["node",script,"--gzip",path,output,String(size),sha],{stdout:"pipe",stderr:"pipe"});
   if(name==="valid"){expect(run.exitCode,name).toBe(0);expect(readFileSync(output)).toEqual(expected);expect(await verifiedComponentArchive(path,{sha256:sha,stamp:{size:String(size)}},true)).toEqual(bytes);rmSync(output);}
   else{expect(run.exitCode,name).not.toBe(0);expect(existsSync(output),name).toBe(false);}
  }
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("activation drops its temporary stripped input after awaited transpilation",async()=>{
 const source=await Bun.file(new URL("./activate-connected-space.ts",import.meta.url)).text(),start=source.indexOf("const stripped ="),end=source.indexOf("rewritePreview2ShimImports",start),block=source.slice(start,end);
 expect(start).toBeGreaterThan(0);expect(block).toContain("await transpilePluginComponentModulesAsync(stripped");expect(block).toContain("finally { await rm(stripped, {force:true}); }");
});

test("materializer sends identical stripped bytes to the selected native tool for byte and path inputs",async()=>{
 const {dirname}=await import("node:path"),{loadProductFunctionsSyncV1}=await import(join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts"));
 const {pathToFileURL}=await import("node:url"),source=pathToFileURL(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts")),raw=Buffer.from(fixture.inputHex,"hex"),input=stripComponentNames(raw).output,written:Buffer[]=[],calls:string[][]=[],removed:string[]=[];
 const ports={join,dirname,readFileSync:()=>input,writeFileSync:(_:string,bytes:Uint8Array)=>written.push(Buffer.from(bytes)),rmSync:(path:string)=>removed.push(path),stripWasmDebugSectionsV1:(bytes:Uint8Array)=>bytes,
  nativeTranspileBinaryV1:()=>"/selected/tool",nativeTranspileArgsV1:(path:string)=>["transpile",path],PLUGIN_COMPONENT_IMPORT_MAPS_V1:[],captureOwnedCommandV1:async(program:string,args:string[])=>{calls.push([program,...args]);},rewriteJcoAsyncResultLiftingAt:()=>{},rewriteJcoComponentFactoryAt:()=>{}};
 const run=loadProductFunctionsSyncV1(source,["transpilePluginComponentInputAsync"],ports).transpilePluginComponentInputAsync,context={repoRoot:"/repo",mode:"prototype",environment:{},preview2VendorDir:"/vendor"};
 await run(input,"/out/module","fixture",context);await run("/original.wasm","/out/module","fixture",context);
 expect(written).toEqual([Buffer.from(fixture.outputHex,"hex"),input]);expect(calls).toEqual([["/selected/tool","transpile","/out/fixture.nodebug.wasm"],["/selected/tool","transpile","/out/fixture.nodebug.wasm"]]);expect(removed).toEqual(["/out/fixture.nodebug.wasm","/out/fixture.nodebug.wasm"]);
});
