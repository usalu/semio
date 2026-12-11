/** 🧘️ A busy group server records per-path holds on every turn; they must not keep it from sharing its sealed code, real failures still do. */
import {expect,test} from "bun:test";
import {codeSharingFirstAtV1,codeSharingQuietV1} from "../../🛡️resilience/🟦️.ts";

const wall=1_000_000,quiet=600_000;

test("chronic per-path holds never block sharing, real failures younger than the quiet time do",()=>{
 const chronic=[{kind:"blocked",lastMs:wall},{kind:"blocked-publish-lag",lastMs:wall-1},{kind:"publish-held",lastMs:wall-2}];
 expect(codeSharingQuietV1([],wall,quiet)).toBe(true);
 expect(codeSharingQuietV1(chronic,wall,quiet)).toBe(true);
 for(const kind of ["error","round","refused","loop-blocked","loop-blocked-restart","stalled-restart"])expect([kind,codeSharingQuietV1([...chronic,{kind,lastMs:wall-quiet+1}],wall,quiet)]).toEqual([kind,false]);
 expect(codeSharingQuietV1([...chronic,{kind:"error",lastMs:wall-quiet}],wall,quiet)).toBe(true);
});

test("the first look at sharing comes after the publication delay but within two minutes of boot",()=>{
 expect(codeSharingFirstAtV1(1000,600_000)).toBe(121_000);
 expect(codeSharingFirstAtV1(1000,30_000)).toBe(31_000);
});
