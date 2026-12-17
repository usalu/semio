/** 🛠️ Contract: a post-link wasm tool is admitted like a compile unit. Its grant is sized from the peaks recorded for a comparable input size, else from the schema default scaled by its input, never above the post-link budget of the worker class when cold; the 16 GB class carries that budget.
 * @see ../🟦️.ts
 * @see ../🧬️schema/🔣️.json (`PostLinkPolicyV1`)
 * @see ../../🏔️ceiling/🧬️schema/🔣️.json (`UnitCeilingPolicyV1.classes.16g.postLinkMegabytes`) */
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {createConnection} from "node:net";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {ADMISSION_POLICY_V1,predictPostLinkBytesV1,postLinkLinesV1,postLinkShimEnvironmentV1,postLinkToolOfUnitV1,postLinkToolVariableV1,POST_LINK_POLICY_V1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type UnitObservationV1} from "../../🟦️.ts";
import {UNIT_CEILING_POLICY_V1,unitBudgetKindV1,unitBudgetMegabytesV1,workerClassDemandMegabytesV1,workerClassFitsV1,workerClassOfPolicyV1} from "../../🏔️ceiling/🟦️.ts";
import corpus from "./🔣️.json";
import corpusSchema from "./🧬️schema/🔣️.json";

const MiB=1<<20,toolOf=(name:string)=>{const found=postLinkToolOfUnitV1({crate:POST_LINK_POLICY_V1.tools[name as keyof typeof POST_LINK_POLICY_V1.tools].crate,target:POST_LINK_POLICY_V1.target});if(!found)throw Error(name);return found;};
const request=(tool:string,source:string):AdmitRequestV1=>({v:1,op:"admit",pass:"post-link",pid:1,crate:toolOf(tool).crate,package:tool,version:"",target:POST_LINK_POLICY_V1.target,crateTypes:["bin"],outDir:join(source,".."),extraFilename:"-app",source,manifestDir:"",primary:false,emitsLink:false,buildScriptOutDir:null,externs:[]});
const rows=(key:string,peaks:readonly number[],lines:number):UnitObservationV1[]=>peaks.map((peak,index)=>({v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:1,wallMs:1,cpuMs:1,remainingMs:0,atMs:index+1,lines}));

test("the corpus is closed and every grant equals the law, the fixture and the independent Python oracle",()=>{
 expect(new Ajv({strict:true}).validate(corpusSchema,corpus),"corpus schema").toBe(true);
 expect(corpus.budgetMegabytes).toBe(workerClassOfPolicyV1(UNIT_CEILING_POLICY_V1).postLinkMegabytes);
 const law=corpus.cases.map(row=>predictPostLinkBytesV1(row.peaksMegabytes.map(peak=>peak*MiB),toolOf(row.tool),row.inputBytes));
 for(const [index,row] of corpus.cases.entries())expect(law[index],row.name).toBe(row.expectedBytes);
 const result=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(law).toEqual(JSON.parse(result.stdout));
});

test("every post-link tool of the schema is a closed unit on its own target with the post-link budget of the class",()=>{
 const tools=Object.keys(POST_LINK_POLICY_V1.tools);
 expect(tools.sort()).toEqual(["wasm-bindgen","wasm-opt","wasm-tools"]);
 for(const name of tools){
  const tool=toolOf(name),key=unitKeyV1({package:name,crate:tool.crate,target:POST_LINK_POLICY_V1.target,crateTypes:["bin"]},"release");
  expect(unitBudgetKindV1(key)).toBe("postLink");
  expect(unitBudgetMegabytesV1(UNIT_CEILING_POLICY_V1,key)).toBe(2048);
 }
 expect(postLinkToolOfUnitV1({crate:"wasm_bindgen",target:"host"})).toBeUndefined();
 expect(postLinkToolOfUnitV1({crate:"serde",target:POST_LINK_POLICY_V1.target})).toBeUndefined();
 expect(unitBudgetKindV1("p@serde|host|release|bin")).toBe("final");
 expect(postLinkLinesV1(0)).toBe(0);expect(postLinkLinesV1(1)).toBe(1);expect(postLinkLinesV1(10*MiB)).toBe(10240);
});

test("the 16 GB class carries the reserve, one final link, one graph plan, one library unit and one post-link tool",()=>{
 const budget=workerClassOfPolicyV1(UNIT_CEILING_POLICY_V1);
 expect(budget.postLinkMegabytes).toBe(2048);
 expect(workerClassDemandMegabytesV1(budget)).toBe(6144+4096+2048+1536+2048);
 expect(workerClassFitsV1(budget)).toBe(true);
 expect(workerClassFitsV1({...budget,postLinkMegabytes:budget.hostMegabytes})).toBe(false);
 expect(ADMISSION_POLICY_V1.unitCeiling.classes["16g"].postLinkMegabytes).toBe(budget.postLinkMegabytes);
});

