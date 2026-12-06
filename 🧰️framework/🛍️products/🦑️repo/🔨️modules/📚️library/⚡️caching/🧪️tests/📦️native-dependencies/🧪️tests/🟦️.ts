import {test} from "bun:test";
import nestedFixture from "./nested-envelope.json" with {type:"json"};
import {currentCargoToolInstallEnvironmentV1} from "../../../🚀️bootstrap/📦️dependencies/🏗️native/🎟️capacity/🟦️.ts";
import{stretchedBudgetMillisecondsV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import{withBuildTestInvocationV1}from"@semio-tech/process/testing/invocation";
import{createIssuedResourceControlV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {testNativeDependencies} from "../🟦️.ts";
import {privateRepositoryWorkspaceV1,testCheckoutRootV1} from "../../../../🧪️testing/🧫️private-repository/🟦️.ts";

import {declareLibraryBuildTestEnvelopeV1} from "../../../../🧪️testing/🪪️native-birth/🟦️.ts";
if(!process.env.SEMIO_SCRIPT_PROCESS_INVOCATION)declareLibraryBuildTestEnvelopeV1({suite:"module-tests-processes"});

import {acquireCargoBuildLeaseV1,acquireCargoStoreMaintenanceLeaseV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🔒️lease/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";

test("the actual Native preparation child uses the retained compiler target instead of the original artifact declaration",()=>withBuildTestInvocationV1(async original=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const root=process.cwd(),output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Owned Native fixture output required");
 const file=resolve(import.meta.dir,"../../../📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts"),tree=ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.ESNext,true);
 const prepare=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text==="withRepositoryCargoPreparationV1");
 if(!prepare)throw Error("Actual owned Native preparation required");
 const text=ts.transpileModule(prepare.getText(tree).replace("export ","")+";return withRepositoryCargoPreparationV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const control=createIssuedResourceControlV1(original,"native-fixture:target-custody",30000),target=join(output,"retained-target"),build=join(output,"retained-build"),before=nativeCallerPhaseV1(original,root,control).authority.artifactDirectory;
 const storage={version:1,leaseDirectory:join(output,"leases"),directory:join(output,"preparation"),program:join(output,"prepare")},store={root:output,buildDirectory:build,environment:{CARGO_TARGET_DIR:target,CARGO_BUILD_BUILD_DIR:build,CARGO_BUILD_JOBS:"24",MAKEFLAGS:"-j24",CARGO_MAKEFLAGS:"--jobserver-auth=3,4",MFLAGS:"-j24"},storage:{recheck:async()=>{}}};
 let writerHeld=false;
 const ports={
  nativeCallerPhaseV1,readNativeCallerAuthorityV1,currentCargoToolInstallEnvironmentV1,withRepositoryCompilerRuntimeEntriesV1:(_path:unknown,_inv:unknown,_parent:unknown,run:()=>Promise<unknown>)=>run(),withRequestedIssuedResourceControlV1,
  withRepositoryCompilerStoreV1:(_root:unknown,_mode:unknown,phase:unknown,_env:unknown,body:(store:unknown,control:unknown)=>Promise<unknown>)=>body(store,phase),
  repositoryCargoPreparationStorageV1:()=>storage,requireNativeStoragePathV1,mkdirSync:()=>undefined,scriptResourceProcessEnvironmentV1,acquireCargoBuildLeaseV1,
  withCompilerWorkspaceSharedWriteV1:async(reservation:unknown,directory:string,_control:unknown,body:()=>Promise<unknown>)=>{expect(reservation).toBe(store.storage);expect(directory).toBe(storage.leaseDirectory);writerHeld=true;try{return await body();}finally{writerHeld=false;}},
 };
 const run=new Function(...Object.keys(ports),text)(...Object.values(ports)),db=new Database(":memory:");
 expect(before).not.toBe(target);
 try{
  for(const vector of fixture.ownedTarget)await run(root,root,original,control,{},async(_environment:unknown,phase:ReturnType<typeof nativeCallerPhaseV1>,_store:unknown,_control:unknown,install:(body:()=>Promise<void>)=>Promise<void>)=>{
   const query='select ?1 target, ?2 build';
   const expected=db.query(query).get(target,build);
   const maintenance=(buildDirectory:string)=>acquireCargoStoreMaintenanceLeaseV1({directory:storage.leaseDirectory,buildDirectory,signal:phase.leaseControl.signal,control:phase.leaseControl});
   const launch=async()=>{
    expect(writerHeld,vector.id).toBe(vector.install);
    if(vector.install)for(const path of [target,build])await expect(maintenance(path)).rejects.toThrow(/Resource lease timed out/u);
    const child=await captureOwnedCommandResultV1(process.execPath,["-e",'console.log(JSON.stringify({target:process.env.CARGO_TARGET_DIR,build:process.env.CARGO_BUILD_BUILD_DIR}))'],root,{env:phase.options({...process.env,...vector.requested}).env,control:phase.leaseControl,output:{maximumBytes:4096,maximumLines:16}});
    expect(child.status,vector.id).toBe(0);expect(JSON.parse(child.stdout),vector.id).toEqual(expected);
    if(vector.install){
     const installed=phase.options({...process.env,...vector.requested,CARGO_BUILD_JOBS:"1",MAKEFLAGS:undefined,CARGO_MAKEFLAGS:undefined,MFLAGS:undefined}).env!;
     const observed=await captureOwnedCommandResultV1(process.execPath,["-e",'console.log(JSON.stringify([process.env.CARGO_BUILD_JOBS,process.env.MAKEFLAGS??null,process.env.CARGO_MAKEFLAGS??null,process.env.MFLAGS??null]))'],root,{env:installed,control:phase.leaseControl,output:{maximumBytes:4096,maximumLines:16}});
     expect(observed.status).toBe(0);expect(JSON.parse(observed.stdout)).toEqual(["1",null,null,null]);
    }
   };
   if(vector.install)await install(launch);else await launch();
   for(const path of [target,build])(await maintenance(path)).release();
  });
 }finally{db.close();}
}),20000);

test("complete original native dependency source and preparation receiving laws",async()=>{const repository=await privateRepositoryWorkspaceV1();return repository.invoke(async original=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Original native dependency receiver requires its explicit artifact root");await testNativeDependencies(testCheckoutRootV1(),output,original,createIssuedResourceControlV1(original,"native-dependencies:test-entry",0),repository.root,stretchedBudgetMillisecondsV1(fixture.receivingBudget.probeMilliseconds));
},{maximumElapsedMilliseconds:stretchedBudgetMillisecondsV1(fixture.receivingBudget.invocationMilliseconds)});},stretchedBudgetMillisecondsV1(fixture.receivingBudget.testMilliseconds));

