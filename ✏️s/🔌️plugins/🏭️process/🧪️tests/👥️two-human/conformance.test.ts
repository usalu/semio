import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./conformance.schema.json";
import fixture from "./conformance.fixture.json";
import {assembleLocalProcessConformanceV1,verifyProcessConformanceV1} from "./conformance";

const expected={nonce:fixture.nonce,worker:fixture.worker,sourceDigest:fixture.sourceDigest};
const valid=new Ajv().compile(schema);
test("bounded conformance fixture passes independent schema and exact matrix verification",()=>{
 expect(valid(fixture)).toBe(true);
 expect(verifyProcessConformanceV1(fixture,expected)).toBe(true);
});
test("rejects incomplete, repeated, malformed and misbound records",()=>{
 const cases=fixture.cases;
 const bad=[{...fixture,cases:cases.slice(1)},{...fixture,cases:[...cases.slice(0,7),cases[0]]},{...fixture,sourceDigest:"0".repeat(64)},{...fixture,worker:"other"},{...fixture,nonce:"0".repeat(32)},{...fixture,componentSha256:"x"},{...fixture,extra:true}];
 for(const row of bad)expect(verifyProcessConformanceV1(row,expected)).toBe(false);
 for(const row of [bad[0],bad[5],bad[6]])expect(valid(row)).toBe(false);
});

test("typed local assembler binds retained source and publication exactly",()=>{
 const retained={sourceDigest:fixture.sourceDigest,runId:fixture.runId,profileId:"developer",catalogProfileId:fixture.profileId};
 const pointer={sourceCutDigest:fixture.sourceDigest,profileId:fixture.profileId,generationId:fixture.generation,bundleSha256:fixture.bundleSha256};
 const publication={pointer,generation:fixture.generation,bundleSha256:fixture.bundleSha256,processComponentSha256:fixture.componentSha256};
 expect(assembleLocalProcessConformanceV1(retained,publication,fixture.cases,fixture.nonce,fixture.worker)).toEqual(fixture);
 expect(()=>assembleLocalProcessConformanceV1({...retained,sourceDigest:"0".repeat(64)},publication,fixture.cases,fixture.nonce,fixture.worker)).toThrow();
 expect(()=>assembleLocalProcessConformanceV1({...retained,catalogProfileId:"different"},publication,fixture.cases,fixture.nonce,fixture.worker)).toThrow();
 expect(()=>assembleLocalProcessConformanceV1(retained,{...publication,generation:"0".repeat(64)},fixture.cases,fixture.nonce,fixture.worker)).toThrow();
 expect(()=>assembleLocalProcessConformanceV1(retained,publication,fixture.cases.slice(0,7),fixture.nonce,fixture.worker)).toThrow();
 expect(()=>assembleLocalProcessConformanceV1(retained,publication,[{...fixture.cases[0]!,extra:true},...fixture.cases.slice(1)],fixture.nonce,fixture.worker)).toThrow();
});
