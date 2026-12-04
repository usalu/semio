import {expect,test} from "bun:test";
import Ajv from "ajv";
import {chmodSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import type {BuildTaskV1} from "../../../../../🧮️task-model/🟦️.ts";
import {literalRepoTaskArgumentsV1,nativeRepoTaskLaunchV1,NATIVE_REPO_TASK_EXECUTABLE_V1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("the native source-task argument vector agrees with the neutral contract and Bun shell",()=>{
 const accepts=new Ajv().compile(schema);
 for(const {command,args} of fixture.commands){
  expect(accepts(command),command).toBe(args!==null);
  expect(literalRepoTaskArgumentsV1(command)??null,command).toEqual(args);
  if(args===null)continue;
  const shell=Bun.spawnSync([process.execPath,"exec","printf '%s\\n' "+command]);
  expect(shell.exitCode,command).toBe(0);
  expect(new TextDecoder().decode(shell.stdout).trimEnd().split("\n"),command).toEqual(["repo",...args]);
 }
});

const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;
test.skipIf(!scratch)("only the issued compiler descriptor can use the typed executable route",()=>{
 const workspace=mkdtempSync(join(scratch!,"rust-route-")),mode="prototype",id="base",digest="a".repeat(64),directory="capture/"+"b".repeat(64),descriptor=directory+"/descriptor.json";
 const script="sealed/entry.mjs",exe=join(workspace,process.platform==="win32"?"repo.exe":"repo"),prior=process.env[NATIVE_REPO_TASK_EXECUTABLE_V1];
 try{
  for(const path of [script,descriptor]){
   const file=join(workspace,path);
   mkdirSync(dirname(file),{recursive:true});
   writeFileSync(file,"observed fixture DATA");
  }
  writeFileSync(exe,"registered fixture executable");
  chmodSync(exe,0o700);
  process.env[NATIVE_REPO_TASK_EXECUTABLE_V1]=exe;
  const project="rust-unit-"+id,output="units/base",command=`repo "${script}" unit compile --descriptor "${descriptor}" --unit "${id}"`;
  const task:BuildTaskV1={id:project+":compile",project,target:"compile",label:"compile",dependencies:[],args:[],root:directory,definition:{
   execution:{kind:"command",cwd:".",command,forwardAllArgs:false},metadata:{semio:{execution:{version:1,kind:"native",scope:"production"},rustUnit:{version:1,id,digest,mode,output}}},
  }} as BuildTaskV1;
  const environment={PATH:workspace,SEMIO_BUILD_MODE:mode,SEMIO_RUST_UNIT_DIGEST:digest,SEMIO_RUST_UNIT_OUTPUT:output};
  const selected=nativeRepoTaskLaunchV1(workspace,workspace,task,environment,[]);
  expect(selected?.profile).toBe("native-rust-unit");
  expect(selected?.args).toEqual([script,"unit","compile","--descriptor",descriptor,"--unit",id]);
  expect(nativeRepoTaskLaunchV1(workspace,workspace,task,environment,["extra"])).toBeUndefined();
  expect(nativeRepoTaskLaunchV1(workspace,workspace,task,{...environment,SEMIO_RUST_UNIT_DIGEST:"unknown"},[])).toBeUndefined();
  expect(nativeRepoTaskLaunchV1(workspace,workspace,{...task,root:"other"},environment,[])).toBeUndefined();
  expect(nativeRepoTaskLaunchV1(workspace,workspace,task,{...environment,PATH:join(workspace,"missing")},[])).toBeUndefined();
 }finally{
  if(prior===undefined)delete process.env[NATIVE_REPO_TASK_EXECUTABLE_V1];else process.env[NATIVE_REPO_TASK_EXECUTABLE_V1]=prior;
  rmSync(workspace,{recursive:true});
 }
});
