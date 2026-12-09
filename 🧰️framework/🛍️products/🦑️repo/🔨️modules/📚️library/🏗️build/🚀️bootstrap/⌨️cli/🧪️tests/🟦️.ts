import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};
import {admitsNativeImageDiskRecoveryV1,readNativeRepoRecoveryPlanV1,runNativeRepoRecoveryV1} from "../🟦️.ts";
import imageCases from "./💽️image-recovery/🔣️.json" with {type:"json"};
import imageCapacityCases from "./💽️image-recovery/🌡️capacity.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import * as routing from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1,withBuildCapacityV1} from "../../../🌡️host-capacity/🟦️.ts";
import {newHostCapacityIdV1,recordHostPhasesV1,updateHostEstimateStoreV1,withHostCapacityV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"build-command-line",maximumElapsedMilliseconds:180000});
const protocol=schema.$defs.Protocol.const;
const actualOwner=()=>JSON.parse(readFileSync(join(process.cwd(),protocol.owner,"📋️project.json"),"utf8"));
function actualRecovery(readOwner:(path:string)=>string){
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("recovery.ts",source,ts.ScriptTarget.Latest,true),names=new Set(["readNativeRepoRecoveryPlanV1","nativeRepoRecoveryBuildDescendantsV1","runNativeRepoRecoveryV1"]),functions=tree.statements.filter(node=>ts.isFunctionDeclaration(node)&&node.name&&names.has(node.name.text));expect(functions.length).toBe(names.size);
 const code=ts.transpileModule(functions.map(node=>node.getText(tree).replace(/^export /u,"")).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText,bindings={protocol,schema,join,laneBoundPathV1:(path:string)=>path,captureBoundedSourceRevisionV1:(path:string,maximum:number,text:boolean)=>{expect(maximum).toBe(protocol.maximumOwnerBytes);expect(text).toBe(true);return {text:readOwner(path)};},captureWorkspaceProjectRevisionV1:(root:string)=>({text:readOwner(join(root,"📋️project.json"))}),validateJsonSchemaSubset,requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,checkResourceLeaseControl};
 return new Function(...Object.keys(bindings),code+";return {readNativeRepoRecoveryPlanV1,nativeRepoRecoveryBuildDescendantsV1,runNativeRepoRecoveryV1}")(...Object.values(bindings));
}

test("native recovery uses the authored owner and independent SQLite route oracle",()=>withBuildTestInvocationV1(async original=>{
 const validate=new Ajv({strict:true}).compile(schema.$defs.Case),owner=actualOwner(),db=new Database(":memory:");expect(new Ajv({strict:true}).validate(schema.$defs.Owner,owner)).toBe(true);expect(readNativeRepoRecoveryPlanV1(process.cwd(),["run","repo-mcp:build"])?.target).toBe("build");
 try{db.exec("CREATE TABLE options(value TEXT PRIMARY KEY);CREATE TABLE build_options(value TEXT PRIMARY KEY)");for(const value of protocol.options)db.query("INSERT INTO options VALUES (?)").run(value);for(const value of protocol.buildOnlyOptions)db.query("INSERT INTO build_options VALUES (?)").run(value);
 for(const row of fixture.cases){expect(validate(row),JSON.stringify(validate.errors)).toBe(true);const selected=db.query(`WITH a AS(SELECT key i,value FROM json_each(?1)) SELECT CASE WHEN json_extract(?1,'$[0]')='run' AND json_extract(?1,'$[1]') IN ('repo-mcp:build','repo-mcp:install') AND NOT EXISTS(SELECT 1 FROM a WHERE i>=2 AND value NOT IN(SELECT value FROM options) AND NOT(json_extract(?1,'$[1]')='repo-mcp:build' AND value IN(SELECT value FROM build_options)) AND NOT(value='--output' AND coalesce((SELECT value FROM a n WHERE n.i=a.i+1),'')='stream') AND NOT(value='stream' AND coalesce((SELECT value FROM a p WHERE p.i=a.i-1),'')='--output')) THEN substr(json_extract(?1,'$[1]'),10) ELSE NULL END target`).get(JSON.stringify(row.args)) as {target:string|null};expect(selected.target,row.name).toBe(row.target);
  const manifest=structuredClone(owner);if(row.fault==="owner")manifest.name="foreign";if(row.fault==="command")manifest.targets.build.options.command="bun foreign.ts";if(row.fault==="dependencies")manifest.targets.build.dependsOn=["other"];
  let reads=0;const sut=actualRecovery(path=>{reads++;expect(path).toBe(join("/workspace",protocol.owner,"📋️project.json"));return JSON.stringify(manifest);}),issued=routing.createIssuedResourceControlV1(original,"native-recovery-law",5000),stop=new AbortController();if(row.fault==="abort")stop.abort(Error("native-recovery-cancelled"));const phase=row.fault==="spread"?{...issued}:row.fault==="abort"?routing.createRequestedIssuedResourceControlV1(issued,0,stop.signal):issued,events:string[]=[],failure=Object.freeze({source:"owned-go-failure"});let caught:unknown,failed=false;
  const action=async(name:string,context:any)=>{expect(context.invocation).toBe(original);expect(context.control).toBe(issued);expect(context.root).toBe(join("/workspace",protocol.owner));expect(context.repoRoot).toBe("/workspace");events.push(name);await Promise.resolve();if(row.fault==="reject")throw failure;};
  try{const admitted=await sut.runNativeRepoRecoveryV1("/workspace",row.args,original,phase,{build:(context:any)=>action("build",context),install:(context:any)=>action("install",context),child:async(root:string,args:string[],parent:any,control:any)=>{expect(root).toBe("/workspace");expect(args).toEqual(protocol.buildChild);expect(parent).toBe(original);expect(control).toBe(issued);events.push("child");await Promise.resolve();}});expect(admitted).toBe(row.target!==null);}catch(error){caught=error;failed=true;}
  expect(failed,row.name).toBe(row.fault!=="none");expect(events,row.name).toEqual(row.events);if(row.fault==="reject")expect(caught).toBe(failure);if(row.fault==="spread"||row.fault==="abort"||row.target===null)expect(reads).toBe(0);
  if(row.fault==="none")expect(sut.nativeRepoRecoveryBuildDescendantsV1("/workspace",row.args)).toEqual(row.target==="install"?[protocol.buildChild]:[]);
 }
 }finally{db.close();}
}),60000);

test("native installation awaits the genuine declared child and refuses cancellation before publish",()=>withBuildTestInvocationV1(async original=>{
 const sut=actualRecovery(()=>JSON.stringify(actualOwner())),issued=routing.createIssuedResourceControlV1(original,"native-recovery-gate",5000),stop=new AbortController(),phase=routing.createRequestedIssuedResourceControlV1(issued,0,stop.signal);let release!:()=>void,reached!:()=>void;const gate=new Promise<void>(done=>release=done),entered=new Promise<void>(done=>reached=done),events:string[]=[];
 const task=sut.runNativeRepoRecoveryV1("/workspace",["run","repo-mcp:install"],original,phase,{build:async()=>{throw Error("Parent may not impersonate the child build");},install:async()=>{events.push("install");},child:async(_root:string,_args:string[],parent:any,control:any)=>{expect(parent).toBe(original);expect(control).toBe(phase);events.push("child");reached();await gate;events.push("settled");}});await entered;expect(events).toEqual(["child"]);stop.abort(Error("cancel-after-child"));release();await expect(task).rejects.toThrow();expect(events).toEqual(["child","settled"]);
}));

test("native recovery prebirth closes only the authored build child and retains exact custody",async()=>{
 const {createBuildBootstrapCapabilitiesV1,projectOwnedBuildChildEnvironmentV1}=await import("../../../📥️caller/📤️child/🟦️.ts"),db=new Database(":memory:");
 try{for(const row of fixture.declarations){const args=["run","repo-mcp:"+row.target],capabilities:any=await createBuildBootstrapCapabilitiesV1(process.cwd(),["repo",...args],{SEMIO_BUILD_MODE:row.mode,SEMIO_BUILD_TOOL:row.tool}),expected=JSON.parse((db.query("SELECT json_group_array(json(value)) value FROM (SELECT json_array('repo','run',?1) value UNION ALL SELECT json_array('repo','run','repo-mcp:build') WHERE ?2='install')").get("repo-mcp:"+row.target,row.target) as {value:string}).value);expect(capabilities.launches).toEqual(expected);expect(capabilities.tool).toBe(row.tool);expect(capabilities.buildMode).toBe(row.mode);
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:native-recovery",maximumElapsedMilliseconds:30000},capabilities,Date.now()),async original=>{const phase=routing.createIssuedResourceControlV1(original,"native-recovery-projection",5000),before=routing.readIssuedScriptProcessEnvelopeV1(original),env=await projectOwnedBuildChildEnvironmentV1(process.cwd(),protocol.buildChild,original,phase),child=JSON.parse(env[routing.SCRIPT_PROCESS_INVOCATION_ENV]!);expect(child.capabilities.native).toEqual(capabilities.native);expect(child.capabilities.arguments).toEqual(["repo",...protocol.buildChild]);expect(child.capabilities.launches).toEqual([["repo",...protocol.buildChild]]);expect(child.deadlineEpochMilliseconds).toBeLessThanOrEqual(before.deadlineEpochMilliseconds!);expect(routing.readIssuedScriptProcessEnvelopeV1(original)).toBe(before);await expect(projectOwnedBuildChildEnvironmentV1(process.cwd(),["run","repo-mcp:test"],original,phase)).rejects.toThrow();await expect(projectOwnedBuildChildEnvironmentV1(process.cwd(),[...protocol.buildChild,"--skip-cache"],original,phase)).rejects.toThrow();});
 }}finally{db.close();}
},30000);

test("actual Root entry dispatches native recovery before generic image admission",async()=>{
 const source=readFileSync(new URL("../../../⌨️command/⚙️runtime/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("build.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="runAdmittedBuildInvocationV1");if(!fn)throw Error("Actual Root build dispatch required");
 const code=ts.transpileModule(fn.getText(tree).replace(/^export /u,"").replace(/(await |=>\s*)import\(([^)]+)\)/gu,"$1load($2)").replace(/import\.meta\.url/gu,JSON.stringify(new URL("../../../⌨️command/⚙️runtime/🟦️.ts",import.meta.url).href)),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,{createBuildBootstrapCapabilitiesV1}=await import("../../../📥️caller/📤️child/🟦️.ts"),caller=await import("../../../📥️caller/🟦️.ts"),invocation=await import("../../../🧭️invocation/🟦️.ts"),recovery=await import("../🟦️.ts");
 for(const request of ["repo-mcp:build","repo-mcp:install","repo-cache-retirement:cache-retire-inactive-preview","repo-cache-retirement:cache-retire-inactive","repo-cache-reset:cache-reset-nx","repo-cache-reset:cache-reset-graph","repo-cache-reset:cache-reset-rust","repo-cache-reset:cache-reset-products"]){const args=["run",request],capabilities=await createBuildBootstrapCapabilitiesV1(process.cwd(),["repo",...args],{SEMIO_BUILD_MODE:"prototype",SEMIO_BUILD_TOOL:"nx"});await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:native-recovery-dispatch",maximumElapsedMilliseconds:30000},capabilities,Date.now()),async original=>{const phase=routing.createIssuedResourceControlV1(original,"native-recovery-dispatch",5000);let bodies=0,stores=0;const bindings={profilePhaseV1:(_phase:string,body:()=>unknown)=>body(),profileMarkV1:()=>{},process,console,checkResourceLeaseControl,requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,runOwnedBuildInLeasesV1:async(root:string,actualArgs:string[],actualOriginal:any,actualPhase:any)=>{expect(root).toBe(process.cwd());expect(actualArgs).toEqual(args);expect(actualOriginal).toBe(original);expect(actualPhase).toBe(phase);bodies++;await Promise.resolve();},load:async(path:string)=>{if(path==="../../📥️caller/🟦️.ts")return caller;if(path==="../../🧭️invocation/🟦️.ts")return invocation;if(path==="../../🚀️bootstrap/⌨️cli/🟦️.ts")return recovery;stores++;throw Error("Generic image or graph import reached during native recovery: "+path);}};const run=new Function(...Object.keys(bindings),code+";return runAdmittedBuildInvocationV1")(...Object.values(bindings));await run(process.cwd(),args,original,phase);expect(bodies).toBe(1);expect(stores).toBe(0);});}
},30000);


test("early current maintenance agrees with neutral selection and refuses changed owner or authority before effects",()=>withBuildTestInvocationV1(async original=>{
 const owner=JSON.parse(readFileSync(join(process.cwd(),protocol.maintenance.owner,"📋️project.json"),"utf8")),validate=new Ajv({strict:true}).compile(schema.$defs.MaintenanceCase),database=new Database(":memory:");expect(new Ajv({strict:true}).validate(schema.$defs.MaintenanceOwner,owner)).toBe(true);expect(readNativeRepoRecoveryPlanV1(process.cwd(),["run","repo-cache-retirement:cache-retire-inactive-preview"])?.target).toBe("preview");expect(readNativeRepoRecoveryPlanV1(process.cwd(),["run","repo-cache-retirement:cache-retire-inactive"])?.target).toBe("retire");
 try{database.exec("CREATE TABLE options(value TEXT PRIMARY KEY)");for(const value of protocol.options)database.query("INSERT INTO options VALUES(?)").run(value);
  for(const row of fixture.maintenance){expect(validate(row),JSON.stringify(validate.errors)).toBe(true);const oracle=database.query("WITH a AS(SELECT key i,value FROM json_each(?1)) SELECT CASE WHEN json_extract(?1,'$[0]')='run' AND json_extract(?1,'$[1]') IN ('repo-cache-retirement:cache-retire-inactive-preview','repo-cache-retirement:cache-retire-inactive') AND NOT EXISTS(SELECT 1 FROM a WHERE i>=2 AND value NOT IN(SELECT value FROM options) AND NOT(value='--output' AND coalesce((SELECT value FROM a n WHERE n.i=a.i+1),'')='stream') AND NOT(value='stream' AND coalesce((SELECT value FROM a p WHERE p.i=a.i-1),'')='--output')) THEN CASE WHEN json_extract(?1,'$[1]')='repo-cache-retirement:cache-retire-inactive-preview' THEN 'preview' ELSE 'retire' END ELSE NULL END target").get(JSON.stringify(row.args)) as {target:string|null};expect(oracle.target,row.name).toBe(row.target);
   const manifest=structuredClone(owner),selected=manifest.targets['cache-retire-inactive-preview'];if(row.fault==="owner")manifest.name="foreign";if(row.fault==="command")selected.options.command="bun foreign.ts";if(row.fault==="dependencies")selected.dependsOn=["other"];if(row.fault==="cwd")selected.options.cwd="foreign";if(row.fault==="forward")selected.options.forwardAllArgs=true;if(row.fault==="source")selected.metadata.semio.execution.kind="orchestration";
   let reads=0;const sut=actualRecovery(path=>{reads++;expect(path).toBe(join("/workspace",protocol.maintenance.owner,"📋️project.json"));if(row.fault==="capture")throw Error("Physical bounded capture refused");return JSON.stringify(manifest);}),issued=routing.createIssuedResourceControlV1(original,"maintenance-recovery",5000),stop=new AbortController();if(row.fault==="abort")stop.abort(Error("maintenance-cancelled"));const phase=row.fault==="spread"?{...issued}:row.fault==="abort"?routing.createRequestedIssuedResourceControlV1(issued,0,stop.signal):issued,failure=Object.freeze({owner:"maintenance-refusal"}),events:string[]=[];let failed=false,caught:unknown;
   try{const result=await sut.runNativeRepoRecoveryV1("/workspace",row.args,original,phase,{maintenance:async(context:any,operation:string)=>{expect(context.invocation).toBe(original);expect(context.control).toBe(issued);expect(context.root).toBe(join("/workspace",protocol.maintenance.scriptRoot));expect(context.repoRoot).toBe("/workspace");expect<unknown>(operation).toBe(row.target);events.push(operation);await Promise.resolve();if(row.fault==="reject")throw failure;},build:async()=>{throw Error("Foreign build port reached");},install:async()=>{throw Error("Foreign install port reached");},child:async()=>{throw Error("Undeclared maintenance child reached");}});expect(result).toBe(row.target!==null);}catch(error){failed=true;caught=error;}
   expect(failed,row.name).toBe(row.fault!=="none");expect(events,row.name).toEqual(row.target!==null&&["none","reject"].includes(row.fault)?[row.target]:[]);if(row.fault==="reject")expect(caught).toBe(failure);if(row.fault==="spread"||row.fault==="abort"||row.target===null)expect(reads).toBe(0);if(row.fault==="none")expect(sut.nativeRepoRecoveryBuildDescendantsV1("/workspace",row.args)).toEqual([]);
  }
 }finally{database.close();}
}));

test("current maintenance prebirth declares only its exact launch across modes and tools",async()=>{
 const {createBuildBootstrapCapabilitiesV1,projectOwnedBuildChildEnvironmentV1}=await import("../../../📥️caller/📤️child/🟦️.ts"),db=new Database(":memory:");
 try{for(const mode of ["prototype","release"])for(const tool of ["nx","bazel"])for(const group of [protocol.maintenance,protocol.reset])for(const target of Object.keys(group.targets)){const args=["run",group.project+":"+target],capabilities=await createBuildBootstrapCapabilitiesV1(process.cwd(),["repo",...args],{SEMIO_BUILD_MODE:mode,SEMIO_BUILD_TOOL:tool}),expected=JSON.parse((db.query("SELECT json_array(json_array('repo','run',?)) value").get(group.project+":"+target) as {value:string}).value);expect(capabilities.launches).toEqual(expected);expect<string>(capabilities.buildMode).toBe(mode);expect<string>(capabilities.tool).toBe(tool);
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:current-maintenance",maximumElapsedMilliseconds:30000},capabilities,Date.now()),async original=>{const phase=routing.createIssuedResourceControlV1(original,"maintenance-projection",5000),before=routing.readIssuedScriptProcessEnvelopeV1(original);for(const request of [["run","repo-mcp:build"],["run","repo-cache-retirement:cache-retire-inactive-historical"],[...args,"--force"]])await expect(projectOwnedBuildChildEnvironmentV1(process.cwd(),request,original,phase)).rejects.toThrow();expect(routing.readIssuedScriptProcessEnvelopeV1(original)).toBe(before);expect((original.capabilities as typeof capabilities).native).toEqual(capabilities.native);});
 }}finally{db.close();}
},30000);


test("inactive Nx reset reaches only the fixed owner before graph admission under the actual Original",()=>withBuildTestInvocationV1(async original=>{const owner=JSON.parse(readFileSync(join(process.cwd(),protocol.reset.owner,"📋️project.json"),"utf8")),validate=new Ajv({strict:true}).compile(schema.$defs.ResetCase),db=new Database(":memory:");expect(new Ajv({strict:true}).validate(schema.$defs.ResetOwner,owner)).toBe(true);expect(readNativeRepoRecoveryPlanV1(process.cwd(),["run","repo-cache-reset:cache-reset-nx"])?.kind).toBe("cache-reset");try{const driverSource=readFileSync(new URL("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts",import.meta.url),"utf8"),driverTree=ts.createSourceFile("reset.ts",driverSource,ts.ScriptTarget.Latest,true),profileFunction=driverTree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="readInactiveRepositoryCacheResetProfileV1");if(!profileFunction)throw Error("Actual closed reset profile selector required");const resetSchema=JSON.parse(readFileSync(new URL("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧬️schema/🔣️.json",import.meta.url),"utf8")),profileCode=ts.transpileModule(profileFunction.getText(driverTree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,readProfile=new Function("schema",profileCode+";return readInactiveRepositoryCacheResetProfileV1")(resetSchema),validateProfile=new Ajv({strict:true}).compile(schema.$defs.ResetArgumentsCase);for(const row of fixture.resetArguments){expect(validateProfile(row),row.name).toBe(true);const oracle=db.query("SELECT CASE WHEN json_array_length(?1)=1 AND json_extract(?1,'$[0]') IN ('graph','nx','rust','products','dependencies') THEN json_extract(?1,'$[0]') ELSE NULL END profile").get(JSON.stringify(row.args))as{profile:string|null};expect(oracle.profile,row.name).toBe(row.profile);if(row.profile===null)expect(()=>readProfile(row.args),row.name).toThrow();else expect(readProfile(row.args),row.name).toBe(row.profile);}for(const row of fixture.reset){expect(validate(row),row.name).toBe(true);const oracle=db.query("WITH a AS(SELECT key i,value FROM json_each(?1)) SELECT CASE WHEN json_extract(?1,'$[0]')='run' AND json_extract(?1,'$[1]') IN ('repo-cache-reset:cache-reset-graph','repo-cache-reset:cache-reset-nx','repo-cache-reset:cache-reset-rust','repo-cache-reset:cache-reset-products') AND NOT EXISTS(SELECT 1 FROM a WHERE i>=2 AND value NOT IN(SELECT value FROM json_each(?2)) AND NOT(value='--output' AND coalesce((SELECT value FROM a n WHERE n.i=a.i+1),'')='stream') AND NOT(value='stream' AND coalesce((SELECT value FROM a p WHERE p.i=a.i-1),'')='--output')) THEN substr(json_extract(?1,'$[1]'),30) ELSE NULL END target").get(JSON.stringify(row.args),JSON.stringify(protocol.options))as{target:string|null};expect(oracle.target,row.name).toBe(row.target);const manifest=structuredClone(owner),target=manifest.targets[row.args[1]?.split(':')[1]??'cache-reset-nx'];if(row.fault==="owner")manifest.name="foreign";if(row.fault==="command")target.options.command="bun foreign.ts";if(row.fault==="dependencies")target.dependsOn=["other"];if(row.fault==="outputs")target.outputs=["foreign"];if(row.fault==="cache")target.cache=true;if(row.fault==="cwd")target.options.cwd="foreign";if(row.fault==="forward")target.options.forwardAllArgs=true;if(row.fault==="source")target.metadata.semio.execution.kind="orchestration";let reads=0,calls=0,failed=false,error:unknown;const primary=Object.freeze({reset:row.name}),sut=actualRecovery(path=>{reads++;expect(path).toBe(join("/workspace",protocol.reset.owner,"📋️project.json"));if(row.fault==="capture")throw primary;return JSON.stringify(manifest);}),issued=routing.createIssuedResourceControlV1(original,"nx-reset-dispatch",5000),stop=new AbortController();if(row.fault==="abort")stop.abort(primary);const phase=row.fault==="spread"?{...issued}:row.fault==="abort"?routing.createRequestedIssuedResourceControlV1(issued,0,stop.signal):issued;try{const admitted=await sut.runNativeRepoRecoveryV1("/workspace",row.args,original,phase,{reset:async(context:any,profile:string)=>{calls++;expect<unknown>(profile).toBe(row.target);expect(context.root).toBe(join("/workspace",protocol.reset.scriptRoot));expect(context.repoRoot).toBe("/workspace");expect(context.invocation).toBe(original);expect(context.control).toBe(issued);await Promise.resolve();if(row.fault==="reject")throw primary;}});expect(admitted,row.name).toBe(row.target!==null);}catch(value){failed=true;error=value;}expect(failed,row.name).toBe(row.fault!=="none");expect(calls,row.name).toBe(row.target!==null&&(row.fault==="none"||row.fault==="reject")?1:0);if(["capture","reject"].includes(row.fault))expect(Object.is(error,primary),row.name).toBe(true);else if(failed&&!["spread","abort"].includes(row.fault))expect((error as Error).message,row.name).toBe("Exact authored native recovery owner and dependencies required");if(row.target===null||["spread","abort"].includes(row.fault))expect(reads,row.name).toBe(0);if(row.fault==="none")expect(sut.nativeRepoRecoveryBuildDescendantsV1("/workspace",row.args)).toEqual([]);}}finally{db.close();}}));


test("capacity-admitted recovery retains the actual captured dispatcher and bypasses Graph admission",async()=>{
 const root=process.cwd(),{captureCompilerBuildSourceClosureV1}=await import("../../../📥️source/🔏️closure/🏗️compiler/🟦️.ts"),{default:authorizerSchema}=await import("../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json"),{grantedBuildArgumentsV1}=await import("../../../🌡️host-capacity/🟦️.ts"),{normalizeBuildOptionsV1}=await import("../../../⚙️operations/🔤️options/🟦️.ts"),{repositoryCommandKernelV1,repositoryCommandKernelKeyV1}=await import("../../../⌨️command/🧭️selection/🟦️.ts"),{createBuildBootstrapCapabilitiesV1}=await import("../../../📥️caller/📤️child/🟦️.ts"),caller=await import("../../../📥️caller/🟦️.ts"),invocation=await import("../../../🧭️invocation/🟦️.ts"),{physicalSourceOriginV1}=await import("../../../📥️inputs/🔏️revision/🟨️.mjs"),origin=physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta & {semioPhysicalSourceURL?:string}).semioPhysicalSourceURL);
 const actual=(relative:string,name:string)=>{const source=readFileSync(new URL(relative,origin),"utf8"),tree=ts.createSourceFile(name+".ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);if(!fn)throw Error("Actual recovery dispatcher required: "+name);return ts.transpileModule(fn.getText(tree).replace(/^export /u,"").replace(/(await |=>\s*)import\(([^)]+)\)/gu,"$1load($2)").replace(/import\.meta\.url/gu,JSON.stringify(new URL("../../../⌨️command/⚙️runtime/🟦️.ts",import.meta.url).href)),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replace(/\bimport\(/gu,"load(")+";return "+name;},outer=actual("../../../⌨️command/🏃️invocation/🟦️.ts","runOwnedBuildInvocationV1"),inner=actual("../../../⌨️command/⚙️runtime/🟦️.ts","runAdmittedBuildInvocationV1"),db=new Database(":memory:"),validate=new Ajv({strict:true}).compile({...schema.$defs.CapacityCase,$defs:schema.$defs}),owners=new Map([protocol.owner,protocol.maintenance.owner,protocol.reset.owner].map(owner=>[join(root,owner,"📋️project.json"),readFileSync(join(root,owner,"📋️project.json"),"utf8")])),sut=actualRecovery(path=>{const value=owners.get(path);if(value===undefined)throw Error("Undeclared recovery owner read");return value;});
 let captureChecked=false;try{for(const row of fixture.capacity){expect(validate(row),JSON.stringify(validate.errors)).toBe(true);const args=row.grant===null?row.args:grantedBuildArgumentsV1(row.args,"run",row.grant),oracle=db.query("WITH a AS(SELECT key i,value FROM json_each(?1)), p AS(SELECT value,substr(value,12) jobs FROM a WHERE value LIKE '--parallel=%') SELECT CASE WHEN json_extract(?1,'$[0]')='run' AND json_extract(?1,'$[1]') IN ('repo-mcp:build','repo-mcp:install','repo-cache-retirement:cache-retire-inactive-preview','repo-cache-retirement:cache-retire-inactive','repo-cache-reset:cache-reset-graph','repo-cache-reset:cache-reset-nx','repo-cache-reset:cache-reset-rust','repo-cache-reset:cache-reset-products') AND (SELECT count(*) FROM p)=1 AND NOT EXISTS(SELECT 1 FROM p WHERE jobs='' OR jobs GLOB '*[^0-9]*' OR substr(jobs,1,1)='0' OR length(jobs)>16 OR CAST(jobs AS INTEGER)>9007199254740991) AND NOT EXISTS(SELECT 1 FROM a WHERE i>=2 AND value NOT LIKE '--parallel=%' AND value NOT IN(SELECT value FROM json_each(?2))) THEN CASE json_extract(?1,'$[1]') WHEN 'repo-mcp:build' THEN 'build' WHEN 'repo-mcp:install' THEN 'install' WHEN 'repo-cache-retirement:cache-retire-inactive-preview' THEN 'preview' WHEN 'repo-cache-retirement:cache-retire-inactive' THEN 'retire' WHEN 'repo-cache-reset:cache-reset-graph' THEN 'graph' WHEN 'repo-cache-reset:cache-reset-nx' THEN 'nx' WHEN 'repo-cache-reset:cache-reset-rust' THEN 'rust' ELSE 'products' END ELSE NULL END target").get(JSON.stringify(args),JSON.stringify(protocol.options))as{target:string|null};expect(oracle.target,row.name).toBe(row.target);expect(sut.readNativeRepoRecoveryPlanV1(root,args)?.target??null,row.name).toBe(row.target);if(row.grant===null)continue;
 const capabilities=await createBuildBootstrapCapabilitiesV1(root,["repo",...args],{SEMIO_BUILD_MODE:"release",SEMIO_BUILD_TOOL:"nx"});await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:capacity-recovery",maximumElapsedMilliseconds:60000},capabilities,Date.now()),async original=>{const phase=routing.createIssuedResourceControlV1(original,"capacity-recovery",30000),before=routing.readIssuedScriptProcessEnvelopeV1(original);
 if(!captureChecked){
  expect(new Ajv({strict:true}).validate(schema.$defs.RecoveryCaptureCase,fixture.capture)).toBe(true);const declaration=authorizerSchema.$defs.RuntimeDataCompanions.const.filter(row=>row.owner===fixture.capture.owner);expect(declaration).toHaveLength(1);expect([...declaration[0]!.paths].sort()).toEqual(fixture.capture.documents.map(row=>row.path).sort());
  const snapshot=await captureCompilerBuildSourceClosureV1(root,fixture.capture.entry,original,phase),files=new Map(snapshot.files.map(row=>[row.path,row])),ownerModule=files.get(fixture.capture.owner);expect(snapshot.entry).toBe(fixture.capture.entry);expect(ownerModule).toBeDefined();let capturedReads=0;const capturedRecovery=actualRecovery(path=>{const name=path.slice(root.length+1).replaceAll("\\","/"),row=files.get(name);if(!fixture.capture.documents.some(document=>document.path===name)||!row)throw Error("Exact captured recovery manifest DATA required");capturedReads++;return Buffer.from(row.base64,"base64").toString("utf8");});
  for(const document of fixture.capture.documents){const row=files.get(document.path);if(!row)throw Error("Real compiler omitted recovery manifest: "+document.path);const bytes=Buffer.from(row.base64,"base64");expect(new Bun.CryptoHasher("sha256").update(bytes).digest("hex")).toBe(row.sha256);const projection=JSON.parse(bytes.toString("utf8")),contract=document.kind==="cache-reset"?schema.$defs.ResetOwner:document.kind==="maintenance"?schema.$defs.MaintenanceOwner:document.kind==="terminal-hook"?schema.$defs.TerminalHookTarget:schema.$defs.Owner;expect(new Ajv({strict:true}).validate(contract,document.kind==="terminal-hook"?projection.targets[document.request.split(":")[1]!]:projection)).toBe(true);expect(Object.values(ownerModule!.imports)).not.toContain(document.path);const selected=capturedRecovery.readNativeRepoRecoveryPlanV1(root,grantedBuildArgumentsV1(["run",document.request],"run",1));expect({kind:selected?.kind,target:selected?.target}).toEqual({kind:document.kind,target:document.target});}
  expect(capturedReads).toBe(fixture.capture.documents.length);for(const foreign of fixture.capture.foreign)expect(files.has(foreign)).toBe(false);captureChecked=true;
 }
 let capacity=0,captures=0,ownersCalled=0,graph=0;const owner=async(context:any,target:string)=>{expect(context.invocation).toBe(original);expect(context.control).toBe(phase);expect(target).toBe(row.target);ownersCalled++;await Promise.resolve();},ports={reset:owner,maintenance:owner,build:(context:any)=>owner(context,"build"),install:(context:any)=>owner(context,"install"),child:async(_root:string,_args:string[],actualOriginal:any,actualPhase:any)=>{expect(actualOriginal).toBe(original);expect(actualPhase).toBe(phase);}},innerBindings={profilePhaseV1:(_phase:string,body:()=>unknown)=>body(),profileMarkV1:()=>{},process,console,requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,checkResourceLeaseControl,runOwnedBuildInLeasesV1:async(actualRoot:string,actualArgs:string[],actualOriginal:any,actualPhase:any)=>{expect(actualRoot).toBe(root);expect(actualArgs).toEqual(args);expect(await sut.runNativeRepoRecoveryV1(actualRoot,actualArgs,actualOriginal,actualPhase,ports)).toBe(true);},withRepositoryCommandDiagnosticsV1:async()=>{graph++;throw Error("Generic Graph admission sentinel");},load:async(path:string)=>{if(path==="../../📥️caller/🟦️.ts")return caller;if(path==="../../🧭️invocation/🟦️.ts")return invocation;if(path==="../../🚀️bootstrap/⌨️cli/🟦️.ts")return sut;throw Error("Unexpected runtime module: "+path);}},runInner=new Function(...Object.keys(innerBindings),inner)(...Object.values(innerBindings)),executeImplementationV1=async(actualRoot:string,entry:string,actualArgs:string[],actualOriginal:any,actualPhase:any)=>{captures++;expect(actualRoot).toBe(root);expect(entry).toBe(repositoryCommandKernelKeyV1(repositoryCommandKernelV1(args,process.env).entry));expect(actualArgs).toEqual(args);expect(actualOriginal).toBe(original);expect(actualPhase).toBe(phase);await runInner(actualRoot,actualArgs,actualOriginal,actualPhase);},outerBindings={profilePhaseV1:(_phase:string,body:()=>unknown)=>body(),profileMarkV1:()=>{},process,repositoryCommandKernelV1,repositoryCommandKernelKeyV1,relative:(await import("node:path")).relative,load:async(path:string)=>{
 if(path==="../../🧹️cache-gc/🛌️idle/🔒️single/🟦️.ts")return import("../../../🧹️cache-gc/🛌️idle/🔒️single/🟦️.ts");
 if(path==="../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts")return {waitForHealthyTreeV1:async(options:any)=>{expect(options.root).toBe(root);expect(options.signal).toBe(phase.signal);}};
 if(path==="../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"||path==="../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts")return import(new URL(path,new URL("../../../⌨️command/🏃️invocation/🟦️.ts",origin)).href);
 if(path==="../../🏛️sealed/📥️execution/🟦️.ts")return {executeImplementationV1};if(path==="../../⚙️operations/🔤️options/🟦️.ts")return {normalizeBuildOptionsV1};if(path==="../../📥️inputs/🔏️revision/🟨️.mjs")return {withImplementationPinV1:(body:()=>Promise<void>)=>body()};if(path==="../../🌡️host-capacity/🟦️.ts")return {isBuildCapacityJoinedV1:()=>false,reportBuildCapacityJoinedV1:()=>0,withBuildCapacityV1:async(typed:string[],_environment:any,body:any,options:any)=>{capacity++;expect(typed).toEqual(args);expect(options.control).toBe(phase);await body({args:grantedBuildArgumentsV1(typed,"run",row.grant!),handle:{jobs:row.grant}});}};throw Error("Unexpected outer module: "+path);}},run=new Function(...Object.keys(outerBindings),outer)(...Object.values(outerBindings));await run(root,args,original,phase);expect([capacity,captures,ownersCalled,graph]).toEqual([1,1,1,0]);expect(routing.readIssuedScriptProcessEnvelopeV1(original)).toBe(before);expect(phase.remainingMilliseconds()).toBeLessThanOrEqual(30000);});
 }expect(captureChecked).toBe(true);}finally{db.close();}
},60000);

test("the public terminal hooks use one script grant while workspace setup keeps its dependency graph",async()=>{
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifact)throw Error("Admitted test artifact directory required");
 const root=process.cwd(),privateRoot=mkdtempSync(join(artifact,"ct-")),policy=BUILD_HOST_CAPACITY_POLICY_V1;
 const {invocationPlanRequestV1}=await import("../../../🧭️invocation/🛰️plan/🟦️.ts"),{createBuildBootstrapCapabilitiesV1}=await import("../../../📥️caller/📤️child/🟦️.ts");
 const validate=new Ajv({strict:true}).compile(schema.$defs.TerminalHookCase),db=new Database(":memory:");
 const project=JSON.parse(readFileSync(join(root,"📋️project.json"),"utf8"));
 const hooks=JSON.parse(readFileSync(join(root,".devcontainer/devcontainer.json"),"utf8"));
 const workspaceSetup=JSON.parse(readFileSync(new URL("../../../../⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🧫️fixtures/🚀️runtime-bootstrap/🔣️.json",import.meta.url),"utf8"));
 try{
  expect(project.targets.setup.dependsOn).toEqual(workspaceSetup.postCreateDependsOn);
  expect(hooks.postCreateCommand).toEqual(workspaceSetup.postCreateCommand);
  expect((await invocationPlanRequestV1(root,["run","workspace:setup"],{SEMIO_BUILD_TOOL:"semio"}))?.targets).toEqual(["workspace:setup"]);
  expect((await invocationPlanRequestV1(root,["run","workspace:setup-devcontainer-start","--dry-run"],{SEMIO_BUILD_TOOL:"semio"}))?.targets).toEqual(["workspace:setup-devcontainer-start"]);
  const sample=async()=>({host:{version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:2000,openFilesMaximum:245760,attachedImages:0} as HostSampleV1,swappedOutMegabytes:0});
  for(const entry of fixture.terminalHooks){
   expect(validate(entry),JSON.stringify(validate.errors)).toBe(true);
   const row=db.query("SELECT CASE WHEN json_extract(?1,'$[0]')='run' AND (json_array_length(?1)=2 OR (json_array_length(?1)=3 AND json_extract(?1,'$[2]')='--parallel=1')) THEN CASE json_extract(?1,'$[1]') WHEN ?2 THEN 'start' WHEN ?3 THEN 'attach' ELSE NULL END ELSE NULL END hook").get(JSON.stringify(entry.arguments),hooks.postStartCommand[2],hooks.postAttachCommand[2]) as {hook:string|null};
   expect(row.hook).toBe(entry.hook);
   const plan=readNativeRepoRecoveryPlanV1(root,entry.arguments);
   if(entry.hook===null){expect(plan).toBeUndefined();continue;}
   if(entry.hook!=="start"&&entry.hook!=="attach")throw Error("Invalid terminal hook fixture");
   expect(plan).toEqual({kind:"terminal-hook",target:entry.hook,owner:root});
   const environment={SEMIO_HOST_CAPACITY_DIRECTORY:privateRoot,SEMIO_BUILD_TOOL:"semio",SEMIO_LANGUAGE:"en"};
   expect(await invocationPlanRequestV1(root,entry.arguments,environment)).toBeUndefined();
   const capabilities=await createBuildBootstrapCapabilitiesV1(root,["repo",...entry.arguments],environment);
   await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:terminal-hook",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>{
    const phase=routing.createIssuedResourceControlV1(original,"terminal-hook",5000);
    await withBuildCapacityV1(entry.arguments,environment,async granted=>{
     expect(granted.handle!.reservedMegabytes).toBe(policy.kinds.script.megabytes);
     expect(granted.handle!.jobs).toBe(1);
     expect(granted.args).toEqual(entry.arguments);
     let ran=0;
     expect(await runNativeRepoRecoveryV1(root,granted.args,original,phase,{terminalHook:async(context,step)=>{
      expect(context.invocation).toBe(original);expect(context.control).toBe(phase);expect(step).toBe(entry.hook as "start"|"attach");ran++;
     }})).toBe(true);
     expect(ran).toBe(1);
    },{repositoryRoot:root,directory:privateRoot,policy,sample,observe:async()=>160,write:()=>{},disk:{partition:()=>undefined}});
   });
  }
  const environment={SEMIO_HOST_CAPACITY_DIRECTORY:privateRoot,SEMIO_BUILD_TOOL:"semio",SEMIO_LANGUAGE:"en"};
  const ports={directory:privateRoot,policy,sample,observe:async()=>160,write:()=>{}};
  const budget=policy.kinds.script.megabytes/2,control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>{}};
  await withHostCapacityV1({...ports,environment,control,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",fixedMegabytes:budget,minimumJobs:1,preferredJobs:1,perJobMegabytes:0,cpuPerJob:1}},async parent=>{
   expect(parent.reservedMegabytes).toBe(budget);
   const inherited={...environment,...parent.environment};
   await expect(withBuildCapacityV1(fixture.terminalHooks[0]!.arguments,inherited,async()=>{throw Error("Underfunded hook reached the body");},{...ports,repositoryRoot:root,disk:{partition:()=>undefined}})).rejects.toThrow("the-inherited-grant-cannot-fund-the-devcontainer");
  });
  const privateProject=join(privateRoot,"📋️project.json");
  writeFileSync(privateProject,JSON.stringify(project));
  expect(readNativeRepoRecoveryPlanV1(privateRoot,fixture.terminalHooks[0]!.arguments)?.kind).toBe("terminal-hook");
  project.targets["setup-devcontainer-start"].dependsOn=["prepare"];
  writeFileSync(privateProject,JSON.stringify(project));
  expect(()=>readNativeRepoRecoveryPlanV1(privateRoot,fixture.terminalHooks[0]!.arguments)).toThrow("Exact dependency-free devcontainer hook required");
 }finally{db.close();rmSync(privateRoot,{recursive:true,force:true});}
},30000);

