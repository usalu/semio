import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1,admitDarwinRustCompilerCaseModeV1} from "./🍎️substrate/🟦️.ts";
import {originalCompilerCanServeV1} from "./🍎️substrate/🌱️birth/🛠️setup.ts";
import fixture from "./📥️preflight.json" with {type:"json"};

import caseSchema from "./📥️preflight.schema.json" with {type:"json"};
import {nativeDirectoryProtocolV1,observeNativeDirectoryStateV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";

test("the live preflight package exposes its native directory observer",()=>{
 expect(typeof observeNativeDirectoryStateV1).toBe("function");
});

test("existing compiler preflight requires current original custody",async()=>{
 const source=ts.createSourceFile("preflight.ts",readFileSync(new URL("./📥️preflight.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),functions=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&["possiblyAttached","observeExistingRepositoryCompilerV1","preflightExistingRepositoryCompilerV1","requireExistingRepositoryCompilerV1"].includes(node.name?.text??""));
 expect(functions).toHaveLength(4);const script=ts.transpileModule(functions.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return {preflightExistingRepositoryCompilerV1,requireExistingRepositoryCompilerV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,validate=new Ajv({strict:true}).compile(caseSchema),db=new Database(":memory:");
 try{for(const row of fixture.cases){expect(validate(row),row.id).toBe(true);let reads=0,rechecks=0,mountedReads=0;const declaration={directory:row.id==="dedicated-sensitive"?"/state/rust-substrate/compiler-volume/r":"/state/b/r",filesystemBytes:10,capacityBytes:11};
 const ports={existsSync:(path:string)=>path.startsWith("/state/b/l/")?row.lease!=="absent":row.rust!=="absent",nativeStorageMountedAtV1:()=>"mountedReceipts" in row&&row.mountedReceipts,observeNativeDirectoryStateV1:(path:string)=>{if("mountedReceipts" in row&&row.mountedReceipts)throw Error("directory observer cannot read mounted receipt");const state=path==="/state/b/l"?row.lease:row.rust;if(state==="unknown")throw Error("unknown");return state;},join,dirname,resolve,requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},nativePlatformExistingImageCustodyPublishedV1:()=>true,repositoryLeaseDirectoryV1:()=>"/state/b/l/m/data",repositoryFundedDarwinCompilerPlacementV1:()=>({child:{leaseDirectory:"/state/b/l/m/data"}}),repositoryFundedDarwinCompilerPresentV1:()=>"placement" in row,repositoryRegisteredDarwinCompilerPlacementV1:async()=>"placement" in row?({child:{leaseDirectory:"/state/b/l/m/data"}}):undefined,withAdoptedDarwinCompilerChildV1:async(_p:unknown,_i:unknown,_c:unknown,body:()=>Promise<unknown>,mode:string)=>{mountedReads++;expect(mode).toBe("preflight");if(row.proof==="invalid")throw Error("proof-error");return (body as (image:unknown,control:unknown)=>Promise<unknown>)({root:"/child"},{signal:new AbortController().signal});},process:{platform:"darwin"},DARWIN_RUST_COMPILER_SUBSTRATE_V1:{platform:"darwin",caseMode:"sensitive",directoryBackend:"directory-partition",mountedBackend:"mounted-image"},repositoryCompilerHostV1:()=>"/workspace",callerMachineRootV1:()=>"/workspace",callerMachineWorkspaceV1:()=>"/workspace",repositoryStrictStorageV1:()=>declaration,repositoryCacheBudgetV1:()=>({partitions:{leases:{directory:"/state/b/l"}}}),withExistingRepositoryStrictCommandLeasesV1:async(_w:unknown,_i:unknown,_c:unknown,body:()=>Promise<unknown>)=>row.lease==="attached"?body():undefined,withExistingRepositoryLeaseNamespaceV1:async(_w:unknown,_c:unknown,body:(directory:string)=>Promise<unknown>)=>body("/state/b/l/m/data"),withNativePlatformExistingImageReadV1:async(options:any,body:(read:unknown)=>Promise<unknown>)=>{reads++;expect(options.directory).toBe(declaration.directory);if(row.proof==="invalid")throw Error("proof-error");return body({root:join(declaration.directory,"m"),image:join(declaration.directory,"fixed.dir"),recheck:async()=>{rechecks++;}});},nativeDirectoryProtocolV1:()=>({root:"m",refusals:{caseInsensitive:"refuse"}}),nativeDirectoryCaseModeV1:(path:string)=>{expect(path).toBe(declaration.directory);return "hostMode" in row?row.hostMode:row.mode;},nativePlatformExistingImageReadBackendV1:()=>"backend" in row?row.backend:"directory-partition"};
 const bindings={...ports,admitDarwinRustCompilerCaseModeV1,readNativeCallerAuthorityV1:()=>({repositoryRoot:"/workspace"}),nativeImageMountedCaseSensitiveV1:async(path:string)=>{expect(path).toBe("placement" in row?"/child":join(declaration.directory,"m"));return "placement" in row?row.id!=="mounted-insensitive":row.mode==="sensitive"}},api=new Function(...Object.keys(bindings),script)(...Object.values(bindings)),run=api.preflightExistingRepositoryCompilerV1;let result="continue";try{await run("/workspace",{capabilities:{}},{});}catch(error){const message=(error as Error).message;result=message===nativeDirectoryProtocolV1().refusals.caseInsensitive?"refuse":message==="Original mounted compiler command lease required"?"lease-error":message;}
 const oracle=db.query("select case when ?5 then case when ?1!='attached' then 'lease-error' when ?3='invalid' then 'proof-error' when ?6 then 'refuse' else 'continue' end when ?1!='attached' or ?2!='attached' then 'continue' when ?3='invalid' then 'proof-error' when ?4='fold-safe' then 'refuse' else 'continue' end result").get(row.lease,row.rust,row.proof,row.mode,Number("placement" in row),Number(row.id==="mounted-insensitive")) as {result:string};expect(result,row.id).toBe(row.result);expect(result,row.id).toBe(oracle.result);if(reads&&row.proof==="valid")expect(rechecks).toBe(2);if("placement" in row){expect(reads).toBe(0);expect(mountedReads).toBe(row.lease==="attached"?1:0);}let strict="continue";try{await api.requireExistingRepositoryCompilerV1("/workspace",{capabilities:{}},{});}catch(error){const message=(error as Error).message;strict=message==="Existing Darwin compiler custody required"?"missing":message===nativeDirectoryProtocolV1().refusals.caseInsensitive?"refuse":message==="Original mounted compiler command lease required"?"lease-error":message;}const expectedStrict=row.result==="continue"&&!("placement" in row)&&(row.lease!=="attached"||row.rust!=="attached")?"missing":row.result;expect(strict,row.id).toBe(expectedStrict);const strictOracle=db.query("select case when ?1=\"continue\" and not ?2 and (?3!=\"attached\" or ?4!=\"attached\") then \"missing\" else ?1 end result").get(row.result,Number("placement" in row),row.lease,row.rust) as {result:string};expect(strict,row.id).toBe(strictOracle.result);if(row.id==="lease-absent"){const other={...bindings,process:{platform:"linux"}};const portable=new Function(...Object.keys(other),script)(...Object.values(other));await expect(portable.requireExistingRepositoryCompilerV1("/workspace",{capabilities:{}},{})).resolves.toBeUndefined();}
 }}finally{db.close();}
});
test("native dependencies enter the shared compiler admission before opening a Cargo store",()=>{
 const native=readFileSync(new URL("../../../🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts",import.meta.url),"utf8");
 const preparation=readFileSync(new URL("../../../📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts",import.meta.url),"utf8");
 expect(native.slice(native.indexOf("async runWithControl("))).toContain("await withRepositoryCargoPreparationV1(");
 const body=preparation.slice(preparation.indexOf("export async function withRepositoryCargoPreparationV1"));
 const setup=body.indexOf(".ensureDarwinCompilerLaneV1("),read=body.indexOf("await requireRepositoryCompilerCaseV1("),open=body.indexOf("=>withRepositoryCompilerStoreV1(");
 expect(setup).toBeGreaterThan(-1);
 expect(read).toBeGreaterThan(setup);
 expect(open).toBeGreaterThan(read);
});

test("a rust image whose lease databases were never published holds no compiler custody and its existing-only read is never entered",async()=>{
 const source=ts.createSourceFile("preflight.ts",readFileSync(new URL("./📥️preflight.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),functions=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&["possiblyAttached","observeExistingRepositoryCompilerV1","preflightExistingRepositoryCompilerV1","requireExistingRepositoryCompilerV1"].includes(node.name?.text??"")),script=ts.transpileModule(functions.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return {preflightExistingRepositoryCompilerV1,requireExistingRepositoryCompilerV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const published of[false,true]){
  const probes:string[][]=[];let reads=0;
  const bindings={existsSync:()=>true,nativeStorageMountedAtV1:()=>false,observeNativeDirectoryStateV1:()=>"attached",join,dirname,resolve,requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},repositoryFundedDarwinCompilerPlacementV1:()=>({}),repositoryFundedDarwinCompilerPresentV1:()=>false,withAdoptedDarwinCompilerChildV1:async()=>undefined,process:{platform:"darwin"},DARWIN_RUST_COMPILER_SUBSTRATE_V1:{platform:"darwin",caseMode:"sensitive",directoryBackend:"directory-partition",mountedBackend:"mounted-image"},repositoryCompilerHostV1:()=>"/workspace",callerMachineRootV1:()=>"/workspace",callerMachineWorkspaceV1:()=>"/workspace",repositoryStrictStorageV1:()=>({directory:"/state/b/r",filesystemBytes:10,capacityBytes:11}),repositoryCacheBudgetV1:()=>({partitions:{leases:{directory:"/state/b/l"}}}),repositoryLeaseDirectoryV1:()=>"/state/b/l/m/data",nativePlatformExistingImageCustodyPublishedV1:(lease:string,directory:string)=>{probes.push([lease,directory]);return published;},withExistingRepositoryStrictCommandLeasesV1:async()=>{reads++;return "sensitive";},withExistingRepositoryLeaseNamespaceV1:async()=>undefined,withNativePlatformExistingImageReadV1:async()=>undefined,nativeDirectoryProtocolV1:()=>({root:"m",refusals:{caseInsensitive:"refuse"}}),nativeDirectoryCaseModeV1:()=>"sensitive",readNativeCallerAuthorityV1:()=>({repositoryRoot:"/elsewhere"}),nativeImageMountedCaseSensitiveV1:async()=>true},api=new Function(...Object.keys(bindings),script)(...Object.values(bindings));
  await expect(api.preflightExistingRepositoryCompilerV1("/workspace",{capabilities:{}},{})).resolves.toBeUndefined();
  expect(probes,String(published)).toEqual([["/state/b/l/m/data","/state/b/r"]]);expect(reads,String(published)).toBe(published?1:0);
  if(published)await expect(api.requireExistingRepositoryCompilerV1("/workspace",{capabilities:{}},{})).resolves.toBeUndefined();
  else await expect(api.requireExistingRepositoryCompilerV1("/workspace",{capabilities:{}},{})).rejects.toThrow("Existing Darwin compiler custody required");
 }
});

test("setup reuses only an observed sensitive compiler before host birth",async()=>{
 const source=ts.createSourceFile("setup.ts",readFileSync(new URL("./🍎️substrate/🌱️birth/🛠️setup.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="provisionDarwinCompilerSubstrateV1");if(!fn)throw Error("Setup owner required");
 const script=ts.transpileModule(fn.getText(source).replace(/^export /u,"")+";return provisionDarwinCompilerSubstrateV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{
  for(const row of fixture.setup){
   let births=0,probes=0;
   const events:string[]=[],placement={};
   const ports={
    dirname,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryPartitionBaseDirectoryV1:()=>"/state/rust",checkResourceLeaseControl:()=>{},
     nativeStorageBackendOfDirectoryV1:()=>({id:DARWIN_RUST_COMPILER_SUBSTRATE_V1.directoryBackend}),originalCompilerCanServeV1,DARWIN_RUST_COMPILER_SUBSTRATE_V1,
    observeExistingRepositoryCompilerV1:async()=>row.observed==="absent"?undefined:row.observed,
    probeNativeDirectoryCaseSensitivityV1:()=>{probes++;return row.hostSensitive;},
    repositoryFundedDarwinCompilerPlacementV1:()=>placement,
    repositoryCommittedDarwinCompilerLaneV1:()=>births===1&&row.completion!=="missing",
    reregisterDarwinCompilerLaneCustodyV1:async(selected:unknown)=>{expect(selected).toBe(placement);events.push("registered");},
    withAdoptedDarwinCompilerChildV1:async(selected:unknown)=>{expect(selected).toBe(placement);events.push("reopened");if(row.completion==="unreadable")throw Error("exact backing unavailable");},
    withDarwinCompilerParentSetupV1:async()=>{births++;events.push("creator-closed");},
   };
   const run=new Function(...Object.keys(ports),script)(...Object.values(ports));
   const oracle=db.query("select ?1 = 'fold-safe' or (?1 = 'absent' and not ?2) as birth, ?3 = 'ready' as success").get(row.observed,Number(row.hostSensitive),row.completion) as {birth:number;success:number};
   if(oracle.success)await expect(run({},{})).resolves.toBeUndefined();
   else await expect(run({},{})).rejects.toThrow(row.completion==="missing"?"Committed Darwin compiler lane required after setup":"exact backing unavailable");
   expect(Boolean(births),row.id).toBe(row.birth);
   expect(births,row.id).toBe(oracle.birth);
   expect(probes,row.id).toBe(row.observed==="absent"?1:0);
   expect(events,row.id).toEqual(!row.birth?[]:row.completion==="missing"?["creator-closed"]:["creator-closed","registered","reopened"]);
  }
 }finally{db.close();}
});

test("a funded compiler lane is present only when its directory exists and the lease databases of its adoption were published",()=>{
 const source=ts.createSourceFile("active.ts",readFileSync(new URL("./🍎️substrate/📍️layout/⚓️active.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="repositoryFundedDarwinCompilerPresentV1");if(!fn)throw Error("Present owner required");
 const script=ts.transpileModule(fn.getText(source).replace(/^export /u,"")+";return repositoryFundedDarwinCompilerPresentV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,placement={parent:{directory:"/c/parent",leaseDirectory:"/l"},child:{directory:"/c/child",leaseDirectory:"/l"}};
 for(const row of[{directory:false,published:["/c/parent","/c/child"],present:false},{directory:true,published:[],present:false},{directory:true,published:["/c/parent"],present:false},{directory:true,published:["/c/child"],present:false},{directory:true,published:["/c/parent","/c/child"],present:true}]){
  const probes:string[]=[],run=new Function("lstatSync","nativePlatformExistingImageCustodyPublishedV1",script)((path:string)=>path==="/c/child"&&row.directory?{}:undefined,(lease:string,directory:string)=>{probes.push(lease);return row.published.includes(directory);});
  expect(run(placement),JSON.stringify(row)).toBe(row.present);expect(probes.every(lease=>lease==="/l")).toBe(true);
 }
});

test("compiler parent recovery checks the backing and republishes custody before opening it",()=>{
 const text=readFileSync(new URL("./🍎️substrate/🌱️birth/🏪️parent.ts",import.meta.url),"utf8");
 const eligible=text.indexOf("await compilerLeftoverAdoptableV1("),guard=text.indexOf("if(adoptable){",eligible);
 const publish=text.indexOf("await publishCompilerImageCustodyRowsV1(",guard),recover=text.indexOf("return withRecoveredDarwinHostCommitmentV1(",publish);
 expect(eligible).toBeGreaterThan(-1);
 expect(guard).toBeGreaterThan(eligible);
 expect(publish).toBeGreaterThan(guard);
 expect(recover).toBeGreaterThan(publish);
 expect(text.indexOf("return withDarwinHostCommitmentV1(",recover)).toBeGreaterThan(recover);
});

test("compiler setup precedes adoption of an existing funded lane",()=>{
 const text=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),body=text.slice(text.indexOf("async function withRepositoryCompilerStoreOwnedV1"));
 const setup=body.indexOf(".ensureDarwinCompilerLaneV1(original,control)"),adopt=body.indexOf(".repositoryRegisteredDarwinCompilerPlacementV1(host,control)");
 expect(setup).toBeGreaterThan(-1); expect(adopt).toBeGreaterThan(setup);
});
