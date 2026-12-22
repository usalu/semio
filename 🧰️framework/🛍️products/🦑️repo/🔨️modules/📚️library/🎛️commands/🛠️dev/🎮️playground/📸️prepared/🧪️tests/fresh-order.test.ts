import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {isAbsolute,join,relative,sep} from "node:path";
import ts from "typescript";
import fixture from "./fresh-order.json" with {type:"json"};
import {preparedWgpuRequestSelectionV1} from "../../🧊️wgpu/📋️selection/🟦️.ts";

test("fresh React prepares components before serving its captured overlay",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withPreparedPlaygroundCutChildV1");
 if(!owner)throw Error("Prepared owner required");
 const code=ts.transpileModule(owner.getText(tree).replace("export async function","async function")+";return withPreparedPlaygroundCutChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const stages:string[]=[],record=(event:string)=>stages.push(event);let fail=false;
 const invocation={},control={},dependencyControl={},cut={sourceRoot:"/cut"},overlay={root:"/overlay"},proof={},pending={},held=[{}],batch={},phase={leaseControl:{}},selection=new Set(["gis"]);
 const ports={
  isAbsolute,join,relative,sep,preparedWgpuRequestSelectionV1,requireIssuedResourceControlInvocationV1:()=>{},sameWorkspaceCheckoutV1:()=>true,preparedBootCompleteV1:(_v:string,failed:number)=>failed===0,
  rootDevPlaygroundRequestV1:()=>({sourceCut:true,variant:"gis2d",renderer:"react",profile:"prototype"}),
  readOwnedBuildInvocationV1:()=>({buildMode:"prototype",codeRoot:"/code"}),preparedRendererRequestV1:()=>false,descriptorEmitterPreparedRequestSelectionV1:()=>undefined,
  runPlaygroundStageV1:async()=>({root:"/live/catalog"}),withScriptInvocationCapacityReadyV1:async(_invocation:unknown,run:Function)=>{record("capacity-ready");return run();},generatedScanPortsV1:()=>({}),reactPlaygroundGeneratedArgumentsV1:async()=>[],resolvePlaygroundFilter:()=>({}),loadDevContribution:()=>undefined,advanceScriptInvocation:()=>{},
  retryOnConcurrentEditV1:async(_kind:unknown,body:Function)=>body(),playgroundComponentClosureV1:()=>selection,
  playgroundCatalog:()=>[],componentSnapshotPlanV1:()=>({passes:[]}),scriptInvocationEnvironment:()=>({}),repositoryCargoPreparationStorageV1:()=>({}),
  withOwnedPlaygroundPreparedCutV1:async(_workspace:unknown,_invocation:unknown,_argv:unknown,prepare:Function,body:Function)=>{
   const actual=await prepare(control,async()=>{record("capture");return cut;});return body(cut,control,actual);
  },
  withRepositoryCargoPreparationV1:async(_workspace:unknown,_root:unknown,_invocation:unknown,_control:unknown,_env:unknown,body:Function)=>body({},phase),
  withPreparationCutRetryMappingV1:async(_workspace:unknown,_signal:unknown,body:Function)=>body(),
  withPreparedNativeCargoBatchV1:async(_workspace:unknown,_selections:unknown,_invocation:unknown,_storage:unknown,_phase:unknown,body:Function)=>body(held,batch),
  prepareComponentCutSealV1:async(...args:unknown[])=>{expect(args).toEqual([invocation,cut,phase.leaseControl,held,batch,selection]);record("prepare-proof");return pending;},
  isPreparationCutRetryV1:()=>false,sealPreparedComponentCutV1:()=>proof,requirePreparedComponentCutV1:(actual:unknown)=>expect(actual).toBe(proof),
  withPreparedPlaygroundProductsV1:async(_w:unknown,_i:unknown,_c:unknown,body:Function)=>body(),preflightOwnedPlaygroundSourceOverlayV1:async()=>{record("preflight");if(fail)throw Error("graph admission failed");},preparedBootSelectionsV1:async()=>({grouped:false,selections:[selection]}),requirePreparedFactoryBootOutcomeV1:()=>{},
  withRepositoryCacheStoreV1:async(_workspace:unknown,_partition:unknown,_invocation:unknown,actual:unknown,body:Function)=>{expect(actual).toBe(control);record("dependency-open");try{return await body({},dependencyControl);}finally{record("dependency-close");}},
  withOwnedPlaygroundSourceOverlayV1:async(_invocation:unknown,actual:unknown,phase:unknown,body:Function)=>{expect(actual).toBe(cut);expect(phase).toBe(dependencyControl);record("overlay-open");try{return await body(overlay,dependencyControl);}finally{record("overlay-close");}},
  withOwnedPlaygroundOverlaySealedV1:async(_invocation:unknown,actual:unknown,materialized:unknown,phase:unknown,body:Function)=>{expect(actual).toBe(cut);expect(materialized).toBe(overlay);expect(phase).toBe(dependencyControl);record("pin-open");if(fail)throw Error("graph admission failed");try{return await body();}finally{record("pin-close");}},
  SupportScript:class{async runWithPreparedComponentCutV1(){}},repositoryCargoNetworkV1:()=>({}),buildComponentClosureV1:async()=>{record("components");return{failed:[]};},publishPreparedFontArtifactV1:async()=>{},publishPreparedPlaygroundActivationV1:async()=>{},
  withPreparedComponentDemandV1:(_invocation:unknown,_cut:unknown,phase:unknown,_proof:unknown,_plugins:unknown,body:Function)=>{expect(phase).toBe(control);return body({});},
  withOwnedPlaygroundOverlayChildV1:async(_invocation:unknown,_cut:unknown,actual:unknown,phase:unknown)=>{expect(actual).toBe(overlay);expect(phase).toBe(dependencyControl);record("browser");return {value:{status:0,signal:null}};}
 };
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports)),db=new Database(":memory:");
 const observed=()=>db.query("select group_concat(value,'|') from json_each(?)").values(JSON.stringify(stages))[0]![0];
 try{await run("/live",invocation,["dev"],control,{});expect(observed()).toBe(fixture.stages.join("|"));stages.length=0;fail=true;await expect(run("/live",invocation,["dev"],control,{})).rejects.toThrow("graph admission failed");expect(observed()).toBe(fixture.failureStages.join("|"));}finally{db.close();}
});
