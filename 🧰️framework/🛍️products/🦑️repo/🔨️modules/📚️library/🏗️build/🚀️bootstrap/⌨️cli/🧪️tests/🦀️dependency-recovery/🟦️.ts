import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import scopedCases from "./🦀️scoped.json" with {type:"json"};
import pythonCases from "./🐍️python.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {readNativeRepoRecoveryPlanV1} from "../../🟦️.ts";

test("only the exact authored cargo dependency recovery is admitted",()=>{
 const root=mkdtempSync(join(tmpdir(),"cargo-recovery-")),project=JSON.parse(readFileSync(join(process.cwd(),"📋️project.json"),"utf8")),target=project.targets["deps-cargo"],db=new Database(":memory:"),validate=new Ajv({strict:true}).addSchema(schema).getSchema(schema.$id+"#/$defs/NativeDependenciesTarget")!;
 try{expect(validate(target),JSON.stringify(validate.errors)).toBe(true);writeFileSync(join(root,"📋️project.json"),JSON.stringify({name:"workspace",targets:{"deps-cargo":target}}));
  const cases=[{args:["run","workspace:deps-cargo","--exclude-dependencies"],yes:true},{args:["run","workspace:deps-cargo","--exclude-dependencies=true"],yes:true},{args:["run","workspace:deps-cargo"],yes:false},{args:["run","workspace:deps-cargo","--exclude-dependencies","--skip-cache"],yes:false},{args:["run","workspace:deps-cargo-lock","--exclude-dependencies"],yes:false}];
  for(const row of cases){const oracle=db.query("SELECT ?1='run' AND ?2='workspace:deps-cargo' AND ?3 IN ('--exclude-dependencies','--exclude-dependencies=true') AND ?4=3 admitted").get(row.args[0],row.args[1]??null,row.args[2]??null,row.args.length) as {admitted:number};expect(Boolean(oracle.admitted)).toBe(row.yes);expect(readNativeRepoRecoveryPlanV1(root,row.args)?.kind==="native-dependencies").toBe(row.yes);}
  for(const row of scopedCases){const args=["run","workspace:deps-cargo","--exclude-dependencies","--cargo-manifest",row.value.manifest];if(typeof row.value.manifest!=="string"||Object.keys(row.value).length!==1)continue;const plan=readNativeRepoRecoveryPlanV1(root,args as string[]);expect(plan?.kind==="native-dependencies"?plan.manifest:undefined).toBe(row.valid?row.value.manifest:undefined);}
  for(const change of [{...target,dependsOn:["foreign"]},{...target,options:{command:"cargo fetch"}}]){expect(validate(change)).toBe(false);writeFileSync(join(root,"📋️project.json"),JSON.stringify({name:"workspace",targets:{"deps-cargo":change}}));expect(()=>readNativeRepoRecoveryPlanV1(root,cases[0]!.args)).toThrow();}
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("dependency recovery preserves the original network grant and phase",async()=>{
 const {createBuildBootstrapCapabilitiesV1}=await import("../../../../📥️caller/📤️child/🟦️.ts"),routing=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{runNativeRepoRecoveryV1}=await import("../../🟦️.ts"),root=process.cwd();
 for(const target of ["cargo","python"])for(const offline of ["true","false"]){const args=["run","workspace:deps-"+target,"--exclude-dependencies"];const capabilities=await createBuildBootstrapCapabilitiesV1(root,["repo",...args],{SEMIO_BUILD_MODE:"prototype",SEMIO_BUILD_TOOL:"nx",CARGO_NET_OFFLINE:offline});await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:dependency-recovery",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>{const control=routing.createIssuedResourceControlV1(original,"dependency-recovery-test",5000);let calls=0;expect(await runNativeRepoRecoveryV1(root,args,original,control,{nativeDependencies:async(context,kind)=>{calls++;expect<string>(kind).toBe(target);expect(context.invocation).toBe(original);expect(context.control).toBe(control);expect((context.invocation.capabilities as {native:{network:{offline:boolean}}}).native.network.offline).toBe(offline==="true");}})).toBe(true);expect(calls).toBe(1);const stop=new AbortController();stop.abort();const cancelled=routing.createRequestedIssuedResourceControlV1(control,0,stop.signal);await expect(runNativeRepoRecoveryV1(root,args,original,cancelled,{nativeDependencies:async()=>{throw Error("cancelled route ran");}})).rejects.toThrow();});}
});

test("the graph-free route uses the declared dependency capacity",async()=>{
 const {withBuildCapacityV1,BUILD_HOST_CAPACITY_POLICY_V1}=await import("../../../../🌡️host-capacity/🟦️.ts"),{invocationPlanRequestV1}=await import("../../../../🧭️invocation/🛰️plan/🟦️.ts"),root=process.cwd(),directory=mkdtempSync(join(tmpdir(),"cargo-capacity-")),args=["run","workspace:deps-cargo","--exclude-dependencies"],environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_BUILD_TOOL:"semio",SEMIO_LANGUAGE:"en"},policy=BUILD_HOST_CAPACITY_POLICY_V1,sample=async()=>({host:{version:1 as const,atMs:Date.now(),platform:process.platform as "darwin"|"linux"|"win32",cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:2000,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
 try{expect(await invocationPlanRequestV1(root,args,environment)).toBeUndefined();const declared=policy.operations.find(row=>row.name==="dependencies")!;expect(declared.minimumMegabytes).toBe(2304);await withBuildCapacityV1(args,environment,async granted=>{expect(granted.handle!.reservedMegabytes).toBe(declared.fixedMegabytes);expect(granted.handle!.reservedMegabytes).toBeGreaterThanOrEqual(declared.minimumMegabytes!);},{repositoryRoot:root,directory,policy,sample,observe:async()=>160,write:()=>{},disk:{partition:()=>undefined}});}finally{rmSync(directory,{recursive:true,force:true});}
});

test("graph-free Python selects only the exact workspace recovery command",()=>{
 const db=new Database(":memory:");
 const root=mkdtempSync(join(tmpdir(),"python-recovery-"));
 const project=JSON.parse(readFileSync(join(process.cwd(),"📋️project.json"),"utf8"));
 const target=project.targets["deps-python"];
 const validate=new Ajv({strict:true}).addSchema(schema).getSchema(schema.$id+"#/$defs/NativePythonDependenciesTarget")!;
 const write=(python:unknown)=>writeFileSync(join(root,"📋️project.json"),JSON.stringify({name:"workspace",targets:{"deps-cargo":project.targets["deps-cargo"],"deps-python":python}}));
 try{
  expect(validate(target),JSON.stringify(validate.errors)).toBe(true);
  write(target);
  for(const row of pythonCases){
   const oracle=db.query("SELECT CASE WHEN ?1='run' AND ?3 IN ('--exclude-dependencies','--exclude-dependencies=true') AND ?4=3 THEN CASE ?2 WHEN 'workspace:deps-python' THEN 'python' WHEN 'workspace:deps-cargo' THEN 'cargo' END END target").get(row.args[0],row.args[1]??null,row.args[2]??null,row.args.length) as {target:string|null};
   const plan=readNativeRepoRecoveryPlanV1(root,row.args);
   expect(oracle.target).toBe(row.target);
   expect<string|null>(plan?.kind==="native-dependencies"?plan.target:null).toBe(row.target);
  }
  for(const changed of [{...target,dependsOn:[]},{...target,options:project.targets["deps-cargo"].options},{...target,cache:true}]){
   expect(validate(changed)).toBe(false);
   write(changed);
   expect(()=>readNativeRepoRecoveryPlanV1(root,pythonCases[0]!.args)).toThrow("Exact authored native dependencies target required");
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("scoped cargo recovery schema agrees with Ajv",()=>{
 const validate=new Ajv({strict:true}).addSchema(schema).getSchema(schema.$id+"#/$defs/NativeScopedCargoRecovery");
 expect(validate).toBeDefined();
 for(const row of scopedCases){expect(validate!(row.value),JSON.stringify(validate!.errors)).toBe(row.valid);expect(validateJsonSchemaSubset(schema.$defs.NativeScopedCargoRecovery,row.value).length===0).toBe(row.valid);}
});

test("scoped cargo recovery selects one native owner before graph bootstrap",()=>{
 const root=process.cwd(),manifest="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/Cargo.toml",base=["run","workspace:deps-cargo","--exclude-dependencies"];
 const valid=readNativeRepoRecoveryPlanV1(root,[...base,"--cargo-manifest",manifest]);
 expect(valid).toEqual({kind:"native-dependencies",target:"cargo",owner:root,manifest});
 for(const tail of [["--cargo-manifest"],["--cargo-manifest",""],["--cargo-manifest",manifest,"--all"],["--scope",manifest]])expect(readNativeRepoRecoveryPlanV1(root,[...base,...tail])).toBeUndefined();
 expect(readNativeRepoRecoveryPlanV1(root,["run","workspace:deps-python","--exclude-dependencies","--cargo-manifest",manifest])).toBeUndefined();
});

test("scoped recovery retains original owner, network and exact manifest",async()=>{
 const {createBuildBootstrapCapabilitiesV1}=await import("../../../../📥️caller/📤️child/🟦️.ts"),routing=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{runNativeRepoRecoveryV1}=await import("../../🟦️.ts"),root=process.cwd(),manifest="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/Cargo.toml",args=["run","workspace:deps-cargo","--exclude-dependencies","--cargo-manifest",manifest];
 for(const offline of ["true","false"]){
  const capabilities=await createBuildBootstrapCapabilitiesV1(root,["repo",...args],{SEMIO_BUILD_MODE:"prototype",SEMIO_BUILD_TOOL:"nx",CARGO_NET_OFFLINE:offline});
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:scoped-cargo",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async original=>{
   const control=routing.createIssuedResourceControlV1(original,"scoped-cargo-test",5000);let calls=0;
   expect(await runNativeRepoRecoveryV1(root,args,original,control,{nativeDependencies:async(context,kind,selected)=>{calls++;expect(kind).toBe("cargo");expect(selected).toBe(manifest);expect(context.invocation).toBe(original);expect(context.control).toBe(control);expect((context.invocation.capabilities as {native:{network:{offline:boolean}}}).native.network.offline).toBe(offline==="true");}})).toBe(true);
   expect(calls).toBe(1);
  });
 }
});
