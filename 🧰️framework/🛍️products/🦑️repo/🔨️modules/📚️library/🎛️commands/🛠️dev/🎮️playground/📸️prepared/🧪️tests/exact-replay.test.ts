import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import ts from "typescript";
import fixture from "./exact-replay.json" with {type:"json"};

for(const row of fixture.cases)test(`exact ${row.variant} replay ${row.verified?"retains":"rejects"} the verified emitter`,async()=>{
 const variant=row.variant;
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withPreparedPlaygroundCutChildV1");
 if(!owner)throw Error("Actual prepared playground owner required");
 const code=ts.transpileModule(owner.getText(tree).replace("export async function","async function")+";return withPreparedPlaygroundCutChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const stages:string[]=[],record=(event:string)=>stages.push(event);
 const invocation={},control={},leaseControl={},phase={leaseControl},cut={sourceRoot:"/cut",sourceDigest:fixture.digest},overlay={root:"/overlay"},pdf=variant==="stdio-pdf-1-7",pin={digest:fixture.pdfPin},argv=["dev","playground",variant,"react","prototype",...pdf?["--published-emitter",fixture.pdfPin]:[],"--source-cut="+fixture.digest];
 const held=[{}],batch={},pending={},proof={},selection=new Set(["gis","stdio"]);
 const ports={
   isAbsolute,join,relative,sep,requireIssuedResourceControlInvocationV1:()=>{},sameWorkspaceCheckoutV1:()=>true,preparedBootCompleteV1:(_v:string,failed:number)=>failed===0,
   rootDevPlaygroundRequestV1:()=>({variant,renderer:"react",profile:"prototype",sourceCut:true,sourceCutDigest:fixture.digest,...pdf?{publishedEmitter:fixture.pdfPin}:{}}),
   readOwnedBuildInvocationV1:()=>({buildMode:"prototype",codeRoot:"/code"}),
   preparedRendererRequestV1:()=>false,descriptorEmitterPinArgumentsV1:(value:string)=>{expect(value).toBe(fixture.pdfPin);return pin;},descriptorEmitterPreparedSelectionV1:(_mode:string,pinned:boolean)=>pdf&&!pinned?{manifest:"emitter/Cargo.toml",packages:["emitter"]}:undefined,
   verifyPreparedDescriptorEmitterV1:async(w:unknown,i:unknown,c:unknown,p:unknown,value:unknown)=>{expect([w,i,c,p,value]).toEqual(["/live",invocation,control,proof,pin]);record("verified-pin");if(!row.verified)throw Error("foreign emitter");return pin;},
   buildPreparedDescriptorEmitterV1:async()=>{throw Error("pinned replay rebuilt emitter");},withPreparedPlaygroundProductsV1:async(_w:unknown,_i:unknown,_c:unknown,body:Function)=>body(),
   playgroundComponentClosureV1:()=>selection,
   withRetainedPlaygroundPreparationOverlayV1:async(workspace:string,original:unknown,args:unknown,body:Function)=>{
     expect([workspace,original,args]).toEqual(["/live",invocation,argv]);record("overlay-open");
     try{return await body(cut,overlay,control);}finally{record("overlay-close");}
   },
   retainedPlaygroundCatalogRootV1:async(root:string)=>{expect(root).toBe(cut.sourceRoot);record("catalog-cut");return "/cut/catalog";},
   componentSnapshotPlanV1:(_workspace:string,root:string)=>{expect(root).toBe(cut.sourceRoot);record("plan-cut");return {passes:[{manifest:"/live/Cargo.toml",packages:[{name:"component"}]}]};},
   scriptInvocationEnvironment:()=>({}),repositoryCargoPreparationStorageV1:()=>({}),
   withRepositoryCargoPreparationV1:(workspace:string,root:string,_invocation:unknown,actual:unknown,_environment:unknown,body:Function)=>{
     expect([workspace,root,actual]).toEqual(["/live",overlay.root,control]);record("prepare-overlay");return body({},phase);
   },
   withPreparedNativeCargoBatchV1:async(_workspace:string,selections:unknown,_invocation:unknown,_storage:unknown,actual:unknown,body:Function,retained:unknown)=>{
     expect([selections,actual,retained]).toEqual([[{manifest:"Cargo.toml",packages:["component"]},...pdf?[{manifest:"emitter/Cargo.toml",packages:["emitter"]}]:[]],phase,{cut,overlay}]);record("locked-batch");return body(held,batch);
   },
   prepareComponentCutSealV1:async(...args:unknown[])=>{expect(args).toEqual([invocation,cut,leaseControl,held,batch,selection,overlay]);record("seal-pending");return pending;},
   sealPreparedComponentCutV1:(...args:unknown[])=>{expect(args).toEqual([pending,invocation,leaseControl,control]);record("seal-held");return proof;},
   requirePreparedComponentCutV1:(candidate:unknown)=>expect(candidate).toBe(proof),
   preflightOwnedPlaygroundSourceOverlayV1:async()=>{},
   SupportScript:class{async runWithPreparedComponentCutV1(){}},
   repositoryCargoNetworkV1:()=>({}),buildComponentClosureV1:async(_w:unknown,_s:unknown,options:{emitterPin:unknown})=>{expect(options.emitterPin).toBe(pdf?pin:undefined);record("components");return{failed:[]};},publishPreparedFontArtifactV1:async()=>{},
   publishPreparedPlaygroundActivationV1:async()=>record("activate"),
   withPreparedComponentDemandV1:(_invocation:unknown,_cut:unknown,_control:unknown,_proof:unknown,_plugins:unknown,body:Function)=>body({}),
   withOwnedPlaygroundOverlayChildV1:async(_invocation:unknown,_cut:unknown,actual:unknown)=>{expect(actual).toBe(overlay);record("browser");return {value:{status:0,signal:null}};}
 };
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
 if(!row.verified){await expect(run("/live",invocation,argv,control,{})).rejects.toThrow("foreign emitter");expect(stages).not.toContain("components");expect(stages).not.toContain("browser");return;}
 await run("/live",invocation,argv,control,{});
 const db=new Database(":memory:");
 try{const expected=[...fixture.stages];if(pdf)expected.splice(expected.indexOf("components"),0,"verified-pin");expect(db.query("select group_concat(value,'|') from json_each(?)").values(JSON.stringify(stages))[0]![0]).toBe(expected.join("|"));}finally{db.close();}
});

test("held PDF replay declares the verified emitter in its exact preparation set",async()=>{
 const path=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts"),source=readFileSync(path,"utf8"),tree=ts.createSourceFile("held.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="withPreparedComponentCutV1");if(!node)throw Error("Actual held proof owner required");
 const code=ts.transpileModule(node.getText(tree).replace("export async function","async function")+";return withPreparedComponentCutV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,scopes=new WeakMap<object,any>(),request={variant:"stdio-pdf-1-7",renderer:"react",profile:"prototype",sourceCutDigest:fixture.digest,publishedEmitter:fixture.pdfPin},cut={sourceRoot:"/cut"},invocation={},control={},expected=JSON.stringify(["emitter/Cargo.toml",["emitter"]]);
 const ports={requireIssuedResourceControlInvocationV1:()=>{},readNativeCallerAuthorityV1:()=>({repositoryRoot:"/live",original:{buildMode:"prototype"}}),requireOwnedPlaygroundSourceCutV1:()=>cut,requireOwnedPlaygroundSourceCutRequestV1:()=>request,componentSnapshotPlanV1:()=>({passes:[]}),descriptorEmitterPreparedSelectionV1:(_m:string,pinned:boolean)=>pinned?undefined:{manifest:"emitter/Cargo.toml",packages:["emitter"]},preparedRendererRequestV1:()=>false,relative,scopes,key:(manifest:string,packages:string[])=>JSON.stringify([manifest,[...packages].sort()]),check:(scope:any)=>expect(scope.expected).toEqual([expected])};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));await run(invocation,cut,control,[],new Set(["pdf"]),async(proof:object)=>{expect(scopes.get(proof).expected).toEqual([expected]);});
});
