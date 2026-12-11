import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {confirmDeleteBreakerV1,coverDeletesV1,coverRevertsV1,DELETE_BREAKER_POLICY_V1,DELETE_SHARE_RULE_V1,DELETE_TRASH_RETENTION_MILLISECONDS_V1,DELETE_VACANT_RULE_V1,deleteVacantV1,deleteConfirmPathV1,deleteFindingV1,expandDeleteItemsV1,freshDeleteBreakerV1,judgeDeletesV1,takeDeleteConfirmV1,writeDeleteConfirmV1,type DeleteBreakerPolicyV1,type DeleteIntentV1,type DeleteLatchV1,type DeleteShareRowV1,type DeleteShareRuleV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the fixture is closed against the schema",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},schema).validate(fixture)).toEqual([]);
});

test("every case of the shared fixture gives the verdicts and states of Rust",()=>{
 for(const row of fixture.cases){
  const state=freshDeleteBreakerV1();
  row.steps.forEach((step,index)=>{
   if(step.op==="confirm")confirmDeleteBreakerV1(state,(step as {count:number}).count);
   else expect(judgeDeletesV1(row.policy as DeleteBreakerPolicyV1,state,expandDeleteItemsV1(step.items!)),`${row.name} step ${index}`).toEqual(step.verdict as never);
   expect(state,`${row.name} step ${index} state`).toEqual(step.state as never);
  });
 }
});

test("the findings are the bilingual sentences of the fixture",()=>{
 for(const row of fixture.findings)expect(deleteFindingV1(row.kind as never,row.origin,row.latch as DeleteLatchV1,row.latch.count,DELETE_BREAKER_POLICY_V1),row.name).toEqual(row.finding as never);
});

test("the policy of the schema declares the eight root manifests of the repository",()=>{
 expect([...DELETE_BREAKER_POLICY_V1.rootManifests].sort()).toEqual(["AGENTS.md","CLAUDE.md","Cargo.toml","bun.lock","nx.json","package.json","rust-toolchain.toml","tsconfig.json"].sort());
 expect(DELETE_BREAKER_POLICY_V1.maximumDeletes).toBeGreaterThan(0);
});

test("the answer of the operator is written atomically, taken once and a foreign or damaged one is left alone",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"delete-breaker-"));scratch.push(directory);
 const answer={version:1 as const,wallMs:1,scope:"origin" as const,origin:"g1-m06",decision:"confirm" as const,count:7};
 await writeDeleteConfirmV1(directory,answer);
 expect(await takeDeleteConfirmV1(directory,confirm=>confirm.scope==="publish")).toBeUndefined();
 expect(await takeDeleteConfirmV1(directory,confirm=>confirm.origin==="g1-m06")).toEqual(answer);
 expect(await takeDeleteConfirmV1(directory,()=>true)).toBeUndefined();
 writeFileSync(deleteConfirmPathV1(directory),"{");
 expect(await takeDeleteConfirmV1(directory,()=>true)).toBeUndefined();
 await expect(writeDeleteConfirmV1(directory,{...answer,count:-1})).rejects.toThrow();
});

test("every share case of the shared fixture trips or passes as in Rust, the window counting the admitted deletes",()=>{
 for(const row of fixture.shareCases){
  const state=freshDeleteBreakerV1(),rows:DeleteShareRowV1[]=[];
  row.steps.forEach((step,index)=>{
   const tracked=step.tracked as Record<string,number>,verdict=judgeDeletesV1(row.policy as DeleteBreakerPolicyV1,state,step.paths.map(path=>({ms:step.ms,path})),{rule:row.share as DeleteShareRuleV1,rows,tracked:prefix=>tracked[prefix]??0});
   expect(verdict,`${row.name} step ${index}`).toEqual(step.verdict as never);
  });
 }
});

test("every intent case of the shared fixture covers what its prefix, origin, expiry and budget allow",()=>{
 for(const row of fixture.intentCases){
  const used=new Map<string,number>(),cover=((row as {cover?:string}).cover==="revert"?coverRevertsV1:coverDeletesV1)(row.intents as DeleteIntentV1[],row.origin,row.nowMs,row.paths,used);
  expect<unknown>(cover,row.name).toEqual({covered:row.covered,uncovered:row.uncovered,remaining:row.remaining});
 }
});

test("every vacant case of the shared fixture names the unmounted volume and the wiped directory a local fault",()=>{
 for(const row of fixture.vacantCases)expect(deleteVacantV1({rootPresent:row.rootPresent,rootEmpty:(row as {rootEmpty?:boolean}).rootEmpty===true,tracked:row.tracked,deleting:row.deleting}),row.name).toBe(row.vacant);
});

test("the declared thresholds leave a refactor with a declared intent alone: a thousand file rename is admitted by its intent where the rate rule alone would pause it",()=>{
 const paths=Array.from({length:DELETE_BREAKER_POLICY_V1.maximumDeletes+500},(_,index)=>`framework/old/${index}.ts`),intent:DeleteIntentV1={version:1,id:"intent-rename1",origin:"m1",prefix:"framework/old",maximum:paths.length,wallMs:0,untilMs:10**12,reason:"rename",agent:"lane"};
 const state=freshDeleteBreakerV1(),rows:DeleteShareRowV1[]=[];
 expect(judgeDeletesV1(DELETE_BREAKER_POLICY_V1,state,paths.map(path=>({ms:1,path})),{rule:DELETE_SHARE_RULE_V1,rows,tracked:()=>paths.length}).admit).toBe(false);
 const covered=coverDeletesV1([intent],"m1",1,paths,new Map());
 expect(covered.uncovered).toEqual([]);
 expect(DELETE_VACANT_RULE_V1.minimumTracked).toBeGreaterThan(0);
 expect(DELETE_TRASH_RETENTION_MILLISECONDS_V1).toBe(24*60*60*1000);
});
