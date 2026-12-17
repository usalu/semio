import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {posix} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./go-suite-runner.json" with {type:"json"};
const source=new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🟦️.ts",import.meta.url);
const tree=ts.createSourceFile("suite-runner.ts",readFileSync(source,"utf8"),ts.ScriptTarget.Latest,true);
const normal=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="runCanonicalGoTests");
assert.ok(normal);
const runner=ts.transpileModule(normal.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.None}}).outputText;
const schema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:5,items:{
 type:"object",additionalProperties:false,required:["mode","events"],properties:{mode:{enum:["native","managed","cancelled","failed","outside"]},events:{type:"array",items:{type:"string"}},argv:{type:"array",items:{type:"string"}},error:{type:"string"}}
}}}};
assert.equal(new Ajv().validate(schema,fixture),true);
const db=new Database(":memory:");
try{
 for(const row of fixture.cases){
  const events:string[]=[],invocation={},original={},pinned={GOROOT:"/registered/go"},scope={signal:new AbortController().signal};
  const module="/workspace/module",plan={packages:["./pkg"],replacements:{"/workspace/module/virtual.go":"/workspace/module/source.go"}};
  let argv:string[]|undefined,scratch=0,held=false,error:unknown;
  const bindings={
   process:new (await import("node:events")).EventEmitter(),
   requireIssuedScriptInvocationV1:(value:unknown)=>assert.equal(value,invocation),
   getWorkspaceRoot:()=>"/workspace",canonicalGoTestBudgetMsV1:()=>30,
   scriptCompilerAdmissionControlV1:(value:unknown,label:string,budget:number)=>{assert.deepEqual([value,label,budget],[invocation,"go:test",30]);return original;},
   createRequestedIssuedResourceControlV1:(value:unknown)=>{assert.equal(value,original);return scope;},
   withRepositoryTestArtifactsV1:async(workspace:string,caller:unknown,control:unknown,body:(control:unknown)=>Promise<void>)=>{
    assert.deepEqual([workspace,caller,control],["/workspace",invocation,scope]);await body(scope);
   },
   checkResourceLeaseControl:(actual:unknown)=>assert.equal(actual,scope),repositoryCachePartitionRootV1:()=>"/registered",systemNativeToolPortV1:()=>({}),
   pinnedGoEnvironmentV1:async()=>{events.push("pin");return pinned;},
   withNativeLauncherGoSuiteV1:async(workspace:string,root:string,args:string[],caller:unknown,control:unknown,environment:unknown,body:(plan:unknown)=>Promise<void>)=>{
    assert.deepEqual([workspace,root,args,caller,control,environment],["/workspace",module,["-count=1"],invocation,scope,pinned]);events.push("native");
    if(row.mode==="managed")return false;
    if(row.mode==="cancelled")throw Error("fixture cancelled");
    events.push("hold");held=true;
    try{await body(plan);}finally{held=false;events.push("release");}
    return true;
   },
   observeCanonicalGoPlanV1:async(root:string,control:unknown)=>{assert.deepEqual([root,control],[module,scope]);events.push("managed");return plan;},
   repositoryTestArtifactRootV1:()=>"/scratch",canonicalGoOverlayParentV1:()=>"/scratch",
   repositoryTestArtifactEnvironmentV1:(_workspace:string,environment:unknown)=>{assert.equal(environment,pinned);return pinned;},
   GO_OVERLAY_PROTOCOL:{ownerPrefix:"owner",runPrefix:"run",overlayFile:"overlay.json"},join:posix.join,
   mkdtempSync:()=>++scratch===1?"/scratch/owner":"/scratch/owner/run",
   writeFileSync:(path:string,body:string)=>{assert.equal(path,"/scratch/owner/run/overlay.json");assert.deepEqual(JSON.parse(body),{Replace:plan.replacements});events.push("write");},
   scriptResourceProcessEnvironmentV1:(control:unknown,env:unknown)=>{assert.equal(control,scope);return env;},
   runCanonicalGoCommandV1:async(caller:unknown,control:unknown,workspace:string,root:string,command:string[])=>{
    assert.deepEqual([caller,control,workspace,root,held],[invocation,scope,"/workspace",module,row.mode!=="managed"]);
    events.push("go");argv=command;if(row.mode==="failed")throw Error("fixture Go failed");
   },
   rmSync:(path:string)=>{assert.equal(path,"/scratch/owner");events.push("cleanup");},
  };
  Object.assign(bindings.process,{env:{}});
  const run=new Function(...Object.keys(bindings),runner+"\nreturn runCanonicalGoTests;")(...Object.values(bindings));
  try{await run(module,["-count=1"],invocation,row.mode==="outside"?{packages:["./outside"]}:{});}catch(failure){error=failure;}
  assert.deepEqual(events,row.events,row.mode);
  assert.equal(error instanceof Error?error.message:undefined,row.error,row.mode);
  if(row.argv)assert.deepEqual(argv,row.argv,row.mode);
  const witness=db.query("select value from json_each(?1) order by key").all(JSON.stringify(row.events)) as {value:string}[];
  assert.deepEqual(witness.map(step=>step.value),events,row.mode);
 }
}finally{db.close();}
console.log(JSON.stringify({version:fixture.version,cases:fixture.cases.length}));
