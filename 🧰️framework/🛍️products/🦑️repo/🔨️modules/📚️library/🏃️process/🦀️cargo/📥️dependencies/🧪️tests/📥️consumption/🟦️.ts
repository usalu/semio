import{test,expect}from"bun:test";
import{readFile}from"node:fs/promises";
import ts from"typescript";
import{resolve}from"node:path";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import*as routing from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{admitRepositoryCargoInputsV1,repositoryCargoCompilerInputsV1,type AdmitRepositoryCargoInputsPortsV1,type RepositoryCargoCompilerInputsPortsV1}from"../../🟦️.ts";
import profileSchema from"../../../../../🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json";
import schema from"./🧬️schema.json";
import corpus from"./🔣️.json";
import argumentsCorpus from"./arguments.json";
import callers from"./callers.json";
import recoveryCases from"./wasm-recovery.json";
import{buildRepositoryWasmWebV1,type BuildRepositoryWasmWebPortsV1}from"../../../../🕸️wasm/🔣️policy/🟦️.ts";
import{prepareRepositoryCargoSchedulerV1,repositorySchedulerSelectionV1,type PrepareRepositoryCargoSchedulerPortsV1}from"../../../🧰️native-helpers/🟦️.ts";
import schedulerRoots from "./scheduler-roots.json" with {type:"json"};

test("scheduler preparation selects exactly the admitted workspace",async()=>{
 const {join,relative}=await import("node:path"),{schedulerCargoSelectionV1,ADMISSION_PROTOCOL_DIGEST_V1}=await import("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts"),selected=schedulerCargoSelectionV1(),root=process.cwd(),target=join(root,"original-workspace"),manifest=join(target,relative(root,selected.manifest)),db=new Database(":memory:");
 try{
  expect(repositorySchedulerSelectionV1(selected,root)===selected).toBe(schedulerRoots.sameRoot.identity);
  const result=repositorySchedulerSelectionV1(selected,target,()=>`[package.metadata.semio.admission]\nprotocol = "${ADMISSION_PROTOCOL_DIGEST_V1}"\n`);
  const oracle=db.query("select count(*) as n from json_each(?1) a join json_each(?1) b on b.key=a.key+1 where a.value='--manifest-path' and b.value=?2").get(JSON.stringify(result.args),manifest);
  expect(result===selected).toBe(schedulerRoots.differentRoot.identity);expect(result.manifest).toBe(manifest);expect(oracle).toEqual({n:schedulerRoots.differentRoot.manifestArguments});
  expect(()=>repositorySchedulerSelectionV1(selected,target,()=>`[package.metadata.semio.admission]\nprotocol = "${"0".repeat(64)}"\n`)).toThrow("running-broker-protocol-differs");
  expect(()=>repositorySchedulerSelectionV1({...selected,manifest:join(root,"foreign","Cargo.toml")},target)).toThrow("must project");
 }finally{db.close();}
});

test("Cargo dependency configuration authenticates explicit Original consumption before storage",async()=>{
 const ajv=new Ajv({strict:false}),valid=ajv.compile(profileSchema.definitions.Consumption);expect(ajv.validate(schema,corpus)).toBe(true);const database=new Database(":memory:");
 try{database.exec("create table cases(id text primary key,issued integer,valid integer,cancelled integer,effects integer)");for(const row of corpus)await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"cargo:consumption-law",maximumElapsedMilliseconds:5000},{native:{fixture:"no-storage"}},Date.now()),async original=>{
  const stopped=new AbortController(),control=routing.createIssuedResourceControlV1(original,"cargo:consumption",0,stopped.signal),primary=Object.freeze(Error("Modeled storage boundary"));if(row.cancelled)stopped.abort(primary);let effects=0;const ports=({requireNativeStorageReservationV1:()=>{effects++;throw primary;}}) as never,run=(options:any)=>admitRepositoryCargoInputsV1(options,null,ports);let failed=false,failure:unknown;try{await run({invocation:row.invocation==="issued"?original:{...original},consumption:row.consumption,workspace:process.cwd(),cwd:process.cwd(),manifest:resolve("Cargo.toml"),args:[],network:{offline:true},control,storage:{},environment:{}});}catch(error){failed=true;failure=error;}expect(failed).toBe(true);expect(effects).toBe(row.effects);if(row.effects||row.cancelled)expect(failure).toBe(primary);database.query("insert into cases values(?,?,?,?,?)").run(row.id,Number(row.invocation==="issued"),Number(valid(row.consumption)),Number(row.cancelled),row.effects);expect((database.query("select issued and valid and not cancelled accepted from cases where id=?").get(row.id)as{accepted:number}).accepted).toBe(row.effects);routing.requireIssuedScriptInvocationV1(original);
 });}finally{database.close();}
});

