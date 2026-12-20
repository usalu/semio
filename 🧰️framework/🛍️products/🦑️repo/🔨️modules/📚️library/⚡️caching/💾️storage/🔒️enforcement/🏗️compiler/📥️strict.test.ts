import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join,dirname,resolve} from "node:path";
import ts from "typescript";
import {requireExistingRepositoryCompilerV1} from "./📥️preflight.ts";
import rows from "./📥️strict.json" with {type:"json"};

test("strict compiler readiness requires the exact existing qualified backing",async()=>{
 expect(typeof requireExistingRepositoryCompilerV1).toBe("function");
 const source=ts.createSourceFile("preflight.ts",readFileSync(new URL("./📥️preflight.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const names=["observeExistingRepositoryCompilerV1","preflightExistingRepositoryCompilerV1","requireExistingRepositoryCompilerV1"];
 const declarations=names.map(name=>{const node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);if(!node)throw Error("Preflight owner missing");return node.getText(source).replace(/^export /u,"");});
 const code=ts.transpileModule(declarations.join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){let rechecks=0,probes=0;const declaration={directory:"/repo/r",filesystemBytes:10,capacityBytes:11};
  const ports={join,dirname,resolve,process:{platform:"darwin"},requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},repositoryCompilerHostV1:()=>"/repo",callerMachineRootV1:()=>"/repo",callerMachineWorkspaceV1:()=>"/repo",readNativeCallerAuthorityV1:()=>({repositoryRoot:"/repo"}),repositoryRegisteredDarwinCompilerPlacementV1:async()=>undefined,repositoryStrictStorageV1:()=>declaration,repositoryCacheBudgetV1:()=>({partitions:{leases:{directory:"/repo/l"}}}),repositoryLeaseDirectoryV1:()=>"/repo/leases",possiblyAttached:()=>row.backend!=="missing",nativePlatformExistingImageCustodyPublishedV1:()=>row.proof,DARWIN_RUST_COMPILER_SUBSTRATE_V1:{platform:"darwin",directoryBackend:"directory-partition",mountedBackend:"mounted-image",caseMode:"sensitive"},withExistingRepositoryStrictCommandLeasesV1:async(_h:unknown,_i:unknown,_c:unknown,run:()=>Promise<unknown>)=>run(),withExistingRepositoryLeaseNamespaceV1:async(_h:unknown,_c:unknown,run:(p:string)=>Promise<unknown>)=>row.namespace?run("/repo/leases"):undefined,withNativePlatformExistingImageReadV1:async(_o:unknown,run:(image:unknown)=>Promise<unknown>)=>{if(!row.geometry)throw Error("geometry");return run({root:"/repo/r/m",image:join("/repo/r",row.backend==="mounted-image"?"fixed.dmg":"fixed.dir"),recheck:async()=>{rechecks++;}});},nativePlatformExistingImageReadBackendV1:()=>row.backend,nativeDirectoryProtocolV1:()=>({root:"m",refusals:{caseInsensitive:"case"}}),nativeDirectoryCaseModeV1:()=>{probes++;return row.sensitive?"sensitive":"fold-safe";},nativeImageMountedCaseSensitiveV1:async()=>{probes++;return row.sensitive;}};
  const run=Function(...Object.keys(ports),code+";return requireExistingRepositoryCompilerV1;")(...Object.values(ports));let accepted=true;try{await run("/repo",{capabilities:{}},{signal:new AbortController().signal});}catch{accepted=false;}
  const oracle=db.query("SELECT ?1=1 AND ?2 IN ('mounted-image','directory-partition') AND ?3=1 AND ?4=1 AND ?5=1 AS value").get(Number(row.namespace),row.backend,Number(row.proof),Number(row.geometry),Number(row.sensitive)) as {value:number};expect(accepted,row.id).toBe(row.accepted);expect(Boolean(oracle.value),row.id).toBe(row.accepted);if(row.accepted){expect(rechecks).toBe(2);expect(probes).toBe(1);}
 }}finally{db.close();}
});
