import{test,expect}from"bun:test";
import{nativeImageFreshSpaceV1}from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{recoverBuildGraphImageHeadroomHeldV1}from"../../../🟦️.ts";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import cases from"./🔣️.json" with{type:"json"};
import caseSchema from"./🧬️schema/🔣️.json" with{type:"json"};
import{join}from"node:path";
import{writeFileSync,utimesSync,existsSync,mkdirSync}from"node:fs";
import{withRepositoryBuildGraphFixtureV1}from"../../../../../../../../../🏗️build/📥️inputs/💾️storage/🟨️.mjs";
import{stretchedBudgetMillisecondsV1}from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{privateRepositoryWorkspaceV1,withQuietPrivateRepositoryBuildTestInvocationV1}from"../../../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import{captureBuildGraphClosureProofV1,retireBuildGraphClosureProofV1,ClosureProofBudgetExceededV1,closureBudgetProgressV1}from"../../🟦️.ts";
import schema from"../../🧬️schema/🔣️.json" with{type:"json"};
const repository=await privateRepositoryWorkspaceV1();

test("closure proof budget settles completed orphan work before stopping",()=>withQuietPrivateRepositoryBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"test:closure-budget",stretchedBudgetMillisecondsV1(110000));
 await withRepositoryBuildGraphFixtureV1(repository.root,original,control,async fixture=>{
  const source=join(fixture.root,"build-input-closures"),names=Array.from({length:100},(_,i)=>join(source,"~00000000-0000-0000-0000-"+String(i).padStart(12,"0")));
  await fixture.withWriter(async()=>{mkdirSync(source,{recursive:true});for(const path of names){writeFileSync(path,"owned");utimesSync(path,new Date(1000),new Date(1000));}});
  await fixture.withMaintenance(async(image,custody)=>{const proof=await captureBuildGraphClosureProofV1(image,custody),policy=schema.definitions.Protocol.const,limit=policy.maximumReadOperations;policy.maximumReadOperations=2000;try{const result=await retireBuildGraphClosureProofV1(image,custody,proof,{minimumAvailableBytes:1});expect(result.retiredFiles).toBeGreaterThan(0);expect(result.retiredFiles).toBeLessThan(names.length);expect(names.filter(path=>!existsSync(path))).toHaveLength(result.retiredFiles);await expect(retireBuildGraphClosureProofV1(image,custody,proof,{minimumAvailableBytes:1})).rejects.toThrow("Original closure image proof required");}finally{policy.maximumReadOperations=limit;}});
 });
}),stretchedBudgetMillisecondsV1(120000));

test("only a budget stop returns settled work according to the independent decision table",()=>{const db=new Database(":memory:");try{expect(new Ajv({strict:true}).validate(caseSchema,cases)).toBe(true);for(const row of cases){const expected=db.query<{partial:number},[string]>("select json_extract(?1, '$.kind')='budget' partial").get(JSON.stringify(row))!,error=row.kind==="budget"?new ClosureProofBudgetExceededV1():Error(row.kind),result=closureBudgetProgressV1(error,row.bytes,row.files);expect(Boolean(result)).toBe(Boolean(expected.partial));expect(Boolean(expected.partial)).toBe(row.partial);if(result)expect(result).toEqual({retiredBytes:row.bytes,retiredFiles:row.files});}}finally{db.close();}});


test("bounded orphan retirement allows the next headroom phase",()=>withQuietPrivateRepositoryBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"test:closure-budget-next",stretchedBudgetMillisecondsV1(110000));
 await withRepositoryBuildGraphFixtureV1(repository.root,original,control,async fixture=>{
  const source=join(fixture.root,"build-input-closures");await fixture.withWriter(async()=>{mkdirSync(source,{recursive:true});for(let i=0;i<100;i++){const path=join(source,"~00000000-0000-0000-0000-"+String(i).padStart(12,"0"));writeFileSync(path,"owned");utimesSync(path,new Date(1000),new Date(1000));}});
  await fixture.withMaintenance(async(image,custody)=>{const space=await nativeImageFreshSpaceV1(image.root,image.filesystemBytes,control.signal),policy=schema.definitions.Protocol.const,limit=policy.maximumReadOperations;let calls=0;policy.maximumReadOperations=2000;try{await expect(recoverBuildGraphImageHeadroomHeldV1(image,custody,{minimumAvailableBytes:space.bavail*space.bsize+1048576,wait:false},async()=>{calls++;return{retiredBytes:0,retiredFiles:0};})).rejects.toThrow();expect(calls).toBeGreaterThan(0);}finally{policy.maximumReadOperations=limit;}});
 });
}),stretchedBudgetMillisecondsV1(120000));
