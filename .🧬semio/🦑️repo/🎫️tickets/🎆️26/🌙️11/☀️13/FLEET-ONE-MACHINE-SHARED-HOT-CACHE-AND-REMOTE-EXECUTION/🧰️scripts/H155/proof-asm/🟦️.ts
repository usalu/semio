import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {spawnSync} from "node:child_process";
import {landBuildOverlayV1} from "../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts";
import {landOverlayBaseV1,readLandPolicyV1} from "../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {readyRepoBinaryV1,readyStageEnvironmentV1} from "../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const FOLDER="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️proof-asm";

test("repo typecheck and repo test-file with the overlay as working directory treat the overlay as their checkout",async()=>{
 const limits=readLandPolicyV1(),base=landOverlayBaseV1(checkout,process.env,limits);
 mkdirSync(base,{recursive:true});
 const overlay=mkdtempSync(join(base,"asm-")),enc=new TextEncoder();
 try{
  const bad=FOLDER+"/bad/🟦️.ts",good=FOLDER+"/good/🟦️.ts",bytes=new Map([[bad,enc.encode("export const proofAsm:number=\"not a number\";\n")],[good,enc.encode("import {expect,test} from \"bun:test\";\ntest(\"asm overlay file runs\",()=>{expect(1+1).toBe(2);});\n")]]);
  const changeset={stage:{version:1 as const,id:"asm",lane:"asm",title:"",bases:{[bad]:null,[good]:null},deletes:[]},entries:[bad,good].map(path=>({path,op:"write" as const,base:null,after:"0".repeat(64),area:"asm"})),bytes};
  await landBuildOverlayV1(checkout,overlay,changeset,{},limits);
  expect(existsSync(join(overlay,bad)),"the staged file is in the overlay").toBe(true);
  expect(existsSync(join(checkout,bad)),"and not in the live checkout").toBe(false);
  const home=homedir(),repo=readyRepoBinaryV1(home,process.env);
  expect(repo,"the worker finds its repo binary").toBeDefined();
  const environment={...readyStageEnvironmentV1(process.env,checkout,home),SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:overlay,SEMIO_MACHINE_STATE_DIRECTORY:resolve(checkout,".cache")} as NodeJS.ProcessEnv;
  const typecheck=spawnSync(repo!,["typecheck","--",bad],{cwd:overlay,env:environment,encoding:"utf8",maxBuffer:1<<26});
  const out=(typecheck.stdout??"")+(typecheck.stderr??"");
  console.log("typecheck exit "+typecheck.status+"\n"+out.slice(-1500));
  expect(typecheck.status,"a type error of a staged file only in the overlay is found").toBe(1);
  expect(out).toContain("TS2322");
  const tests=spawnSync(repo!,["test-file","--json","--",good],{cwd:overlay,env:environment,encoding:"utf8",maxBuffer:1<<26});
  console.log("test-file exit "+tests.status+"\n"+(tests.stdout??"").slice(-1500)+(tests.stderr??"").slice(-800));
  const result=JSON.parse(tests.stdout) as {files:{file:string;status:string}[]};
  expect(result.files.map(row=>row.status),"a test file that exists only in the overlay runs and passes").toEqual(["passed"]);
 }finally{rmSync(overlay,{recursive:true,force:true});}
},1800000);