import{expect}from"bun:test";
import ts from"typescript";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import assert from"node:assert/strict";
import{resolve,join}from"node:path";
import{createRequire}from"node:module";
import{realpathSync}from"node:fs";
import{relative,sep}from"node:path";
import{nxAuthorizerWorkspaceCandidateV1,nxAuthorizerWorkspaceIndexV1,resolveNxAuthorizerWorkspaceV1}from"@semio-tech/nx-bootstrap-tools/authorizers/workspace";
import{readNxAuthorizerSourceV1}from"@semio-tech/nx-bootstrap-tools/authorizers";
import{pathToFileURL}from"node:url";
import{nativeCallerPhaseV1}from"../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import{withRequestedIssuedResourceControlV1,createRequestedIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,readIssuedScriptProcessEnvelopeV1,scriptInvocationEnvironment}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import fixture from"./🔣️.json";
import schema from"./🧬️schema.json";
const sourcePath=resolve(import.meta.dir,"../🟦️.ts"),source=ts.createSourceFile(sourcePath,readFileSync(sourcePath,"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS),fn=source.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text==="testNativeDependencies");if(!fn?.body)throw Error("Actual Native dependency fixture owner required");
test("Native dependency fixture uses real cached phases and rejects invalid ingress before storage",()=>withBuildTestInvocationV1(async original=>{expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const parent=createIssuedResourceControlV1(original,"native-fixture:source",20000),before=readIssuedScriptProcessEnvelopeV1(original),db=new Database(":memory:");let selected:ts.Expression|undefined;for(const statement of fn.body!.statements)if(ts.isVariableStatement(statement))for(const declaration of statement.declarationList.declarations)if(ts.isIdentifier(declaration.name)&&declaration.name.text==="phaseFor")selected=declaration.initializer;if(!selected)throw Error("Actual fixture phase cache required");const compile=ts.transpileModule("return "+selected.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,phaseFor=new Function("nativeCallerPhaseV1","createRequestedIssuedResourceControlV1","phaseParent","invocation","storageRoot","fixture","phases",compile)(nativeCallerPhaseV1,createRequestedIssuedResourceControlV1,parent,original,process.cwd(),{originalNativeControl:{maximumElapsedMilliseconds:90000}},new Map())as(signal:AbortSignal)=>ReturnType<typeof nativeCallerPhaseV1>;try{for(const row of fixture.signals){const stop=new AbortController(),first=phaseFor(stop.signal),second=phaseFor(stop.signal);expect(first).toBe(second);expect(first.leaseControl).not.toBe(parent);requireIssuedResourceControlInvocationV1(first.leaseControl,original);expect(Object.is(first.authority.original,original.capabilities)).toBe(true);expect(first.budget()).toBeGreaterThan(0);expect(first.budget()).toBeLessThanOrEqual(20000);if(row.cancel){const reason=Object.freeze(Error(row.id));stop.abort(reason);expect(()=>first.budget()).toThrow(reason);}const sql=db.query("select ?=1 cancelled").get(Number(row.cancel))as{cancelled:number};expect(Boolean(sql.cancelled)).toBe(row.cancel);}const entry=await import("../../../🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts");for(const args of fixture.rejected)await expect(new entry.NativeDependenciesScript(process.cwd(),process.cwd(),original).run(args)).rejects.toThrow();expect(readIssuedScriptProcessEnvelopeV1(original)).toBe(before);}finally{db.close();}}));

test("Native dependency fixture source closure keeps first party and system boundaries",()=>withBuildTestInvocationV1(async original=>{const parent=createIssuedResourceControlV1(original,"native-fixture:source-closure",20000),output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Owned fixture Source output required");const statements:ts.Statement[]=[];for(const statement of fn.body!.statements){if(ts.isVariableStatement(statement)&&statement.declarationList.declarations.some(row=>ts.isIdentifier(row.name)&&row.name.text==="NativeDependenciesScript"||row.name.getText(source).includes("NativeDependenciesScript")))break;if(!statement.getText(source).startsWith("await testWasmBindgenToolSelection("))statements.push(statement);}const text=ts.transpileModule("return async function(workspace,output,invocation,parent,storageRoot=workspace){"+statements.map(row=>row.getText(source).replaceAll("import.meta.dir","importMetaDir")).join("\n")+"};",{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,run=new Function("requireIssuedResourceControlInvocationV1","createRequire","join","resolve","JSON","readFileSync","importMetaDir","assert","readNxAuthorizerSourceV1","relative","realpathSync","sep","nxAuthorizerWorkspaceCandidateV1","nxAuthorizerWorkspaceIndexV1","resolveNxAuthorizerWorkspaceV1","checkResourceLeaseControl",text.replaceAll("import.meta.dir","importMetaDir"))(requireIssuedResourceControlInvocationV1,createRequire,join,resolve,JSON,readFileSync,resolve(import.meta.dir,".."),await import("node:assert/strict"),readNxAuthorizerSourceV1,relative,realpathSync,sep,nxAuthorizerWorkspaceCandidateV1,nxAuthorizerWorkspaceIndexV1,resolveNxAuthorizerWorkspaceV1,checkResourceLeaseControl);await run(process.cwd(),output,original,parent);}));

import{checkResourceLeaseControl}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
test("Native dependency fixture external boundary rejects third party and uncaptured first party",()=>{expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const actual=JSON.parse(readFileSync(resolve(import.meta.dir,"../../🧫️fixtures/📦️native-dependencies/🔣️.json"),"utf8"));expect(actual.systemModules).toEqual(fixture.systemModules);const statement=fn.body!.statements.find(row=>ts.isForOfStatement(row)&&row.getText(source).includes("graph.metafile.outputs"));if(!statement)throw Error("Actual Native fixture external boundary required");const compiled=ts.transpileModule(statement.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,run=new Function("graph","fixture","assert",compiled),db=new Database(":memory:");try{for(const row of fixture.systemCases){let admitted=true;try{run({metafile:{outputs:{fixture:{imports:[{path:row.path}]}}}},actual,assert);}catch{admitted=false;}expect(admitted,row.path).toBe(row.admit);const sql=db.query("select ? like 'node:%' or ? in ('bun:ffi','bun:sqlite') admitted").get(row.path,row.path)as{admitted:number};expect(admitted).toBe(Boolean(sql.admitted));}}finally{db.close();}});

import{scriptResourceProcessEnvironmentV1,readScriptProcessEnvelope}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{createHash}from"node:crypto";
import{readNativeDependencyFixtureReceiptV1,onlyExpectedNativeFixtureFailuresV1}from"../📥️purpose/🟦️.ts";
test("Native dependency fixture negative receipts bind exact finite transport and owned failures",()=>withBuildTestInvocationV1(async original=>{expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const control=createIssuedResourceControlV1(original,"native-fixture:negative-source",20000),wire=scriptResourceProcessEnvironmentV1(control,{}).SEMIO_SCRIPT_PROCESS_INVOCATION!,parent=readScriptProcessEnvelope(JSON.parse(wire),Date.now()),db=new Database(":memory:");try{for(const row of fixture.receipts){const data=JSON.parse(wire);let status:number|null=1,signal:string|null=null,calls=1,reason="expected preparation refusal";if(row.fault==="status")status=0;if(row.fault==="signal")signal="SIGTERM";if(row.fault==="maximum")data.policy.maximumElapsedMilliseconds++;if(row.fault==="deadline")data.deadlineEpochMilliseconds++;if(row.fault==="capabilities")data.capabilities={...data.capabilities,fixture:"foreign"};if(row.fault==="owner")data.policy.owner="foreign";if(row.fault==="calls")calls=2;if(row.fault==="reason")reason="unexpected";if(row.fault==="zero"){data.policy.maximumElapsedMilliseconds=0;data.deadlineEpochMilliseconds=null;}if(row.fault==="null")data.deadlineEpochMilliseconds=null;if(row.fault==="historical")data.deadlineEpochMilliseconds=1;const actual=JSON.stringify(data),receipt={version:1,complete:true,purpose:"mutation",id:"case",calls,reason,wire:actual,wireSha256:row.fault==="digest"?"0".repeat(64):createHash("sha256").update(actual).digest("hex")};let admitted=true;try{readNativeDependencyFixtureReceiptV1(parent,receipt,status,signal,"mutation","case",1,/expected preparation refusal/u);}catch{admitted=false;}expect(admitted,row.fault).toBe(row.admit);const sql=db.query("select ? in ('none','historical') admitted").get(row.fault)as{admitted:number};expect(admitted).toBe(Boolean(sql.admitted));}for(const row of fixture.failures){const primary=Object.freeze(Error("owned expected")),secondary=Object.freeze(Error("unexpected cleanup"));let error:unknown=primary,expected:unknown[]=[primary];if(row.fault==="undefined"){error=undefined;expected=[undefined];}if(row.fault==="aggregate")error=new AggregateError([primary],"owned settlement");if(row.fault==="foreign")error=secondary;if(row.fault==="combined")error=new AggregateError([primary,secondary],"unknown cleanup");if(row.fault==="cause")error=Error("unknown wrapper",{cause:primary});if(row.fault==="cycle"){const aggregate=new AggregateError([],"cycle");aggregate.errors.push(aggregate);error=aggregate;}expect(onlyExpectedNativeFixtureFailuresV1(error,expected),row.fault).toBe(row.admit);const sql=db.query("select ? in ('exact','undefined','aggregate') admitted").get(row.fault)as{admitted:number};expect(onlyExpectedNativeFixtureFailuresV1(error,expected)).toBe(Boolean(sql.admitted));}checkResourceLeaseControl(control);}finally{db.close();}}));

import{transform}from"esbuild";
test("default pinned Cargo tools retain the actual tooling store and second control through provider settlement",()=>withBuildTestInvocationV1(async original=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const ownerPath=resolve(import.meta.dir,"../../../🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts"),tree=ts.createSourceFile(ownerPath,readFileSync(ownerPath,"utf8"),ts.ScriptTarget.Latest,true),owner=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="prepareDependencies"),parameter=owner?.parameters.find(node=>node.name.getText(tree)==="cargoToolsEnvironment");if(!parameter?.initializer)throw Error("Actual default Cargo archive provider required");
 const text="const provider="+parameter.initializer.getText(tree),implementations=[ts.transpileModule(text,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,(await transform(text,{loader:"ts",target:"es2022"})).code],db=new Database(":memory:");
 try{for(const row of fixture.tooling){const oracle=db.query("select 1 opened,?!='store' prepared,?!='store' closed,?='none' accepted").get(row.fault,row.fault,row.fault)as{opened:number;prepared:number;closed:number;accepted:number};expect({...oracle,accepted:Boolean(oracle.accepted)}).toEqual({opened:row.opened,prepared:row.prepared,closed:row.closed,accepted:row.accepted});
 for(const code of implementations){const phase=nativeCallerPhaseV1(original,process.cwd(),createIssuedResourceControlV1(original,"native:tooling-model",20000)),base=Object.freeze({CARGO_HOME:"mutable-cargo-home"}),root="held-tooling-store",primary=Object.freeze(Error(row.fault));let actual:typeof phase.leaseControl|undefined,opened=0,prepared=0,closed=0,holding=false,accepted=false,caught:unknown,providerControl:unknown,portControl:unknown,providerRoot:unknown,providerEnvironment:unknown,providerSignal:unknown,activeAtProvider=false,activeAfterYield=false,settled=false;
  const bindings={workspace:process.cwd(),invocation:original,phase,repositoryCachePartitionRootV1:()=>root,withRepositoryToolingStoreV1:async(workspace:string,invocation:unknown,control:typeof phase.leaseControl,body:(store:unknown,actual:typeof control)=>Promise<unknown>)=>{opened++;expect(workspace).toBe(process.cwd());expect(invocation).toBe(original);expect(control).toBe(phase.leaseControl);if(row.fault==="store")throw primary;const outcome=await withRequestedIssuedResourceControlV1(control,0,async second=>{actual=second;holding=true;const store={root,control:second,storage:{},recheck:async()=>requireIssuedResourceControlInvocationV1(second,original)};try{return{value:await body(store,second)};}catch(error){if(error!==primary)throw error;return{error};}finally{expect(settled).toBe(true);holding=false;closed++;}});if("error"in outcome)throw outcome.error;return outcome.value;},requireNativeStorageReservationV1:()=>undefined,requireIssuedResourceControlInvocationV1,ownedNativeToolPortV1:(environment:unknown,control:typeof phase.leaseControl)=>{portControl=control;requireIssuedResourceControlInvocationV1(control,original);return{environment};},pinnedCargoToolsEnvironmentV1:async(environment:unknown,directory:unknown,_port:unknown,signal:unknown)=>{prepared++;providerEnvironment=environment;providerRoot=directory;providerSignal=signal;providerControl=portControl;activeAtProvider=holding;await new Promise(done=>setTimeout(done,1));activeAfterYield=holding;if(holding)requireIssuedResourceControlInvocationV1(portControl as typeof phase.leaseControl,original);settled=true;if(row.fault==="provider")throw primary;return{...base,prepared:"pinned"};}},run=new Function(...Object.keys(bindings),code+";return provider;")(...Object.values(bindings));try{await run(base);accepted=true;}catch(error){caught=error;}
  expect({opened,prepared,closed,accepted},row.fault).toEqual({opened:row.opened,prepared:row.prepared,closed:row.closed,accepted:row.accepted});expect(holding).toBe(false);if(prepared){expect(activeAtProvider).toBe(true);expect(activeAfterYield).toBe(true);expect(providerControl).toBe(actual);expect(providerSignal).toBe(actual!.signal);expect(providerRoot).toBe(root);expect(providerEnvironment).toBe(base);}if(actual)expect(()=>requireIssuedResourceControlInvocationV1(actual!,original)).toThrow();if(!row.accepted)expect(caught).toBe(primary);
 }}}finally{db.close();}
}),20000);

test("nested native preparation projects the admitted Original when the ambient envelope is absent",()=>withBuildTestInvocationV1(async original=>{
 const path=resolve(import.meta.dir,"../../../🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts"),tree=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find((row):row is ts.ClassDeclaration=>ts.isClassDeclaration(row)&&row.name?.text==="NativeDependenciesScript");
 const method=owner?.members.find((row):row is ts.MethodDeclaration=>ts.isMethodDeclaration(row)&&row.name.getText(tree)==="runWithControl");
 if(!method)throw Error("Actual nested native owner required");
 const text=ts.transpileModule(method.getText(tree).replace("async runWithControl","async function runWithControl")+";return runWithControl;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const root=process.cwd(),db=new Database(":memory:"),control=createIssuedResourceControlV1(original,"native-fixture:envelope",20000);
 const ports={nativeSchema:{$defs:{NativeDependencyKind:{enum:[nestedFixture.kind]}}},requireIssuedResourceControlInvocationV1,findWorkspaceRoot:()=>root,getWorkspaceRoot:()=>root,process:{env:nestedFixture.ambient},scriptInvocationEnvironment,withRepositoryCargoPreparationV1:async(workspace:string,source:string,invocation:unknown,phase:unknown,env:Record<string,string>)=>{
  expect([workspace,source,invocation,phase]).toEqual([root,root,original,control]);
  for(const key of nestedFixture.expected)expect(db.query("select length(?)>0").values(env[key]??"")[0]?.[0]).toBe(1);
  expect(JSON.parse(env.SEMIO_SCRIPT_PROCESS_INVOCATION!)).toEqual(readIssuedScriptProcessEnvelopeV1(original));
 }};
 try{const run=new Function(...Object.keys(ports),text)(...Object.values(ports));await run.call({invocation:original},[nestedFixture.kind],control);}finally{db.close();}
}));
