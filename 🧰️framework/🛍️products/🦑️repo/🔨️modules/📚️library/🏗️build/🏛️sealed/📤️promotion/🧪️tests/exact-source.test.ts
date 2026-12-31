import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {rmSync} from "node:fs";
import {readSealedPointerV1,readSealedReceiptV1,sealedAdoptionEnvironmentV1,sealedEntryOfV1,sealedExactSourceV1,sealedReceiptOfV1} from "../../🟦️.ts";
import {startImplementationV1} from "../../🚦️trampoline/🟦️.ts";
import {resolveSealedImplementationV1,type SealedCandidateV1} from "../🟦️.ts";
import {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1} from "../../🧪️tests/🧫️fixtures/🟦️.ts";
import rows from "./exact-source.json";

test.each(rows)("$name",async row=>{
 const root=makeFixtureWorkspaceV1(),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),policy=testPolicyV1;
 try{
  const ordinary=await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy});
  expect(readSealedReceiptV1(entry,ordinary.pointer.digest)?.exactSource).toBeUndefined();
  const ordinaryReuse=await resolveSealedImplementationV1(root,entry,{capture:()=>{throw Error("ordinary already has a fresh pointer");},policy});
  expect(ordinaryReuse.status).toBe("fresh");
  const witnessless=readSealedReceiptV1(entry,ordinary.pointer.digest)!;
  expect(sealedExactSourceV1(root,witnessless,policy,{})).toBe(false);
  expect(sealedReceiptOfV1({...witnessless,exactSource:true,tree:null})).toBeUndefined();
  expect(sealedReceiptOfV1({...witnessless,exactSource:false})).toBeUndefined();

  if(row.stage||row.mode!=="unchanged")setFixtureTreeV1(root,row.mode==="invalid"?"S":"B");
  let reads=0,loads=0;
  const capture=async (signal:AbortSignal,proven?:unknown):Promise<SealedCandidateV1>=>{
   expect(proven).toBeUndefined();
   reads++;
   const original=await fixtureCaptureV1(root)(signal);
   if(row.mode==="held")return {...original,held:[{path:"tool/helper.ts",bytes:()=>Buffer.alloc(0)}]};
   if(row.mode==="hole")return {...original,holes:[{path:"tool/helper.ts",importer:"tool/entry.ts",reason:"proven-bytes-for-absent-file"}]};
   return original;
  };
  const exact=await resolveSealedImplementationV1(root,entry,{capture,loader:fixtureLoaderV1,policy,current:true,stage:row.stage,
   load:async()=>{loads++;if(row.mode==="moves-in-load")setFixtureTreeV1(root,"C");return {ok:true,milliseconds:1};}});
  using db=new Database(":memory:");
  const oracle=db.query("select case when ?1 in ('held','hole','invalid','moves-in-load') then 'blocked' when ?2 then 'staged' else 'refreshed' end as status, case when ?1 = 'unchanged' then 0 when ?1 in ('held','hole','invalid') then 0 else 1 end as loads")
   .get(row.mode,+row.stage) as {status:string;loads:number};
  expect<string>(exact.status).toBe(oracle.status);
  expect(loads).toBe(oracle.loads);
  expect(reads).toBe(1);
  expect(readSealedPointerV1(entry)?.digest).toBe(ordinary.pointer.digest);
  expect(readSealedReceiptV1(entry,exact.pointer.digest)?.exactSource===true).toBe(exact.status==="staged"||exact.status==="refreshed");
  if(exact.status==="refreshed"){
   const again=await resolveSealedImplementationV1(root,entry,{capture:()=>{throw Error("witnessed live pointer reused");},policy,current:true});
   expect(again.status).toBe("fresh");
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an unqualified peer result refuses live execution and preserves explicit Green adoption",async()=>{
 const root=makeFixtureWorkspaceV1(),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),prior=process.exitCode;
 try{
  const ordinary=await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1});
  expect(sealedAdoptionEnvironmentV1(["run","repo-mcp:install"],{SEMIO_REPO_INSTALL_SOURCE:"heal"},testPolicyV1)).toEqual(
   sealedAdoptionEnvironmentV1(["run","repo-mcp:install"],{SEMIO_REPO_INSTALL_SOURCE:"green"},testPolicyV1));
  for(const [source,code] of [["live",75],["green",0]] as const){
   let attempts=0;
   await startImplementationV1(root,["run","repo-mcp:install"],{SEMIO_REPO_SEAL:"sealed",SEMIO_REPO_INSTALL_SOURCE:source,SEMIO_LANGUAGE:"en"},{
    entry:fixtureEntryV1,policy:testPolicyV1,promotionCapacity:(environment,_write,signal,work)=>work(environment,signal??new AbortController().signal),
    promote:async()=>{attempts++;return {status:"promoted",pointer:ordinary.pointer};},
   });
   expect(attempts).toBe(1);
   expect(process.exitCode).toBe(code);
  }
  expect(readSealedReceiptV1(entry,ordinary.pointer.digest)?.exactSource).toBeUndefined();
 }finally{process.exitCode=prior??0;rmSync(root,{recursive:true,force:true});}
});
