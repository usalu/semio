import {registeredToolExecutableV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
/** 📥️ Proves actual Nx dispatch issues exact original native child authority. */
import {test,expect} from "bun:test";
import {privateRepositoryWorkspaceV1} from "../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {closeLingeringNxPipesV1} from "../../../../../../🏗️build/🔧️tools/🧶️nx/🧷️pipe-linger/🟦️.ts";
import Ajv from "ajv";
import {readFileSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {createRequire} from "node:module";
import {dirname,resolve,join,relative} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../📦️packages/🟦️typescript/🧬️schema/🟦️.ts";
import nativeSchema from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json";
import {cargoExecutionSchemaV1 as cargoExecutionSchema} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️execution/🟦️.ts";
const fixture=JSON.parse(readFileSync(new URL("../🧫️fixtures/📥️native-caller.json",import.meta.url),"utf8"));
const schema=JSON.parse(readFileSync(new URL("../../🧬️schema/📥️native-caller.json",import.meta.url),"utf8"));
const api={...await import(new URL("../../../../../../🏗️build/📤️arguments/🟨️.mjs",import.meta.url).href),...await import(new URL("../../🟨️.mjs",import.meta.url).href)};
const require=createRequire(import.meta.url),nxRoot=dirname(require.resolve("nx/package.json"));
const {createTaskGraph}=require(resolve(nxRoot,"dist/src/tasks-runner/create-task-graph.js"));
function inputs(rawArguments:string[]=[],forward=false){
 const started=Date.now(),capabilities={workspaceRoot:"/repo",codeRoot:"/repo",arguments:["nx","run",fixture.selected,...(rawArguments.length?["--",...rawArguments]:[])],buildMode:"prototype",native:structuredClone(fixture.resources),selection:[] as string[]};
 capabilities.selection=[...capabilities.arguments];
 const original={version:1,policy:{version:1,owner:"original-nx-child-law",maximumElapsedMilliseconds:10000},deadlineEpochMilliseconds:started+10000,capabilities};
 const projects:any={app:{root:"app",targets:{test:{options:{command:"bun app"}}}}},tasks:any={[fixture.selected]:{id:fixture.selected,target:{project:"app",target:"test"}}};
 for(const row of fixture.commands){const [project,target]=row.task.split(":");const nativeOwnerCommand={kind:"native-owner-command",manifest:row.manifest,workingDirectory:row.workingDirectory,program:row.program,arguments:row.arguments};const command=`bun wrapper native owner-command --manifest "${row.manifest}" --cwd "${row.workingDirectory}" -- bun "${row.arguments[0]}" generate`;projects[project]={root:project,targets:{[target]:{options:{command,nativeOwnerCommand,forwardAllArgs:forward}}}};tasks[row.task]={id:row.task,target:{project,target}};}
 for(const project of Object.values(projects) as any[])for(const target of Object.values(project.targets) as any[])target.executor="@semio-tech/repo-lib:owner-command";
 projects.app.targets.test.dependsOn=[{target:"generate",projects:["value","ui"],params:"forward"}];
 const projectGraph={nodes:Object.fromEntries(Object.entries(projects).map(([name,data]:[string,any])=>[name,{name,type:"lib",data:{...data,name}}])),dependencies:Object.fromEntries(Object.keys(projects).map(name=>[name,[]]))};
 const taskGraph=createTaskGraph(projectGraph,{},["app"],["test"],undefined,{__overrides_unparsed__:rawArguments},false);
 const context:any={root:"/repo",taskGraph,projectGraph,projectsConfigurations:{projects}};
 return {original,context};
}
function optionsFor(input:any,row:any){const [project,target]=row.task.split(":");input.context.projectName=project;input.context.targetName=target;return {...input.context.projectsConfigurations.projects[project].targets[target].options,__unparsed__:input.context.taskGraph.tasks[row.task].overrides.__overrides_unparsed__,env:{SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify(input.original),SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(input.original.capabilities),CARGO_TARGET_DIR:"/repo/artifacts",CARGO_NET_OFFLINE:"true"}};}
test("actual Nx graph uses dependency leaves and preserves original selected task edges",()=>{
 const {context}=inputs();expect(context.taskGraph.roots).toEqual(fixture.graphRoots);expect(context.taskGraph.dependencies[fixture.selected]).toEqual(fixture.dependencies);
});
test("original frozen mode selects inherited native dependencies with unchanged argv",async()=>{
 for(const mode of fixture.buildModes){
  const input=inputs(),projects=input.context.projectsConfigurations.projects;
  input.original.capabilities.buildMode=mode;
  for(const project of Object.values(projects) as any[])for(const target of Object.values(project.targets) as any[]){target.defaultConfiguration="prototype";target.metadata={semio:{buildMode:{modes:fixture.buildModes}}};target.configurations=Object.fromEntries(fixture.buildModes.map((value:string)=>[value,{env:{SEMIO_BUILD_MODE:value}}]));}
  input.context.taskGraph=createTaskGraph(input.context.projectGraph,{},["app"],["test"],mode,{},false);
  const row=fixture.commands[0],[project,target]=row.task.split(":");input.context.projectName=project;input.context.targetName=target;input.context.configurationName=mode;
  const options={...projects[project].targets[target].options,env:{SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify(input.original),CARGO_TARGET_DIR:"/repo/artifacts",CARGO_NET_OFFLINE:"true",SEMIO_BUILD_MODE:mode}};
  let calls=0;await api.executeOwnerArgumentsV1(options,input.context,async(plan:any)=>{calls++;const issued=JSON.parse(plan.env.SEMIO_SCRIPT_PROCESS_INVOCATION);expect(issued.capabilities.buildMode).toBe(mode);return{success:true};});expect(calls).toBe(1);expect(input.original.capabilities.selection).toEqual(input.original.capabilities.arguments);
 }
});
test("literal native command kind agrees with independent const admission",()=>{
 const admit=new Ajv({strict:true}).compile(nativeSchema.properties.command);
 for(const row of fixture.commands){
  const command={kind:"native-owner-command",manifest:row.manifest,workingDirectory:row.workingDirectory,program:row.program,arguments:row.arguments};
  expect(admit(command)).toBe(true);
  expect(admit({...command,kind:"alternate-native-owner"})).toBe(false);
  const text=[row.program,...row.arguments.map((argument:string)=>JSON.stringify(argument))].join(" ");
  expect(api.declaredNativeOwnerCommandV1(row.manifest,row.workingDirectory,text)).toEqual(command);
 }
});
test("closed original Nx caller authority matches independent Ajv admission",()=>{
 const {original}=inputs(),admit=new Ajv({strict:true}).compile(schema);
 for(const value of [original.capabilities,{...original.capabilities,native:undefined},{...original.capabilities,allowAll:true}])expect(validateJsonSchemaSubset(schema,value).length===0).toBe(admit(value));
 expect(admit(original.capabilities)).toBe(true);
});
test("native path authority refuses NUL while preserving literal platform paths",()=>{
 const nativePath=nativeSchema.properties.command.properties.program,admit=new Ajv({strict:true}).compile(nativePath);
 for(const row of fixture.pathCases){expect(validateJsonSchemaSubset(nativePath,row.input).length===0).toBe(row.accepted);expect(admit(row.input)).toBe(row.accepted);}
});
test("actual dispatcher issues two distinct selected dependencies without rebasing original authority",async()=>{
 const input=inputs(),before=JSON.stringify(input.original),validate=new Ajv({strict:true}).addSchema(cargoExecutionSchema).compile(nativeSchema),observed:any[]=[];
 for(const row of fixture.commands){let plan:any;await api.executeOwnerArgumentsV1(optionsFor(input,row),input.context,async(value:any)=>{plan=value;return {success:true};});const issued=JSON.parse(plan.env.SEMIO_SCRIPT_PROCESS_INVOCATION);expect(issued.policy).toEqual(input.original.policy);expect(issued.deadlineEpochMilliseconds).toBe(input.original.deadlineEpochMilliseconds);expect(validate(issued.capabilities),JSON.stringify(validate.errors)).toBe(true);expect(issued.capabilities.transport).toEqual(input.original.capabilities.native.transport);expect(issued.capabilities.child).toEqual(input.original.capabilities.native.child);expect(issued.capabilities.network).toEqual(input.original.capabilities.native.network);expect(issued.capabilities.artifactDirectory).toBe("/repo/artifacts");const command=issued.capabilities.command;observed.push([command.manifest,command.workingDirectory,command.program,command.arguments]);}
 expect(observed).toEqual(fixture.expectedCommands);expect(JSON.stringify(input.original)).toBe(before);
});
test("actual Nx dependency forwards only its original literal arguments",async()=>{
 const input=inputs(fixture.forwardedArguments,true),row=fixture.commands[0];let observed:any;
 await api.executeOwnerArgumentsV1(optionsFor(input,row),input.context,async(plan:any)=>{observed=JSON.parse(plan.env.SEMIO_SCRIPT_PROCESS_INVOCATION);return {success:true};});
 expect(observed.capabilities.command.arguments).toEqual([...row.arguments,...fixture.forwardedArguments]);expect(api.consumeOwnerArgumentsV1(optionsFor(input,row).env).arguments).toEqual([]);
});
test("actual dispatcher refuses foreign or altered native authority before delegation",async()=>{
 for(const refusal of fixture.refusals){const input=inputs(),options=optionsFor(input,fixture.commands[0]);let calls=0;
 if(refusal==="foreign-task")input.context.taskGraph.dependencies[fixture.selected]=[];
 if(refusal==="changed-command")options.command+=" changed";
 if(refusal==="changed-forwarded-arguments"){options.forwardAllArgs=true;options.__unparsed__=["--foreign-original-argument"];}
 if(refusal==="changed-request")options.nativeOwnerCommand={...options.nativeOwnerCommand,manifest:"foreign/Cargo.toml"};
 if(refusal==="missing-native"){delete input.original.capabilities.native;options.env.SEMIO_SCRIPT_PROCESS_INVOCATION=JSON.stringify(input.original);}
 if(refusal==="changed-artifacts")options.env.CARGO_TARGET_DIR="/repo/foreign";
 if(refusal==="expired"){input.original.deadlineEpochMilliseconds=Date.now()-1;options.env.SEMIO_SCRIPT_PROCESS_INVOCATION=JSON.stringify(input.original);}
 if(refusal==="capability-override")options.env.SEMIO_SCRIPT_CAPABILITIES=JSON.stringify({allowAll:true});
 await expect(api.executeOwnerArgumentsV1(options,input.context,async()=>{calls++;return {success:true};})).rejects.toThrow();expect(calls,refusal).toBe(0);
 }
});

test("native dispatch preserves authentic zero and nullable original parent authority",async()=>{
 const validate=new Ajv({strict:true}).addSchema(cargoExecutionSchema).compile(nativeSchema);
 for(const row of fixture.parentCases){
  const input=inputs(),options=optionsFor(input,fixture.commands[0]);
  input.original.policy.maximumElapsedMilliseconds=row.maximumElapsedMilliseconds;
  input.original.deadlineEpochMilliseconds=row.remainingMilliseconds===null?null:Date.now()+row.remainingMilliseconds;
  options.env.SEMIO_SCRIPT_PROCESS_INVOCATION=JSON.stringify(input.original);
  const before=JSON.stringify(input.original);let issued:any,calls=0;
  const invoke=()=>api.executeOwnerArgumentsV1(options,input.context,async(plan:any)=>{calls++;issued=JSON.parse(plan.env.SEMIO_SCRIPT_PROCESS_INVOCATION);return {success:true};});
  if(row.accepted){await invoke();expect(calls).toBe(1);expect(issued.policy).toEqual(input.original.policy);expect(issued.deadlineEpochMilliseconds).toBe(input.original.deadlineEpochMilliseconds);expect(validate(issued.capabilities)).toBe(true);expect(issued.capabilities.child).toEqual(fixture.resources.child);}
  else{await expect(invoke()).rejects.toThrow();expect(calls).toBe(0);}
  expect(JSON.stringify(input.original)).toBe(before);
 }
});

test("production native caller binds canonical artifacts and actual selected argv without changing the parent",async()=>{
 const producer=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts",import.meta.url).href);
 const policy=JSON.parse(readFileSync(new URL("../../../../../📦️artifacts/📋️native-orchestration/🔣️policy.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:true}).compile(nativeSchema.$defs.NativeOwnerExecutionPolicyV1)(policy)).toBe(true);
 for(const row of fixture.producerCases){
  const original={version:1,policy:{version:1,owner:"actual-nx-parent",maximumElapsedMilliseconds:0},deadlineEpochMilliseconds:null,capabilities:{workspaceRoot:"/repo",codeRoot:"/repo",buildMode:row.buildMode,arguments:row.original,selection:["nx",...row.selected],native:structuredClone(row.native)}};
  const before=JSON.stringify(original),environment={...row.environment,SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify(original)};
  const observed=producer.nativeNxChildEnvironmentV1("/repo",original,row.selected,environment),issued=JSON.parse(observed.SEMIO_SCRIPT_PROCESS_INVOCATION);
  expect(issued.policy).toEqual(original.policy);expect(issued.deadlineEpochMilliseconds).toBeNull();expect(issued.capabilities.arguments).toEqual(row.original);expect(issued.capabilities.selection).toEqual(["nx",...row.selected]);
  expect(issued.capabilities.native.transport).toEqual(row.native.transport);expect(issued.capabilities.native.child).toEqual(row.native.child);expect(issued.capabilities.native.artifactDirectory).toBe(observed.CARGO_TARGET_DIR);expect(observed.CARGO_BUILD_BUILD_DIR).toBe(observed.CARGO_TARGET_DIR);
  expect(observed.CARGO_NET_OFFLINE).toBe(String(issued.capabilities.native.network.offline));expect(issued.capabilities.native.network.offline).toBe(row.offline);expect(new Ajv({strict:true}).compile(schema)(issued.capabilities)).toBe(true);
  const oracle=Bun.spawnSync([registeredToolExecutableV1("node"),"-e","process.stdout.write(JSON.stringify(require('node:path').resolve(process.argv[1],process.argv[2])))","--","/repo",row.artifact]);
  expect(oracle.exitCode).toBe(0);expect(issued.capabilities.native.artifactDirectory).toBe(JSON.parse(new TextDecoder().decode(oracle.stdout)));
  expect(JSON.stringify(original)).toBe(before);expect(environment.SEMIO_SCRIPT_PROCESS_INVOCATION).toBe(before);expect(observed.SEMIO_SCRIPT_CAPABILITIES).toBeUndefined();
 }
});
test("actual run-many dispatcher retains the installed Nx project and target selection",async()=>{
 const input=inputs();input.original.capabilities.arguments=["nx","run-many","--target=test","--projects=app"];input.original.capabilities.selection=[...input.original.capabilities.arguments];
 for(const row of fixture.commands){let calls=0;await api.executeOwnerArgumentsV1(optionsFor(input,row),input.context,async()=>{calls++;return {success:true};});expect(calls).toBe(1);}
});

test("original Nx launch issues authority for each actual provision user and watcher child",async()=>{
 const ts=(await import("typescript")).default,bootstrapPath=new URL("../../../../📜️script.ts",import.meta.url),text=readFileSync(bootstrapPath,"utf8"),tree=ts.createSourceFile(bootstrapPath.pathname,text,ts.ScriptTarget.Latest,true);
 let source="";const find=(node:any)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="launch"&&node.initializer)source=node.initializer.getText(tree);ts.forEachChild(node,find);};find(tree);expect(source.length).toBeGreaterThan(0);
 const bootstrap=await import(bootstrapPath.href),producer=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts",import.meta.url).href),processApi=await import(new URL("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",import.meta.url).href);
 const original=processApi.createScriptProcessEnvelope({version:1,owner:"original-launch-parent",maximumElapsedMilliseconds:0},{workspaceRoot:"/repo",codeRoot:"/repo",buildMode:fixture.buildModes[0],arguments:["nx","run","workspace:dev"]},Date.now()),environment={SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify(original)};
 for(const compile of [(text:string)=>new Bun.Transpiler({loader:"ts"}).transformSync(text),(text:string)=>ts.transpileModule(text,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText]){
  let observed:any,admissions=0;const children:any[]=[];const {leaseInvocationChainV1}=await import("@semio-tech/process/leases");
  const spawn=(program:string,args:string[],options:any)=>{observed={program,args,options};return {pid:1,once(){return this;}};};
  const execute=new Function("spawnNxProcess","nxChildEnvironment","nativeNxChildEnvironmentV1","issueSelectedNxCallerEnvelopeV1","readScriptProcessEnvelope","SCRIPT_PROCESS_INVOCATION_ENV","nxCli","children","invocation","env","exports","outputLog","check","admitProjection","tooling","leaseInvocationChainV1","closeLingeringNxPipesV1",compile("function retainOriginalLaunch(){return "+source+";}")+";return retainOriginalLaunch.call(this);").call({root:"/repo"},spawn,bootstrap.nxChildEnvironment,producer.nativeNxChildEnvironmentV1,producer.issueSelectedNxCallerEnvelopeV1,processApi.readScriptProcessEnvelope,processApi.SCRIPT_PROCESS_INVOCATION_ENV,"nx-cli",children,{watch:"app:activate"},environment,bootstrap,undefined,()=>{},()=>{admissions++;},{bun:process.execPath},leaseInvocationChainV1,closeLingeringNxPipesV1);
  for(const selected of fixture.launchCases){const caller=processApi.createScriptProcessEnvelope(original.policy,{...original.capabilities,selection:["nx",...selected],native:structuredClone(fixture.launchResources)},Date.now()),declaredEnvironment={...environment,SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify(caller)};execute.call({root:"/repo"},selected,false,declaredEnvironment);const issued=JSON.parse(observed.options.env.SEMIO_SCRIPT_PROCESS_INVOCATION);expect(new Ajv({strict:true}).compile(schema)(issued.capabilities)).toBe(true);expect(issued.capabilities.selection).toEqual(["nx",...selected]);expect(issued.capabilities.arguments).toEqual(original.capabilities.arguments);expect(issued.policy).toEqual(original.policy);expect(issued.deadlineEpochMilliseconds).toBeNull();expect(observed.args).toEqual(["nx-cli",...selected]);}
  expect(children.length).toBe(fixture.launchCases.length);expect(admissions).toBe(fixture.launchCases.length);
 }
});

test("actual caller never fabricates native authority or selects another original command",async()=>{
 const producer=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts",import.meta.url).href);
 const originalArguments=["nx","run","app:test"],validate=new Ajv({strict:true}).compile(schema);
 for(const law of fixture.callerReceivingCases){
  const resources={...structuredClone(fixture.resources),artifactDirectory:"/repo/caller-artifacts"};
  const capabilities:any={workspaceRoot:"/repo",codeRoot:"/repo",buildMode:fixture.buildModes[0],arguments:originalArguments,native:resources,selection:originalArguments};
  if(law.kind==="missingNative")delete capabilities.native;
  if(law.kind==="missingSelection")delete capabilities.selection;
  if(law.kind==="differentSelection")capabilities.selection=["nx","run","foreign:test"];
  const original={version:1,policy:{version:1,owner:"original-explicit-native",maximumElapsedMilliseconds:10000},deadlineEpochMilliseconds:Date.now()+10000,capabilities},before=JSON.stringify(original),environment={SEMIO_SCRIPT_PROCESS_INVOCATION:before,CARGO_TARGET_DIR:"/repo/caller-artifacts",CARGO_NET_OFFLINE:"true"};
  const invoke=()=>producer.nativeNxChildEnvironmentV1("/repo",original,["run","app:test"],environment);
  if(law.accepted){const output=invoke(),issued=JSON.parse(output.SEMIO_SCRIPT_PROCESS_INVOCATION!);expect(issued.capabilities.native!==undefined).toBe(law.nativeIssued);expect(issued.capabilities).toEqual(capabilities);expect(issued.policy).toEqual(original.policy);expect(issued.deadlineEpochMilliseconds).toBe(original.deadlineEpochMilliseconds);if(law.nativeIssued)expect(validate(issued.capabilities)).toBe(true);}
  else expect(invoke).toThrow();
  expect(JSON.stringify(original)).toBe(before);expect(environment.SEMIO_SCRIPT_PROCESS_INVOCATION).toBe(before);
 }
});

test("actual normal Nx launch preserves ordinary original envelopes without native-only admission",async()=>{
 const producer=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts",import.meta.url).href);
 const processApi=await import(new URL("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",import.meta.url).href);
 for(const capabilities of fixture.normalCallerCapabilities){
  const now=Date.now(),original={version:1,policy:{version:1,owner:"original-normal-nx",maximumElapsedMilliseconds:10000},deadlineEpochMilliseconds:now+10000,capabilities},before=JSON.stringify(original),environment={SEMIO_SCRIPT_PROCESS_INVOCATION:before,ORIGINAL_NORMAL_INPUT:"same-source"};
  expect(JSON.stringify(processApi.readScriptProcessEnvelope(original,now))).toBe(JSON.stringify(original));
  const output=producer.nativeNxChildEnvironmentV1("/repo",original,["exec","--projects=workspace","--excludeTaskDependencies","--skip-nx-cache","--","bun","original-input"],environment),issued=JSON.parse(output.SEMIO_SCRIPT_PROCESS_INVOCATION!);
  expect(JSON.stringify(processApi.readScriptProcessEnvelope(issued,now))).toBe(JSON.stringify(issued));expect(JSON.stringify(issued)).toBe(JSON.stringify(original));expect(output.ORIGINAL_NORMAL_INPUT).toBe(environment.ORIGINAL_NORMAL_INPUT);expect(output.CARGO_TARGET_DIR).toBeUndefined();expect(output.CARGO_NET_OFFLINE).toBeUndefined();expect(issued.capabilities.native).toBeUndefined();expect(issued.capabilities.selection).toBeUndefined();expect(JSON.stringify(original)).toBe(before);expect(environment.SEMIO_SCRIPT_PROCESS_INVOCATION).toBe(before);
 }
});

test("trusted outer Nx issuer owns production policy and declares child selections before handoff",async()=>{
 const producer=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts",import.meta.url).href),processApi=await import(new URL("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",import.meta.url).href);
 const policy=JSON.parse(readFileSync(new URL("../../../../../📦️artifacts/📋️native-orchestration/🔣️policy.json",import.meta.url),"utf8")),admit=new Ajv({strict:true}).compile(schema);
 for(const row of fixture.producerCases){
  const commands=[row.selected,...fixture.launchCases],capabilities=producer.createNativeNxCallerCapabilitiesV1("/repo",row.original,row.selected,row.environment,commands),parent=processApi.createScriptProcessEnvelope({version:1,owner:"trusted-outer-launch",maximumElapsedMilliseconds:0},capabilities,Date.now()),before=JSON.stringify(parent);
  expect(capabilities.native.transport).toEqual(policy.transport);expect(capabilities.native.child).toEqual(policy.child);expect(capabilities.native.network.offline).toBe(row.offline);expect(capabilities.launches).toEqual(commands.map((args:string[])=>["nx",...args]));expect(admit(capabilities),JSON.stringify(admit.errors)).toBe(true);
  for(const selected of commands){const child=producer.issueSelectedNxCallerEnvelopeV1("/repo",parent,selected);expect(child.policy).toEqual(parent.policy);expect(child.deadlineEpochMilliseconds).toBeNull();expect(child.capabilities.native).toEqual(capabilities.native);expect(child.capabilities.arguments).toEqual(capabilities.arguments);expect(child.capabilities.selection).toEqual(["nx",...selected]);expect(admit(child.capabilities)).toBe(true);}
  expect(()=>producer.issueSelectedNxCallerEnvelopeV1("/repo",parent,["run","undeclared:foreign"])).toThrow();expect(JSON.stringify(parent)).toBe(before);
  const bound=processApi.createScriptProcessEnvelope(parent.policy,{workspaceRoot:capabilities.workspaceRoot,codeRoot:capabilities.codeRoot,buildMode:capabilities.buildMode,arguments:capabilities.arguments,native:capabilities.native,selection:capabilities.selection},Date.now());expect(JSON.stringify(producer.issueSelectedNxCallerEnvelopeV1("/repo",bound,row.selected))).toBe(JSON.stringify(bound));expect(()=>producer.issueSelectedNxCallerEnvelopeV1("/repo",bound,["run","undeclared:foreign"])).toThrow();
  const oracle=Bun.spawnSync([registeredToolExecutableV1("node"),"-e","process.stdout.write(JSON.stringify(require('node:path').resolve(process.argv[1],process.argv[2])))","--","/repo",row.artifact]);expect(oracle.exitCode).toBe(0);expect(capabilities.native.artifactDirectory).toBe(JSON.parse(new TextDecoder().decode(oracle.stdout)));
 }
});

/** 🧵️ The private native argument handoff reaches a real process without shell interpolation. */
test("actual native private argument transport preserves selected child argv",async()=>{
 const input=inputs(fixture.forwardedArguments,true),row=fixture.commands[0];let originalPlan:any;
 await api.executeOwnerArgumentsV1(optionsFor(input,row),input.context,async(plan:any)=>{originalPlan=plan;return {success:true};});
 const before=originalPlan.env.SEMIO_OWNER_ARGUMENTS,transported=api.consumeOwnerArgumentsV1(originalPlan.env),issued=JSON.parse(originalPlan.env.SEMIO_SCRIPT_PROCESS_INVOCATION);
 expect(transported.arguments).toEqual(fixture.forwardedArguments);expect(transported.environment.SEMIO_OWNER_ARGUMENTS).toBeUndefined();expect(originalPlan.env.SEMIO_OWNER_ARGUMENTS).toBe(before);
 const arguments_=[...row.arguments,...transported.arguments],marker="original-native-argv-boundary";
 expect(arguments_).toEqual(issued.capabilities.command.arguments);
 const code="process.stdout.write(JSON.stringify(process.argv.slice(process.argv.indexOf('original-native-argv-boundary')+1)))";
 const actual=Bun.spawnSync([process.execPath,"-e",code,"--",marker,...arguments_],{env:transported.environment});
 const oracle=Bun.spawnSync([registeredToolExecutableV1("node"),"-e",code,"--",marker,...arguments_],{env:transported.environment});
 expect(actual.exitCode,new TextDecoder().decode(actual.stderr)).toBe(0);expect(oracle.exitCode,new TextDecoder().decode(oracle.stderr)).toBe(0);
 expect(JSON.parse(new TextDecoder().decode(actual.stdout))).toEqual(arguments_);expect(JSON.parse(new TextDecoder().decode(oracle.stdout))).toEqual(arguments_);
});

/** 🪢️ Exercises the defining owner-command through a real independent Node child. */
test("actual native owner process receives original build mode policy and deadline",async()=>{
 const {NativeScript}=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/🟦️.ts",import.meta.url).href),processApi=await import(new URL("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",import.meta.url).href);
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts)throw Error("Original generated test output directory required");
 const repository=await privateRepositoryWorkspaceV1(),root=process.cwd(),savedLive=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT,directory=mkdtempSync(join(artifacts,"native-handoff-")),saved=process.env.SEMIO_SCRIPT_PROCESS_INVOCATION,savedTarget=process.env.CARGO_TARGET_DIR;
 const originalRoot=repository.root,artifactDirectory=resolve(root,process.env.CARGO_TARGET_DIR??(Bun.TOML.parse(readFileSync(join(root,".cargo/config.toml"),"utf8"))as any).build["target-dir"]),schemaOracle=new Ajv({strict:true}).addSchema(cargoExecutionSchema).compile(nativeSchema);
 try{process.env.CARGO_TARGET_DIR=artifactDirectory;delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
  for(const mode of fixture.buildModes){
   const output=join(directory,mode+".json"),program="const fs=require('node:fs');fs.writeFileSync(process.argv[1],JSON.stringify(JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION)));",arguments_=["-e",program,output],command={kind:"native-owner-command",manifest:fixture.ownerHandoff.manifest,workingDirectory:".",program:"node",arguments:arguments_};
   const capabilities={version:1,buildMode:mode,repositoryRoot:root,originalRoot,codeRoot:root,artifactDirectory,command,transport:fixture.resources.transport,child:fixture.resources.child,network:fixture.resources.network};
   const original=processApi.createScriptProcessEnvelope({version:1,owner:fixture.ownerHandoff.parentOwner,maximumElapsedMilliseconds:fixture.ownerHandoff.maximumElapsedMilliseconds},capabilities,Date.now()),before=JSON.stringify(original);
   process.env.SEMIO_SCRIPT_PROCESS_INVOCATION=JSON.stringify({...original,capabilities:{buildMode:fixture.ownerHandoff.staleMode}});
   await processApi.withScriptProcessEnvelope(original,async(invocation:any)=>{await new NativeScript(root,root,invocation).run(["owner-command","--manifest",command.manifest,"--cwd",".","--",command.program,...arguments_]);});
   const observed=JSON.parse(readFileSync(output,"utf8"));expect(schemaOracle(observed.capabilities),JSON.stringify(schemaOracle.errors)).toBe(true);expect(observed.capabilities).toEqual(capabilities);expect(observed.policy).toEqual(original.policy);expect(observed.deadlineEpochMilliseconds).toBeLessThanOrEqual(original.deadlineEpochMilliseconds);expect(observed.deadlineEpochMilliseconds).toBeGreaterThan(Date.now());expect(JSON.stringify(original)).toBe(before);
  }
 }finally{if(savedLive===undefined)delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;else process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=savedLive;if(savedTarget===undefined)delete process.env.CARGO_TARGET_DIR;else process.env.CARGO_TARGET_DIR=savedTarget;if(saved===undefined)delete process.env.SEMIO_SCRIPT_PROCESS_INVOCATION;else process.env.SEMIO_SCRIPT_PROCESS_INVOCATION=saved;rmSync(directory,{recursive:true,force:true});}
});

/** 🧊️ The original checkout of a command snapshot reaches the native owner and the Cargo grant check through every closed capability schema. */
test("original root travels from the issued Nx caller through the native owner invocation to the same-checkout law",async()=>{
 const producer=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts",import.meta.url).href),invocation=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts",import.meta.url).href);
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts)throw Error("Original generated test output directory required");
 const directory=mkdtempSync(join(artifacts,"original-root-")),admitCaller=new Ajv({strict:true}).compile(schema),admitOwner=new Ajv({strict:true}).addSchema(cargoExecutionSchema).compile(nativeSchema),digest="sha256:"+"a".repeat(64);
 const independent=(roots:string[],path:string)=>roots.some(root=>relative(root,path)==="");
 try{for(const row of fixture.originalRootCases){
  const environment:Record<string,string>={};
  if(row.receipt){const file=join(directory,row.id+".json");writeFileSync(file,JSON.stringify({version:1,digest,...row.receipt}));environment.SEMIO_SOURCE_SNAPSHOT=digest;environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT=file;}
  const selected=["run",fixture.selected],caller=producer.createNativeNxCallerCapabilitiesV1(row.root,["nx",...selected],selected,environment);
  expect(caller.originalRoot??null,row.id).toBe(row.originalRoot);expect(admitCaller(caller),row.id+JSON.stringify(admitCaller.errors)).toBe(true);
  const roots=[row.root,row.originalRoot??row.root],fromCaller=invocation.readNativeCallerAuthorityV1(caller);
  expect(fromCaller.originalRoot,row.id).toBe(roots[1]);
  for(const[path,same]of Object.entries(row.same) as [string,boolean][]){expect(invocation.sameCallerCheckoutV1(fromCaller.original,path),row.id+" caller "+path).toBe(same);expect(independent(roots,path),row.id+" oracle "+path).toBe(same);}
  const input=inputs();input.original.capabilities=structuredClone(caller);input.context.root=row.root;
  const options=optionsFor(input,fixture.commands[0]);options.env.CARGO_TARGET_DIR=caller.native.artifactDirectory;options.env.CARGO_NET_OFFLINE=String(caller.native.network.offline);
  let issued:any;await api.executeOwnerArgumentsV1(options,input.context,async(plan:any)=>{issued=JSON.parse(plan.env.SEMIO_SCRIPT_PROCESS_INVOCATION).capabilities;return {success:true};});
  expect(admitOwner(issued),row.id+JSON.stringify(admitOwner.errors)).toBe(true);expect(issued.repositoryRoot).toBe(row.root);expect(issued.originalRoot??null,row.id).toBe(row.originalRoot);
  const fromOwner=invocation.readNativeCallerAuthorityV1(issued);expect(fromOwner.role).toBe("native-owner-command");expect(fromOwner.originalRoot,row.id).toBe(roots[1]);
  for(const[path,same]of Object.entries(row.same) as [string,boolean][])expect(invocation.sameCallerCheckoutV1(fromOwner.original,path),row.id+" owner "+path).toBe(same);
  expect(()=>invocation.readNativeCallerAuthorityV1({...issued,originalRoot:"relative/live"}).original&&invocation.sameCallerCheckoutV1({...issued,originalRoot:"relative/live"},row.root)).toThrow();
 }}finally{rmSync(directory,{recursive:true,force:true});}
});