test("native recovery asks the injected provider only for the ports of the selected plan",()=>withBuildTestInvocationV1(async original=>{
 const sut=actualRecovery(()=>JSON.stringify(actualOwner())),issued=routing.createIssuedResourceControlV1(original,"native-recovery-provider",5000),plans:string[]=[],events:string[]=[];
 const provider=async(plan:{kind:string;target:string})=>{plans.push(plan.kind+":"+plan.target);return{build:async()=>{events.push("build");}};};
 expect(await sut.runNativeRepoRecoveryV1("/workspace",["run","repo-mcp:build"],original,issued,provider)).toBe(true);
 expect(plans).toEqual(["frontend:build"]);expect(events).toEqual(["build"]);
 expect(await sut.runNativeRepoRecoveryV1("/workspace",["run","unrelated:build"],original,issued,provider)).toBe(false);
 expect(plans).toEqual(["frontend:build"]);expect(events).toEqual(["build"]);
}));


test("Native image ingress admits verified automatic recovery and owner-protected manual reclaim",async()=>{
 const root=process.cwd(),manifest=JSON.parse(readFileSync(join(root,protocol.reset.owner,"📋️project.json"),"utf8")),db=new Database(":memory:");
 const query=db.query(`WITH f AS (SELECT json_extract(?1,'$.args[0]') verb,json_extract(?1,'$.args[1]') target,json_array_length(?1,'$.args') n)
 SELECT verb='run' AND n=2 AND target IN ('repo-cache-reset:cache-regrow-rust','repo-cache-reset:cache-reclaim-rust','repo-cache-reset:cache-reclaim-wait-rust')
 AND json_extract(?1,'$.platform')='darwin'
 AND ((target='repo-cache-reset:cache-reclaim-rust' AND json_extract(?1,'$.marked')=0
 AND json_type(?1,'$.request')='null' AND json_type(?1,'$.volume')='object')
 OR (target='repo-cache-reset:cache-reclaim-wait-rust' AND json_extract(?1,'$.marked')=0 AND json_type(?1,'$.request')='null'
 AND json_extract(?1,'$.volume.availableBytes')<51539607552)
 OR (target<>'repo-cache-reset:cache-reclaim-wait-rust' AND json_extract(?1,'$.marked')=1 AND coalesce(json_extract(?1,'$.request.device')=json_extract(?1,'$.volume.device')
 AND json_extract(?1,'$.volume.availableBytes')<json_extract(?1,'$.request.requiredFreeBytes')
 AND json_extract(?1,'$.request.requiredFreeBytes')<=json_extract(?1,'$.volume.totalBytes'),0))) AS admit FROM f`);
 try{for(const sample of imageCases.cases){
  expect(Boolean((query.get(JSON.stringify(sample)) as {admit:number}).admit),sample.name).toBe(sample.admit);
  const plan=readNativeRepoRecoveryPlanV1(root,sample.args);
  const environment={...(sample.marked?{SEMIO_DISK_RECOVERY_CHILD:"1"}:{}),...(sample.request?{SEMIO_DISK_RECOVERY_IMAGE_VOLUME:JSON.stringify(sample.request)}:{})};
  expect(admitsNativeImageDiskRecoveryV1(root,plan,environment,sample.platform,()=>sample.volume??undefined),sample.name).toBe(sample.admit);
 }
 for(const name of ["cache-regrow-rust","cache-reclaim-wait-rust","cache-grow-rust"])for(const field of ["command","dependencies","cache","cwd","forward"] as const){
  const altered=structuredClone(manifest),target=altered.targets[name];
  if(field==="command")target.options.command="repo ./other.ts";else if(field==="dependencies")target.dependsOn=["other"];else if(field==="cache")target.cache=true;else if(field==="cwd")target.options.cwd="another-folder";else target.options.forwardAllArgs=true;
  const sut=actualRecovery(()=>JSON.stringify(altered));
  expect(()=>sut.readNativeRepoRecoveryPlanV1(root,["run","repo-cache-reset:"+name])).toThrow("Exact authored Native image maintenance target");
 }
 await withBuildTestInvocationV1(async original=>{
  const phase=routing.createIssuedResourceControlV1(original,"test:exact-image-recovery",5000);
  const sut=actualRecovery(()=>JSON.stringify(manifest)),events:string[]=[];
  expect(await sut.runNativeRepoRecoveryV1(root,["run","repo-cache-reset:cache-regrow-rust"],original,phase,{image:async(context:any,target:any)=>{expect(context.invocation).toBe(original);expect(context.control).toBe(phase);events.push(target.operation+"/"+target.profile);}})).toBe(true);
  expect(await sut.runNativeRepoRecoveryV1(root,["run","repo-cache-reset:cache-reclaim-wait-rust"],original,phase,{image:async(context:any,target:any)=>{expect(context.invocation).toBe(original);expect(context.control).toBe(phase);events.push(target.operation+"/"+target.profile);}})).toBe(true);
  expect(await sut.runNativeRepoRecoveryV1(root,["run","repo-cache-reset:cache-grow-rust"],original,phase,{image:async(context:any,target:any)=>{expect(context.invocation).toBe(original);expect(context.control).toBe(phase);events.push(target.operation+"/"+target.profile);}})).toBe(true);
  expect(events).toEqual(["regrow/rust","reclaim-wait/rust","grow/rust"]);
 });
 const{createBuildBootstrapCapabilitiesV1}=await import("../../../📥️caller/📤️child/🟦️.ts"),{invocationPlanRequestV1}=await import("../../../🧭️invocation/🛰️plan/🟦️.ts");
 for(const target of ["cache-reclaim-rust","cache-regrow-rust"]){
  const args=["run","repo-cache-reset:"+target],environment={SEMIO_BUILD_MODE:"prototype",SEMIO_BUILD_TOOL:"nx",SEMIO_DISK_RECOVERY_CHILD:"1"};
  const capabilities=await createBuildBootstrapCapabilitiesV1(root,["repo",...args],environment);
  expect(capabilities.launches).toEqual([["repo",...args]]);
  expect(await invocationPlanRequestV1(root,args,environment)).toBeUndefined();
 }
 }finally{db.close();}
});

