import {qualifyEncoderV1} from "./encoder-qualified-supervisor-dec13.ts";
import vectors from "./encoder-qualified-vectors-dec13.json" with {type:"json"};
import {createHash} from "node:crypto";
import {mkdtemp, mkdir, writeFile, readFile, rm} from "node:fs/promises";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {selectedEncoderV1,stageEncoderV1} from "./encoder-qualified-stage-dec13.ts";
const manifest="/workspace/ticket/Cargo.toml",target="/store/lane/target",path=target+"/debug/catalog-workflow-encoder",digest="a".repeat(64);
const unit={message:{reason:"compiler-artifact",manifest_path:manifest,target:{name:"catalog-workflow-encoder",kind:["bin"],src_path:"/workspace/catalog-workflow-encode.rs"},executable:path},artifacts:[{path,sha256:digest}]};
const receipt={status:0,cancelled:false,manifest,units:[unit]} as any;
test("only the exact manifest's observed binary can be selected",()=>{
 expect(selectedEncoderV1(receipt,manifest,target)).toEqual({path,sha256:digest});
 expect(()=>selectedEncoderV1({...receipt,status:1},manifest,target)).toThrow();
 expect(()=>selectedEncoderV1({...receipt,cancelled:true},manifest,target)).toThrow();
 expect(()=>selectedEncoderV1(receipt,"/other/Cargo.toml",target)).toThrow();
 expect(()=>selectedEncoderV1({...receipt,units:[{...unit,artifacts:[{path,sha256:null}]}]},manifest,target)).toThrow();
 expect(()=>selectedEncoderV1({...receipt,units:[unit,unit]},manifest,target)).toThrow();
 expect(()=>selectedEncoderV1(receipt,manifest,"/other")).toThrow();
});

test("held receipt bytes and staged executable are checked before release",async()=>{
 const base=await mkdtemp(join(import.meta.dir,"🗑️generated/encoder-stage-test-"));
 try{
  const target=join(base,"target");await mkdir(target);const binary=join(target,"catalog-workflow-encoder"),capture=join(base,"capture.json"),output=join(base,"staged");const bytes=Buffer.from(vectors.bytes);await writeFile(binary,bytes);const digest=createHash("sha256").update(bytes).digest("hex");expect(digest).toBe(vectors.sha256);
  const message={reason:"compiler-artifact",manifest_path:manifest,target:{name:"catalog-workflow-encoder",kind:["bin"],src_path:"/workspace/catalog-workflow-encode.rs"},executable:binary};
  const doc={schema:"semio.cargo.provenance-receipt/v1",manifest,cwd:"/workspace",command:"cargo",args:["build"],buildDirectory:target,builtAtMs:1000,status:0,cancelled:false,units:[{message,observedAtMs:2000,depInfo:[],inputs:[],artifacts:[{path:0,sha256:digest}]}],buildScripts:[],buildResources:[],compilerResourceRoot:null,compilerResources:[],invocationInputs:[],observedAtMs:2000,strings:[binary],inputs:[],witnesses:[]};
  const content=Buffer.from(JSON.stringify(doc));await writeFile(capture+".receipt.json",content);const captureDoc={schema:"semio.cargo.capture/v1",version:1,exit:{status:0,signal:null},observation:{units:1},graph:{},receipt:{path:capture+".receipt.json",sha256:createHash("sha256").update(content).digest("hex")}};await writeFile(capture,JSON.stringify(captureDoc));
  const held={reason:"semio-cargo-held",version:1,status:0,capture,lane:"p-test",target};const result=await stageEncoderV1(capture,held,manifest,output);expect(result.sha256).toBe(digest);expect(await readFile(output)).toEqual(bytes);
  await expect(stageEncoderV1(capture,{...held,status:1},manifest,join(base,"refused"))).rejects.toThrow();
  await writeFile(binary,"changed");await expect(stageEncoderV1(capture,held,manifest,join(base,"changed"))).rejects.toThrow();
 }finally{await rm(base,{recursive:true,force:true});}
});

test("supervisor rejects a non-owned attempt name before spawning",async()=>{
 await expect(qualifyEncoderV1("../escape")).rejects.toThrow();
});