test("a snapshot lane issues and verifies Nx artifact directories against the live machine root",async()=>{
 const producer=await import(new URL("../../../../../📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts",import.meta.url).href),digest="sha256:"+"b".repeat(64),artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifacts)throw Error("Original generated test output directory required");
 const directory=mkdtempSync(join(artifacts,"snapshot-lane-")),live=join(directory,"live"),snapshot=join(directory,"s","source-1"),selected=["run",fixture.selected],artifact=".cache/b/r/m/u/l/d/t";
 try{
  for(const root of[live,snapshot]){mkdirSync(join(root,".cargo"),{recursive:true});writeFileSync(join(root,".cargo","config.toml"),'[build]\ntarget-dir = "'+artifact+'"\n');}
  const file=join(directory,"receipt.json");writeFileSync(file,JSON.stringify({version:1,digest,liveRoot:live,snapshotRoot:snapshot}));
  const environment={SEMIO_SOURCE_SNAPSHOT:digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file},caller=producer.createNativeNxCallerCapabilitiesV1(snapshot,["nx",...selected],selected,environment);
  expect(caller.workspaceRoot).toBe(snapshot);expect(caller.originalRoot).toBe(live);expect(caller.native.artifactDirectory).toBe(join(live,artifact));
  const envelope={version:1,policy:{version:1,owner:"actual-nx-parent",maximumElapsedMilliseconds:0},deadlineEpochMilliseconds:null,capabilities:caller};
  for(const root of[live,snapshot]){
   const observed=producer.nativeNxChildEnvironmentV1(root,envelope,selected,{...environment,SEMIO_SCRIPT_PROCESS_INVOCATION:JSON.stringify(envelope)});
   expect(observed.CARGO_TARGET_DIR,root).toBe(join(live,artifact));expect(observed.CARGO_BUILD_BUILD_DIR,root).toBe(join(live,artifact));
  }
  expect(()=>producer.nativeNxChildEnvironmentV1(join(directory,"other"),envelope,selected,environment)).toThrow();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