test("a scheduler copy named like each tool is placed first on the path and carries the real executable",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-post-link-")),scheduler=join(root,"scheduler"),directory=join(root,"shims");
 try{
  writeFileSync(scheduler,"#!/bin/sh\n");
  const environment=postLinkShimEnvironmentV1(directory,scheduler,{"wasm-bindgen":"/real/wasm-bindgen","wasm-opt":"/real/wasm-opt"},{PATH:"/usr/bin"},false);
  expect(environment).toEqual({[postLinkToolVariableV1("wasm-bindgen")]:"/real/wasm-bindgen",[postLinkToolVariableV1("wasm-opt")]:"/real/wasm-opt",PATH:`${directory}:/usr/bin`});
  expect(postLinkToolVariableV1("wasm-bindgen")).toBe("SEMIO_POST_LINK_WASM_BINDGEN");
  for(const name of ["wasm-bindgen","wasm-opt"])expect(statSync(join(directory,name)).isFile()).toBe(true);
  expect(existsSync(join(directory,"wasm-tools"))).toBe(false);
  expect(postLinkShimEnvironmentV1(directory,scheduler,{"wasm-tools":"C:/t/wasm-tools.exe"},{Path:"C:/bin"},true)).toMatchObject({Path:`${directory};C:/bin`});
  expect(existsSync(join(directory,"wasm-tools.exe"))).toBe(true);
  expect(()=>postLinkShimEnvironmentV1(directory,scheduler,{"cargo":"/x"},{})).toThrow("unknown-post-link-tool");
 }finally{rmSync(root,{recursive:true,force:true});}
});

const admitted=async(tool:string,peaks:readonly number[],inputBytes:number)=>{
 const root=mkdtempSync(join(tmpdir(),"semio-post-link-broker-"));
 try{
  mkdirSync(join(root,"out"));
  const source=join(root,"out","app.wasm");
  writeFileSync(source,Buffer.alloc(inputBytes));
  const unit=request(tool,source),key=unitKeyV1(unit,"release"),broker=await startAdmissionBrokerV1({physicalBytes:32*1024*MiB,history:new Map(peaks.length?[[key,rows(key,peaks,postLinkLinesV1(10*MiB))]]:[]),available:()=>undefined,warden:()=>"calm",cancels:()=>[],log:()=>undefined});
  broker.registerPass({id:"post-link",profile:"release",target:POST_LINK_POLICY_V1.target});
  const socket=createConnection(broker.endpoint),lines:string[]=[];let partial="";
  socket.on("error",()=>undefined);
  socket.on("connect",()=>socket.write(JSON.stringify(unit)+"\n"));
  socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){lines.push(partial.slice(0,next));partial=partial.slice(next+1);}});
  const until=async(check:()=>boolean)=>{const started=Date.now();while(!check()&&Date.now()-started<4000)await new Promise(done=>setTimeout(done,10));expect(check()).toBe(true);};
  try{
   await until(()=>lines.some(line=>line.includes('"admitted":true')));
   socket.write(JSON.stringify({v:1,op:"done",exit:0,peakRssBytes:700*MiB,userMs:1,sysMs:1,startMs:1,endMs:2,rmetaMs:null})+"\n");
   await until(()=>broker.units().length===1&&broker.units()[0]!.endMs>0);
   return broker.units()[0]!;
  }finally{socket.destroy();await broker.close();}
 }finally{rmSync(root,{recursive:true,force:true});}
};

test("the broker admits a post-link tool with the cold grant of its input and a recorded peak replaces it for a comparable input",async()=>{
 const cold=await admitted("wasm-bindgen",[],10*MiB);
 expect(cold.predictedBytes).toBe(752*MiB);
 expect(cold.key).toBe("wasm-bindgen@wasm_bindgen|post-link|release|bin");
 expect(cold.peakRssBytes).toBe(700*MiB);
 const learned=await admitted("wasm-bindgen",[900],10*MiB);
 expect(learned.predictedBytes).toBe(Math.ceil(1.15*900*MiB));
 const other=await admitted("wasm-bindgen",[900],40*MiB);
 expect(other.predictedBytes).toBe(Math.min(2048,512+24*40)*MiB);
});

test("the scheduler declares the same post-link tools as the schema",()=>{
 const source=readFileSync(fileURLToPath(new URL("../../🦀️.rs",import.meta.url)),"utf8");
 for(const [name,tool] of Object.entries(POST_LINK_POLICY_V1.tools))expect(source).toContain(`("${name}", "${tool.crate}")`);
 expect(source).toContain(`const POST_LINK_TARGET: &str = "${POST_LINK_POLICY_V1.target}";`);
});