test("the Wasm compiler caller consumes complete command continuations under the actual phase",async()=>{
 expect(new Ajv({strict:false}).validate(schema.definitions.Callers,callers)).toBe(true);const database=new Database(":memory:"),{join,resolve:resolvePath}=await import("node:path");
 try{database.exec("create table calls(kind text primary key,count integer)");for(const row of callers)await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"cargo:caller-continuation-law",maximumElapsedMilliseconds:5000},{native:{fixture:"modeled-ports"}},Date.now()),async original=>{
  const root=process.cwd(),storage={recheck:async()=>{}},environment={SEMIO_BUILD_MODE:"prototype",CARGO_BUILD_BUILD_DIR:root,PATH:join(root,"prepared-tools")};let calls=0,actualPhase:ReturnType<typeof routing.createIssuedResourceControlV1>|undefined;
  const runCompiler=async(options:any)=>{const phase=routing.createRequestedIssuedResourceControlV1(options.control,1000),args=[row.operation,"--locked","--offline"];expect(typeof options.withCargoInputs).toBe("function");await options.withCargoInputs({manifest:join(root,"Cargo.toml"),cwd:root,arguments:args,environment:options.environment,control:phase},async(actual:{arguments:readonly string[];environment:Readonly<Record<string,string|undefined>>;control:ReturnType<typeof routing.createIssuedResourceControlV1>})=>{expect(actual.arguments).toEqual([...args,"--config","profile.prototype.opt-level=1"]);expect(actual.environment).toEqual({...options.environment,ACTUAL_CONSUMED:"true"});expect(actual.control).toBe(actualPhase!);routing.requireIssuedResourceControlRefinementV1(phase,actual.control);calls++;});};
  const withWorkspace=async(_storage:unknown,_directory:string,phase:ReturnType<typeof routing.createIssuedResourceControlV1>,body:Function)=>{expect(phase).toBe(actualPhase!);return body();};
  const inputs=({requireNativeStorageReservationV1:()=>{},repositoryCargoManifestArgumentsV1:((_options:unknown,_manifest:string,args:readonly string[])=>[...args]) as never,withCompilerWorkspaceSharedWriteV1:withWorkspace as never,withRepositoryCargoInputsV1:(async(request:any,body:Function)=>{routing.requireIssuedResourceControlInvocationV1(request.control,original);expect(request.invocation).toBe(original);expect(request.consumption).toEqual({kind:"compiler",producer:row.producer,operation:row.operation});expect(request.storage).toBe(storage);actualPhase=routing.createRequestedIssuedResourceControlV1(request.control,500);return body({control:actualPhase,environment:{...request.environment,ACTUAL_CONSUMED:"true"},recheck:async()=>{},selections:[{manifest:resolvePath(request.manifest),cwd:resolvePath(request.cwd),arguments:[...request.args,"--config","profile.prototype.opt-level=1"]}]});}) as never}) as never;
  const ports=({readNativeCallerAuthorityV1:(()=>({repositoryRoot:root,original:{buildMode:"prototype"}})) as never,resolveRepositoryWasmSourceV1:async()=>({root,owner:"owner",rsDir:join(root,"owned"),componentDir:join(root,"owned"),snapshot:{}}),prepareRepositoryCargoSchedulerV1:async()=>"/scheduler",runtimeWhichV1:()=>undefined,repositoryCargoNetworkV1:(()=>({offline:true})) as never,repositoryWasmBuildPolicyV1:(()=>({bindgen:{command:"wasm-bindgen"},searchPath:""})) as never,wasmCompilerSelectionArgumentsV1:(()=>({cargo:{}})) as never,repositoryCargoPreparationStorageV1:(()=>({})) as never,requireNativeStoragePathV1:((_root:unknown,path:string)=>path) as never,prepareCargoWorkspaceInvocation:async()=>{},retryAfterOutOfSpaceV1:(async(_:unknown,run:()=>Promise<unknown>)=>run()) as never,
   withRepositoryCompilerStoreLaneV1:(async(store:unknown,phase:ReturnType<typeof routing.createIssuedResourceControlV1>,_request:unknown,body:Function)=>{routing.requireIssuedResourceControlInvocationV1(phase,original);return body(store,phase);}) as never,
   withRepositoryCompilerStoreV1:(async(_root:string,_mode:string,phase:ReturnType<typeof routing.createIssuedResourceControlV1>,_env:unknown,body:Function)=>{routing.requireIssuedResourceControlInvocationV1(phase,original);return body({root,storage,environment,buildDirectory:root,captureDirectory:root,sourceBoundary:{},recheck:async()=>{}},routing.createRequestedIssuedResourceControlV1(phase,2000));}) as never,
   repositoryCargoCompilerInputsV1:((options:Parameters<typeof repositoryCargoCompilerInputsV1>[0])=>repositoryCargoCompilerInputsV1(options,inputs)) as never,buildWasmWebV1:runCompiler as never}) as never;
  await buildRepositoryWasmWebV1({invocation:original,producer:row.producer,control:routing.createIssuedResourceControlV1(original,"wasm:caller",0),rsDir:join(root,"owned"),componentDir:join(root,"owned"),pkg:{files:[]},consume:async()=>{}} as never,ports);
  database.query("insert into calls values(?,?)").run(row.kind,calls);expect((database.query("select count=1 accepted from calls where kind=?").get(row.kind)as{accepted:number}).accepted).toBe(1);routing.requireIssuedScriptInvocationV1(original);
 });}finally{database.close();}
});

