import {expect,test} from "bun:test";
import Ajv from "ajv";
import {execFileSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {join,posix,resolve} from "node:path";
import {renderRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import producers from "../🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {engineWasmProducerScriptV1,missingEngineBindingsV1,missingFilesV1,missingProducedOutputV1,producerOfV1,staleShardWorkerV1,undeclaredEngineProducerV1,type ProducedOutputIdV1} from "../🟦️.ts";
const workspace=resolve(import.meta.dir,"../../../../../../../../..");
const projects=()=>{const rows=new Map<string,{root:string;targets:Record<string,unknown>}>();for(const path of execFileSync("git",["ls-files","-z","--","*📋️project.json"],{cwd:workspace,maxBuffer:1<<28}).toString().split("\0")){if(!path||path.includes(".🧬semio"))continue;const project=JSON.parse(readFileSync(join(workspace,path),"utf8"));rows.set(project.name,{root:path.slice(0,-"/📋️project.json".length),targets:project.targets??{}});}return rows;};

test("the producer declaration matches its schema and names real authored targets",()=>{
 expect(new Ajv({strict:true}).compile(schema)(producers)).toBe(true);
 const real=projects();
 for(const target of new Set(Object.values(producers.producers))){const [project,name]=[target.slice(0,target.lastIndexOf(":")),target.slice(target.lastIndexOf(":")+1)];expect(Object.keys(real.get(project)?.targets??{}),target).toContain(name);}
});

test("every refusal names its path and producing target in English and German",()=>{
 for(const id of Object.keys(producers.producers) as ProducedOutputIdV1[]){
  const error=missingProducedOutputV1(id,"some/where");
  for(const language of ["en","de"]){const text=renderRepoErrorV1(error,language);expect(text).toContain("some/where");expect(text).toContain("repo run "+producerOfV1(id));}
  expect(renderRepoErrorV1(error,"en")).not.toBe(renderRepoErrorV1(error,"de"));
  expect(error.code).toBe("missing");
 }
 expect(renderRepoErrorV1(staleShardWorkerV1("w.js"),"de")).toContain("veraltet");
 expect(renderRepoErrorV1(staleShardWorkerV1("w.js"),"en")).toContain("stale");
 const engine=missingEngineBindingsV1("a/🕸️bindings",["x.js","x_bg.wasm"],"p:wasm");
 expect(renderRepoErrorV1(engine,"en")).toContain("x.js, x_bg.wasm");
 expect(renderRepoErrorV1(engine,"de")).toContain("repo run p:wasm");
 expect(renderRepoErrorV1(undeclaredEngineProducerV1("e"),"de")).toContain("Wasm-Produzentenskript");
});

test("missing files are judged by the injected existence check",()=>{
 const present=new Set(["d/a","d/c"]);
 expect(missingFilesV1("d",["a","b","c"],path=>present.has(path))).toEqual(["b"]);
 expect(missingFilesV1("d",[],()=>false)).toEqual([]);
});

test("the wasm producer script of every declared browser engine resolves to an existing script that exports WasmScript",async()=>{
 const real=projects();
 for(const name of ["@semio-tech/s-cad-composition-rs","@semio-tech/s-spatial-kernel-semio-session-rs","@semio-tech/puzzle-plugin"]){
  const project=real.get(name)!,script=engineWasmProducerScriptV1({targets:project.targets},project.root);
  expect(script,name).toBeDefined();expect(existsSync(join(workspace,script!)),script).toBe(true);
  const target=(project.targets.wasm as {options:{command:string;cwd:string}}).options;
  const oracle=posix.normalize(posix.join(target.cwd==="{projectRoot}"?project.root:target.cwd,/"?([^"\s]+)"?\s+wasm$/u.exec(target.command)![1]!));
  expect(script).toBe(oracle);
  if(name!=="@semio-tech/puzzle-plugin")expect(readFileSync(join(workspace,script!),"utf8")).toMatch(/export class WasmScript/u);
 }
 expect(engineWasmProducerScriptV1({targets:{}},"x")).toBeUndefined();
 expect(engineWasmProducerScriptV1({targets:{wasm:{options:{command:"cargo build"}}}},"x")).toBeUndefined();
});
