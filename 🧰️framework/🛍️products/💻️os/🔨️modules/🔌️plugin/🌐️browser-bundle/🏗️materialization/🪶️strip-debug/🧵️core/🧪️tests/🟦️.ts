import {expect,test} from "bun:test";
import {mkdtemp,readFile,rm,writeFile,readdir} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import binaryen from "binaryen";
import cases from "./🔣️.json";
import {stripCoreMetadataV1} from "../🟦️.ts";
import {pluginWasmOptToolV1} from "../../../🪶️wasm-opt/🟦️.ts";

const integer=(n:number)=>{const a:number[]=[];do{const b=n%128;n=Math.floor(n/128);a.push(b|(n?128:0));}while(n);return a;};
const custom=(name:string,body:number[]=[])=>{const bytes=[...integer(Buffer.byteLength(name)),...Buffer.from(name),...body];return [0,...integer(bytes.length),...bytes];};
const header=[0,97,115,109,1,0,0,0];

test("language-neutral vectors enforce framing and preserve the prior output on failure",async()=>{
 const root=await mkdtemp(join(tmpdir(),"semio-core-strip-")),input=join(root,"in.wasm"),output=join(root,"out.wasm");
 try{for(const row of cases){
  await writeFile(input,Buffer.from(row.input,"hex"));await writeFile(output,"sentinel");
  if(row.invalid){await expect(stripCoreMetadataV1(input,output)).rejects.toThrow();expect((await readFile(output)).toString()).toBe("sentinel");}
  else{await stripCoreMetadataV1(input,output);expect((await readFile(output)).toString("hex")).toBe(row.output);}
  expect((await readdir(root)).sort()).toEqual(["in.wasm","out.wasm"]);
 }}finally{await rm(root,{recursive:true,force:true});}
});

test("section selection agrees with Binaryen and preserves untouched section bytes",async()=>{
 const names=["name","producers",".debug_info",".debugging","sourceMappingURL","external_debug_info",".zdebug_info","debug_info","sourceMappingURL2","name.extra","producers2","keep"];
 const original=Buffer.from([...header,...names.flatMap(name=>custom(name,name==="producers"?[0]:[]))]);
 const root=await mkdtemp(join(tmpdir(),"semio-core-strip-")),input=join(root,"in.wasm"),output=join(root,"out.wasm");
 try{
  await writeFile(input,original);await stripCoreMetadataV1(input,output);const actual=await readFile(output);
  const module=binaryen.readBinary(original);try{module.runPasses(["strip-debug","strip-producers"]);const oracle=new WebAssembly.Module(module.emitBinary()),result=new WebAssembly.Module(actual);
   for(const name of names)expect(WebAssembly.Module.customSections(result,name).length,name).toBe(WebAssembly.Module.customSections(oracle,name).length);
  }finally{module.dispose();}
  const native=join(root,"native.wasm"),run=spawnSync(pluginWasmOptToolV1({repoRoot:process.cwd()},original.length).command,[input,"--strip-debug","--strip-producers","-o",native],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  const nativeModule=new WebAssembly.Module(await readFile(native)),result=new WebAssembly.Module(actual);
  for(const name of names)expect(WebAssembly.Module.customSections(result,name).length,name).toBe(WebAssembly.Module.customSections(nativeModule,name).length);
  expect(actual).toEqual(Buffer.from([...header,...names.filter(name=>!["name","producers",".debug_info",".debugging","sourceMappingURL"].includes(name)).flatMap(name=>custom(name))]));
 }finally{await rm(root,{recursive:true,force:true});}
});

test("large names and payloads stream across chunks, and cancellation leaves no output",async()=>{
 const root=await mkdtemp(join(tmpdir(),"semio-core-strip-")),input=join(root,"in.wasm"),output=join(root,"out.wasm");
 try{
  const original=Buffer.from([...header,...custom("x".repeat(70000),Array(140000).fill(7))]);await writeFile(input,original);
  await stripCoreMetadataV1(input,output);expect(await readFile(output)).toEqual(original);
  const controller=new AbortController();controller.abort();await expect(stripCoreMetadataV1(input,output,{signal:controller.signal})).rejects.toThrow();
  expect(await readFile(output)).toEqual(original);expect((await readdir(root)).sort()).toEqual(["in.wasm","out.wasm"]);
 }finally{await rm(root,{recursive:true,force:true});}
});