test("Wasm ENOSPC relief runs after lane cleanup and preserves terminal failures",async()=>{
 const db=new Database(":memory:"),{join}=await import("node:path"),{withEnospcReliefV1,repositoryDiskFullV1}=await import("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts"),{gcOutOfSpaceV1}=await import("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts");
 const source=await readFile(new URL("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("retry.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="retryAfterOutOfSpaceV1");if(!node)throw Error("Actual retry owner required");
 const retryCode=ts.transpileModule(node.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 try{db.exec("create table oracle(kind text,attempts integer,reliefs integer)");for(const row of recoveryCases)db.query("insert into oracle values (?,?,?)").run(row.kind,row.attempts,row.reliefs);
 for(const row of recoveryCases)await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:wasm-recovery",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
  const abort=new AbortController(),control=routing.createIssuedResourceControlV1(invocation,"test:wasm-recovery",0,abort.signal),root=process.cwd(),full=Object.assign(Error("disk full"),{code:"ENOSPC"}),foreign=Error("foreign"),cleanup=Error("cleanup"),cancel=Error("cancelled"),events:string[]=[];let attempts=0,reliefs=0,held=false;
  const retryScope={unitCacheRootV1:(path:string)=>path,repositoryDiskFullV1,gcOutOfSpaceV1,withEnospcReliefV1,measureVolumeV1:()=>({volumeBytes:100}),collectAfterOutOfSpaceV1:async()=>{expect(held).toBe(false);events.push("relief");reliefs++;return {nativeBytes:row.kind==="no-relief"?0:1,lanes:0,sessions:0,incremental:0};}};
  const retry=Function(...Object.keys(retryScope),retryCode+";return retryAfterOutOfSpaceV1;")(...Object.values(retryScope));
  const store={root,buildDirectory:root,captureDirectory:root,sourceBoundary:{},storage:{recheck:async()=>{}},environment:{}},ports=({readNativeCallerAuthorityV1:()=>({repositoryRoot:root,original:{buildMode:"prototype"}}) as never,resolveRepositoryWasmSourceV1:async()=>({root,owner:"owner",rsDir:join(root,"owned"),componentDir:join(root,"owned"),snapshot:{}}),prepareRepositoryCargoSchedulerV1:async()=>"/scheduler",runtimeWhichV1:()=>undefined,scriptInvocationEnvironment:()=>({}),wasmCompilerSelectionArgumentsV1:()=>({cargo:[]}),withRepositoryCompilerStoreV1:async(_:unknown,_mode:unknown,phase:unknown,_env:unknown,body:Function)=>body(store,phase),repositoryCargoPreparationStorageV1:()=>({}),requireNativeStoragePathV1:(_:unknown,path:string)=>path,prepareCargoWorkspaceInvocation:async()=>{},resolveLanguageV1:()=>({language:"en"}),CATALOG_LANGUAGES_V1:["en","de"],repositoryWasmBuildPolicyV1:()=>({bindgen:{command:"wasm-bindgen"},searchPath:""}),repositoryCargoCompilerInputsV1:()=>()=>{},repositoryCargoNetworkV1:()=>({}),buildWasmWebV1:async()=>{attempts++;events.push("compile");if(attempts===1){if(row.kind==="cancel"){abort.abort(cancel);throw full;}throw row.kind==="foreign"?foreign:full;}},withRepositoryCompilerStoreLaneV1:async(_:unknown,phase:unknown,_request:unknown,body:Function)=>{held=true;events.push("lane");try{return await body(store,phase);}finally{held=false;events.push("retire");if(row.kind==="cleanup")throw cleanup;}},retryAfterOutOfSpaceV1:retry}) as never;
  let failure:unknown;try{await buildRepositoryWasmWebV1({invocation,producer:"browser-module",control,rsDir:join(root,"owned"),componentDir:join(root,"owned"),pkg:{files:[]},consume:async()=>{}},ports);}catch(error){failure=error;}
  const oracle=db.query("select attempts,reliefs from oracle where kind=?").get(row.kind);expect({attempts,reliefs}).toEqual(oracle);
  if(row.kind==="full"){expect(failure).toBeUndefined();expect(events).toEqual(["lane","compile","retire","relief","lane","compile","retire"]);}else{expect(failure).toBe(row.kind==="foreign"?foreign:row.kind==="cleanup"?cleanup:row.kind==="cancel"?cancel:full);expect(events).toEqual(row.kind==="no-relief"?["lane","compile","retire","relief"]:["lane","compile","retire"]);}
  if(row.kind!=="cancel")expect(await routing.withIssuedResourceOperationV1(control,async()=>true)).toBe(true);
 });}finally{db.close();}
});


