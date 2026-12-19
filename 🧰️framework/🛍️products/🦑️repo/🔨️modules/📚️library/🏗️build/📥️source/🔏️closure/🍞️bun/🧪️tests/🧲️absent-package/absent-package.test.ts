import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,scriptResourceProcessEnvironmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {captureCompilerBuildSourceClosureV1} from "../../../🏗️compiler/🟦️.ts";
import {buildSourceClosureTextV1,buildSourceClosureStreamLoaderV1} from "../../../🟦️.ts";
import {capturedLoaderArgumentsV1} from "../../🚚️launch/🟨️.mjs";
import vectors from "./absent-package.json";

/** 🧲️ A package that was absent at capture counts as installed drift only when it resolves now: a directory that Bun cannot resolve (empty, manifest without its main) is still absent, exactly as the capture saw it, so the stage converges instead of refusing for ever. */
const layouts:Readonly<Record<string,(directory:string)=>void>>={
 none:()=>{},
 empty:directory=>{mkdirSync(directory,{recursive:true});},
 "main-missing":directory=>{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"package.json"),'{"name":"semio-fixture-absent","version":"1.0.0","main":"lib/x.js"}');},
 complete:directory=>{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"package.json"),'{"name":"semio-fixture-absent","version":"1.0.0","main":"x.js"}');writeFileSync(join(directory,"x.js"),"module.exports=1;");}
};

test("the drift guard of an absent captured package agrees with the Python oracle on every layout",async()=>{
 const base=mkdtempSync(join(tmpdir(),"absent-"));
 try{
  const python=testPythonV1();if(!python)throw Error("Python required");
  const oracleRoot=join(base,"oracle");mkdirSync(oracleRoot);
  const run=Bun.spawnSync([python,"-I",resolve(import.meta.dir,"absent-package.py"),resolve(import.meta.dir,"absent-package.json"),oracleRoot],{stdout:"pipe",stderr:"pipe"});
  expect(run.stderr.toString()).toBe("");expect(JSON.parse(run.stdout.toString())).toEqual(vectors.map(row=>row.drift));
  const entry=relative(process.cwd(),fileURLToPath(new URL("../captured-dev-tiny.ts",import.meta.url)));
  for(const row of vectors){
   const root=join(base,row.id);mkdirSync(root);layouts[row.layout]!(join(root,"node_modules","semio-fixture-absent"));
   await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:absent-package",maximumElapsedMilliseconds:20000},{},Date.now()),async original=>{
    const control=createIssuedResourceControlV1(original,"test:absent-package",0),snapshot=await captureCompilerBuildSourceClosureV1(process.cwd(),entry,original,control);
    const files=snapshot.files.map(file=>file.path===entry?{...file,imports:{...file.imports,"semio-fixture-absent":"installed:semio-fixture-absent@absent"}}:file),publication=buildSourceClosureTextV1({...snapshot,root,files});
    const start=()=>runOwnedCommand(process.execPath,capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[publication.sha256]),root,"test:absent-package",10000,{control,signal:control.signal,env:scriptResourceProcessEnvironmentV1(control,process.env),auxiliaryInput:{version:1,text:publication.text}});
    if(row.drift){let tail="";try{await start();}catch(error){tail=String((error as {tail?:string}).tail);}expect(tail,row.id).toContain("SEMIO_INSTALLED_DRIFT");}
    else await start();
   });
  }
 }finally{rmSync(base,{recursive:true,force:true});}
},120_000);
