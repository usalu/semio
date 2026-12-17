import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join,dirname,resolve} from "node:path";
import ts from "typescript";
import fixture from "./preflight.json";

test("preflight imports and checks the existing Darwin directory under its original lease",async()=>{
 const imported=await import("../../📥️preflight.ts");expect(typeof imported.preflightExistingRepositoryCompilerV1).toBe("function");
 const text=readFileSync(new URL("../../📥️preflight.ts",import.meta.url),"utf8"),source=ts.createSourceFile("preflight.ts",text,ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="preflightExistingRepositoryCompilerV1");if(!fn)throw Error("Preflight owner missing");
 const code=ts.transpileModule(fn.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of fixture.cases){let leases=0,rechecks=0;const declaration={directory:"/repo/r",filesystemBytes:10,capacityBytes:20},ports={requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},process:{platform:"darwin"},DARWIN_RUST_COMPILER_SUBSTRATE_V1:{platform:"darwin",caseMode:"sensitive"},repositoryCompilerHostV1:()=>"/repo",resolve,callerMachineRootV1:()=>"/repo",callerMachineWorkspaceV1:()=>"/repo",repositoryStrictStorageV1:()=>declaration,repositoryCacheBudgetV1:()=>({partitions:{leases:{directory:"/repo/l"}}}),possiblyAttached:()=>true,withExistingRepositoryStrictCommandLeasesV1:async (_h:unknown,_i:unknown,_c:unknown,run:()=>Promise<unknown>)=>{leases++;return run()},withExistingRepositoryLeaseNamespaceV1:async (_h:unknown,_c:unknown,run:(p:string)=>Promise<unknown>)=>run("/repo/l"),withNativePlatformExistingImageReadV1:async (_o:unknown,run:(r:unknown)=>Promise<unknown>)=>run({root:"/repo/r/m",image:"/repo/r/fixed.dir",recheck:async()=>{rechecks++}}),join,dirname,nativeDirectoryProtocolV1:()=>({root:"m",refusals:{caseInsensitive:"case refused"}}),nativeDirectoryCaseModeV1:()=>row.mode};const run=Function(...Object.keys(ports),code+";return preflightExistingRepositoryCompilerV1;")(...Object.values(ports));let accepted=true;try{await run("/repo",{},{});}catch{accepted=false}const oracle=db.query("select ? = 'sensitive' as accepted").get(row.mode) as {accepted:number};expect(accepted).toBe(row.accepted);expect(accepted).toBe(Boolean(oracle.accepted));expect(leases).toBe(1);expect(rechecks).toBe(2)}}finally{db.close()}
});