test("Cargo relay consumption classifies only declared compiler and resolution commands",async()=>{
 expect(new Ajv({strict:false}).validate(schema.definitions.Arguments,argumentsCorpus)).toBe(true);const api=await import("../../🟦️.ts"),database=new Database(":memory:");expect("repositoryCargoConsumptionV1"in api).toBe(true);try{database.exec("create table cases(id integer primary key,kind text,operation text)");for(const[index,row]of argumentsCorpus.entries()){database.query("insert into cases values(?,?,?)").run(index,row.kind,row.operation);const oracle=database.query("select kind,operation from cases where id=?").get(index)as{kind:string|null;operation:string|null};if(oracle.kind===null)expect(()=>api.repositoryCargoConsumptionV1(row.args,"artifact")).toThrow();else expect(JSON.stringify(api.repositoryCargoConsumptionV1(row.args,"artifact"))).toBe(JSON.stringify(oracle.kind==="resolution"?{kind:"resolution"}:{kind:"compiler",producer:"artifact",operation:oracle.operation}));}}finally{database.close();}
});

test("a nested offline registry read is covered by an online declaration and never the converse",async()=>{
 const source=await readFile(new URL("../../🟢️ready/💾️storage/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("ready.ts",source,ts.ScriptTarget.Latest,true);let text="";
 tree.forEachChild(node=>{if(ts.isVariableStatement(node)&&node.getText(tree).includes("registryCoveredV1"))text=node.getText(tree);});
 expect(text).toContain('row.args.includes("--offline")&&scope.selections.has(');expect(text).toContain("offline:false");expect(source).toContain("options.requests.find(value=>!registryCoveredV1(scope,value))");expect(source).not.toContain("[DEB"+"UG]");
});

test("scheduler cold bootstrap retains admitted inputs before capacity and honors original network authority",async()=>{
 const vectors=(await import("./scheduler.json")).default,contract=(await import("./scheduler.schema.json")).default;expect(new Ajv({strict:true}).validate(contract,vectors)).toBe(true);
 const database=new Database(":memory:");
 try{database.exec("create table events(case_id text,position integer,event text)");for(const row of vectors){
  const events:string[]=[],control={id:"original"},phase={id:"inputs"},writer={id:"writer"},cpu={id:"cpu"},environment={CARGO_TARGET_DIR:"/bounded/target",SEMIO_BUILD_MODE:"prototype"},admittedEnvironment={...environment,ACTUAL:"admitted"},invocation={},storage={},args=["build","--locked","--release"],admittedArgs=[...args,"--config","actual=1"],failure=Error(row.id);let live=false;
  const store={environment,toolchain:{digest:"toolchain"},storage,control,buildDirectory:"/bounded/build",sourceBoundary:{}},ports=({
   requireIssuedResourceControlInvocationV1:(actual:unknown,original:unknown)=>{expect(actual).toBe(control);expect(original).toBe(invocation);},
   schedulerSelectedManifestV1:()=>"/source/Cargo.toml",schedulerSourceDigestV1:()=>"source",schedulerIdentityV1:()=>"identity",schedulerAvailableDirectoriesV1:()=>({target:"/bounded/target/s/lane",build:"/bounded/build/s/lane"}),
   readSchedulerExecutablesV1:()=>{events.push("receipt");return row.cached?new Map([["semio-build-scheduler","/bounded/scheduler"]]):undefined;},
   readBuildMode:(mode:string)=>{expect(mode).toBe("prototype");return mode;},schedulerCargoSelectionV1:(_examples:boolean,mode:string)=>{expect(mode).toBe("prototype");return{manifest:"/source/Cargo.toml",args};},readNativeStorageReservationPolicyV1:()=>({leaseDirectory:"/leases"}),readNativeCallerAuthorityV1:(()=>({repositoryRoot:"/source"})) as never,repositoryCargoNetworkV1:()=>({offline:row.offline}),
   withRepositoryCargoInputsV1:async(request:any,body:Function)=>{events.push("inputs");expect(request.network).toEqual({offline:row.offline});expect(request.args).toBe(args);expect(request.storage).toBe(storage);expect(request.consumption).toEqual({kind:"compiler",producer:"artifact",operation:"build"});if(row.failure==="fetch")throw failure;live=true;try{return await body({control:phase,environment:admittedEnvironment,selections:[{arguments:admittedArgs}]});}finally{live=false;events.push("retire");}},
   withCompilerWorkspaceSharedWriteV1:async(_storage:unknown,_directory:string,actual:unknown,body:Function)=>{expect(actual).toBe(phase);expect(live).toBe(true);events.push("writer");return body(writer);},
   withCompilerCapacityConsumptionV1:async(request:any,body:Function)=>{expect(request.control).toBe(writer);expect(request.environment).toBe(admittedEnvironment);expect(request.request).toEqual({kind:"exact",parallelism:1});events.push("capacity");return(await body({},cpu))();},
   shareSchedulerBuildV1:async(request:{environment:unknown;targetDirectory:string;build:()=>Promise<ReadonlyMap<string,string>>})=>{expect(live).toBe(true);expect(request.environment).toBe(admittedEnvironment);expect(request.targetDirectory).toBe("/bounded/target/s/lane");return request.build();},
   buildSchedulerV1:async(request:any)=>{events.push("compile");expect(live).toBe(true);expect(request.control).toBe(cpu);expect(request.arguments).toBe(admittedArgs);expect(request.environment).toBe(admittedEnvironment);if(row.failure==="compile")throw failure;return new Map([["semio-build-scheduler","/bounded/scheduler"]]);},existsSync:()=>true,refuseProcessV1:()=>Error("absent")
  }) as never,run=(inv:any,ctl:any,workspace:string,store:any)=>prepareRepositoryCargoSchedulerV1(inv,ctl,workspace,store,undefined,undefined,ports);
  if(row.failure)await expect(run(invocation,control,"/source",store)).rejects.toBe(failure);else expect(await run(invocation,control,"/source",store)).toBe("/bounded/scheduler");
  expect(events).toEqual(row.events);expect(live).toBe(false);events.forEach((event,index)=>database.query("insert into events values(?,?,?)").run(row.id,index,event));
  if(!row.cached&&row.failure!=="fetch")expect((database.query("select (select position from events where case_id=? and event='inputs') < (select position from events where case_id=? and event='capacity') and (select position from events where case_id=? and event='compile') < (select position from events where case_id=? and event='retire') accepted").get(row.id,row.id,row.id,row.id)as{accepted:number}).accepted).toBe(1);
 }}finally{database.close();}
});

test("scheduler selections survive the actual issued prototype and release profile admission",async()=>{
 const {schedulerCargoSelectionV1}=await import("@semio-tech/process/artifacts/native-build/admission"),{renderCargoProfileConfigurationV1,cargoProfileInvocationArgumentsV1}=await import("../../../../../🏗️build/🎚️mode/🦀️profile/🟦️.ts");
 for(const mode of ["prototype","release"]as const){const selected=schedulerCargoSelectionV1(false,mode),rendered=renderCargoProfileConfigurationV1({version:1,mode,target:"x86_64-unknown-linux-gnu",producer:"artifact",operation:"build"},"scheduler","isolated"),args=cargoProfileInvocationArgumentsV1(selected.args,rendered);expect(args[args.indexOf("--profile")+1]).toBe(mode);expect(args).toContain(selected.manifest);expect(args).toContain("--locked");expect(()=>cargoProfileInvocationArgumentsV1(schedulerCargoSelectionV1(false,mode==="prototype"?"release":"prototype").args,rendered)).toThrow("Cargo profile conflicts");}
});
