import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {mkdir,mkdtemp,open,readFile,rm,stat} from "node:fs/promises";
import {join,resolve} from "node:path";
import {optimizeComponentCoresV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import {stripCoreMetadataV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🧵️core/🟦️.ts";
import {stageKeyDigestV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";

const leb=(n:number)=>{const a:number[]=[];do{let b=n%128;n=Math.floor(n/128);a.push(b|(n?128:0));}while(n);return Buffer.from(a)};
const custom=(name:string,data:Buffer)=>{const n=Buffer.from(name),payload=Buffer.concat([leb(n.length),n,data]);return Buffer.concat([Buffer.from([0]),leb(payload.length),payload])};
const hash=async(p:string)=>{const h=createHash("sha256");for await(const chunk of createReadStream(p))h.update(chunk);return h.digest("hex")};

test("production stage streams a sparse >128 MiB core and uses an independent key",async()=>{
 const base=await mkdtemp(join(import.meta.dir,"🗑️generated/sparse-"));
 try{
  const dir=join(base,"in"),workdir=join(base,"work"),file="sample.core.wasm",input=join(dir,file);await mkdir(dir);
  const header=Buffer.from([0,97,115,109,1,0,0,0]),name=Buffer.from(".debug_info"),payload=134217729,section=Buffer.concat([Buffer.from([0]),leb(payload),leb(name.length),name]),keep=custom("kept",Buffer.from([1,2,3])),producers=custom("producers",Buffer.from([0]));
  const h=await open(input,"wx");try{await h.write(header,0,header.length,0);await h.write(section,0,section.length,header.length);const end=header.length+1+leb(payload).length+payload;await h.truncate(end);await h.write(keep,0,keep.length,end);await h.write(producers,0,producers.length,end+keep.length)}finally{await h.close()}
  const source={path:file,bytes:(await stat(input)).size,sha256:await hash(input)},controller=new AbortController(),control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}},seen:any[]=[];
  const memory={hold:async(request:any,_signal:AbortSignal,body:()=>Promise<any>)=>{seen.push(request);return await body()},stats:()=>({running:0,waiting:0,peakRunning:0,peakBytes:0})};
  const cache={root:base,run:async(key:any,out:string,produce:(p:string)=>Promise<void>)=>{await mkdir(out,{recursive:true});await produce(out);const p=join(out,"core.wasm");return {digest:stageKeyDigestV1(key),files:[{path:"core.wasm",bytes:(await stat(p)).size,sha256:await hash(p)}],hit:false}}};
  const work:any={repoRoot:resolve(import.meta.dir,"../../../../../../.."),target:{packageName:"sample"},deliverable:{profile:"release"},work:workdir,control,memory,cache};
  const result=await optimizeComponentCoresV1(work,{directory:dir,rawSha256:"",rawBytes:source.bytes,strippedSha256:"",observation:{files:[source]}} as any);
  expect(seen).toMatchObject([{stage:"strip-metadata",inputBytes:source.bytes}]);
  expect(result?.cores[0]?.observation.key.tools).toHaveProperty("strip-core-metadata");
  expect(result?.cores[0]?.observation.key.tools).not.toHaveProperty("wasm-opt");
  expect(await readFile(join(result!.directory,file))).toEqual(Buffer.concat([header,keep]));
 }finally{await rm(base,{recursive:true,force:true})}
},120000);

test("streaming rejects truncated input and cancellation without publishing output",async()=>{
 const base=await mkdtemp(join(import.meta.dir,"🗑️generated/sparse-"));
 try{
  const {writeFile,readdir}=await import("node:fs/promises"),input=join(base,"bad.wasm"),output=join(base,"out.wasm"),header=Buffer.from([0,97,115,109,1,0,0,0]);
  await writeFile(input,Buffer.concat([header,Buffer.from([0,10,1,120])]));
  await expect(stripCoreMetadataV1(input,output)).rejects.toThrow();
  expect(await readdir(base)).toEqual(["bad.wasm"]);
  const controller=new AbortController();controller.abort();
  await expect(stripCoreMetadataV1(input,output,{signal:controller.signal})).rejects.toThrow();
  expect(await readdir(base)).toEqual(["bad.wasm"]);
 }finally{await rm(base,{recursive:true,force:true})}
});
