import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {dirname} from "node:path";
import {readFileSync} from "node:fs";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./compiler-case.json" with {type:"json"};

for(const row of cases)test(row.name,async()=>{
 const database=new Database(":memory:"),probes:string[]=[],mountedProbes:string[]=[];
 try{
  const {requireRepositoryCompilerCaseV1,repositoryCompilerCaseUsableV1}=await loadProductFunctionsV1(new URL("../../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🔠️case.ts",import.meta.url),["requireRepositoryCompilerCaseV1","repositoryCompilerCaseUsableV1"],{
   checkResourceLeaseControl:()=>{},repositoryCompilerLanePresentV1:()=>false,nativeStorageBackendOfDirectoryV1:()=>({id:row.backend}),substrate:{definitions:{Protocol:{const:{directoryBackend:"directory-partition",mountedBackend:"mounted-image"}}}},repositoryPartitionBaseDirectoryV1:(_:string,id:string)=>{expect(id).toBe("rust");return "/state/rust";},dirname,
   lstat:async(path:string)=>{if(path!==row.existing)throw Object.assign(Error("missing"),{code:"ENOENT"});return{isDirectory:()=>true,isSymbolicLink:()=>false};},
   realpath:async(path:string)=>path,probeNativeDirectoryCaseSensitivityV1:(path:string)=>{probes.push(path);return row.sensitive;},nativeDirectoryProtocolV1:()=>({root:"mounted",refusals:{caseInsensitive:"Case-sensitive host filesystem required"}}),nativeImageMountedCaseSensitiveV1:async(path:string)=>{mountedProbes.push(path);return row.sensitive;},
  });
  const oracle=database.query("select case when ?1 <> 'darwin' or (?3 in ('directory-partition','mounted-image') and ?2) then 1 else 0 end accepted").get(row.platform,Number(row.sensitive),row.backend) as {accepted:number};
  expect(await repositoryCompilerCaseUsableV1("/repo",{},row.platform),"usable").toBe(row.accepted);probes.length=0;mountedProbes.length=0;
  let accepted=true;try{await requireRepositoryCompilerCaseV1("/repo",{},row.platform);}catch(error){accepted=false;expect(String(error)).toContain("Case-sensitive host filesystem required");}
  expect(accepted).toBe(Boolean(oracle.accepted));expect(accepted).toBe(row.accepted);expect(probes).toEqual(row.platform==="darwin"&&row.backend==="directory-partition"?[row.existing]:[]);expect(mountedProbes).toEqual(row.platform==="darwin"&&row.backend==="mounted-image"?["/state/rust/mounted"]:[]);
 }finally{database.close();}
});

test("preparation checks before capture and release checks after adoption",()=>{
 const preparation=readFileSync(new URL("../../../../../📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts",import.meta.url),"utf8"),start=preparation.indexOf("export async function withRepositoryCargoPreparationV1"),body=preparation.slice(start);
 expect(body.indexOf("requireRepositoryCompilerCaseV1")).toBeLessThan(body.indexOf("withRepositoryCompilerRuntimeEntriesV1"));
 const release=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),build=release.slice(release.indexOf("export async function buildFrozenRepoReleaseV1"));
 expect(build.indexOf("requireRepositoryCompilerCaseV1")).toBeLessThan(build.indexOf("prepareFrozenRepoReleaseCutV1"));
});

test("the release decides the native fallback before any admitted work",()=>{
 const release=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),body=release.slice(release.indexOf("async function produceReleaseWithFallbackV1"));
 expect(body.indexOf("compilerPartitionUsableV1(options)")).toBeGreaterThan(-1);
 expect(body.indexOf("compilerPartitionUsableV1(options)")).toBeLessThan(body.indexOf("try{"));
 expect(body.slice(0,body.indexOf("try{"))).toContain("prepareFrozenRepoReleaseCutV1(options,prior,true),prior,true");
});
