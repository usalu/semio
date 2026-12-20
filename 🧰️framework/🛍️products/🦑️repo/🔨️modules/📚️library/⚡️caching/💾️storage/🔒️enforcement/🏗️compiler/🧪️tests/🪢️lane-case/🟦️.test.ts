import {expect,test} from "bun:test";
import {repositoryCompilerCaseUsableV1,requireRepositoryCompilerCaseV1} from "../../🔠️case.ts";
import {readFileSync} from "node:fs";
import {join,dirname} from "node:path";
import {Database} from "bun:sqlite";
import ts from "typescript";
import rows from "./🔣️.json" with {type:"json"};

const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}}) as never;

test("a present funded lane admits a case-folding original, and non-darwin hosts never consult it",async()=>{
 await expect(requireRepositoryCompilerCaseV1("/none",control(),"linux",()=>false)).resolves.toBeUndefined();
 await expect(requireRepositoryCompilerCaseV1("/none",control(),"darwin",()=>true)).resolves.toBeUndefined();
 await expect(repositoryCompilerCaseUsableV1("/none",control(),"darwin",()=>true)).resolves.toBe(true);
});

test("preparation checks mounted case at the actual volume",async()=>{
 const source=ts.createSourceFile("case.ts",readFileSync(new URL("../../🔠️case.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requireRepositoryCompilerCaseV1");if(!fn)throw Error("Case owner required");
 const code=ts.transpileModule(fn.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){let probes=0;const signal=new AbortController().signal,ports={checkResourceLeaseControl:()=>{},repositoryCompilerLanePresentV1:()=>false,repositoryPartitionBaseDirectoryV1:()=>"/rust",nativeStorageBackendOfDirectoryV1:()=>({id:row.backend}),substrate:{definitions:{Protocol:{const:{directoryBackend:"directory-partition",mountedBackend:"mounted-image"}}}},nativeDirectoryProtocolV1:()=>({root:"m",refusals:{caseInsensitive:"case refused"}}),nativeImageMountedCaseSensitiveV1:async(path:string,actual:AbortSignal)=>{expect([path,actual]).toEqual(["/rust/m",signal]);probes++;return row.sensitive;},join,dirname,lstat:async()=>({isSymbolicLink:()=>false,isDirectory:()=>true}),realpath:async(path:string)=>path,probeNativeDirectoryCaseSensitivityV1:()=>row.sensitive};const run=Function(...Object.keys(ports),code+";return requireRepositoryCompilerCaseV1;")(...Object.values(ports));let accepted=true;try{await run("/workspace",{signal},"darwin",()=>false)}catch{accepted=false}const oracle=db.query("select ?1 in ('directory-partition','mounted-image') and ?2=1 as accepted").get(row.backend,Number(row.sensitive)) as {accepted:number};expect(accepted,row.id).toBe(Boolean(oracle.accepted));expect(probes,row.id).toBe(Number(row.backend==="mounted-image"));}}finally{db.close();}
});