test("exact Native reclaim uses one fixed command grant while other targets retain planner capacity",async()=>{
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifact)throw Error("Native recovery capacity fixture requires an admitted test artifact directory");
 const root=process.cwd(),directory=mkdtempSync(join(artifact,"cv-")),policy=BUILD_HOST_CAPACITY_POLICY_V1;
 const db=new Database(":memory:"),expected=db.query(`select case when ?1='darwin' then json_extract(?2,'$.darwin') else 'run' end operation`);
 const sample=async()=>({host:{version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:2000,openFilesMaximum:245760,attachedImages:0} as HostSampleV1,swappedOutMegabytes:0});
 try{
  await updateHostEstimateStoreV1(directory,policy,store=>{
   let result=store;
   for(let index=0;index<8;index++)result=recordHostPhasesV1(policy,result,["run"],"run",1024,{jobs:1,peakMegabytes:9000,activeMilliseconds:2000,peakAtMilliseconds:100,endedAtMs:Date.now(),phases:[{phase:"plan",peakMegabytes:9000,startMilliseconds:0,activeMilliseconds:1000,peakAtMilliseconds:100},{phase:"execution",peakMegabytes:900,startMilliseconds:1000,activeMilliseconds:1000,peakAtMilliseconds:1100}],keepPeak:true});
   return result;
  });
  for(const fixture of imageCapacityCases.cases){
   const {args}=fixture,oracle=expected.get(process.platform,JSON.stringify(fixture)) as {operation:string};
   const environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_BUILD_PARALLEL:"1"};
   await withBuildCapacityV1(args,environment,async granted=>{
    expect(granted.handle).toBeDefined();
    const rows=readdirSync(join(directory,"grants")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")));
    const grant=rows.find(row=>row.id===granted.handle!.id);
    expect(grant.operation,args.join(" ")).toBe(oracle.operation);
    const command=policy.operations.find(row=>row.name==="command")!;
    if(oracle.operation==="command"){
     expect(granted.handle!.jobs).toBe(1);
     expect(granted.handle!.reservedMegabytes).toBe(command.fixedMegabytes);
     expect(granted.args).toEqual(args);
    }else expect(granted.handle!.reservedMegabytes).toBeGreaterThan(command.fixedMegabytes);
   },{repositoryRoot:root,directory,policy,strip:values=>values,sample,observe:async()=>160,write:()=>{}});
  }
 }finally{db.close();rmSync(directory,{force:true,recursive:true});}
});
