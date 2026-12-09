import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{NESTED_EXTENSION_POLICY_V1 as P,nestedExtensionPlanV1}from"../🟦️.ts";

/** 🪆️ Contract: a nested plan the command grant cannot carry is split into the free part of the grant and a shortfall the machine lends; the split is a table rule validated by an independent Python implementation.
 * @see ../🟦️.ts */
test("the split of a nested plan equals the oracle on the named and 500 seeded cases",()=>{
 const named=[{asked:6553,minimum:2048,free:0},{asked:6553,minimum:2048,free:4500},{asked:6553,minimum:6553,free:4500},{asked:2048,minimum:2048,free:768},{asked:2048,minimum:2048,free:1638},{asked:4000,minimum:1000,free:4500},{asked:500,minimum:900,free:300},{asked:0,minimum:0,free:0}];
 let seed=418;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%limit;};
 const cases=[...named,...Array.from({length:500},()=>{const asked=next(9000);return{asked,minimum:next(10000),free:next(9000)};})];
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),JSON.stringify(cases)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as ReturnType<typeof nestedExtensionPlanV1>[];
 cases.forEach((row,index)=>expect(nestedExtensionPlanV1(row),JSON.stringify(row)).toEqual(expected[index]));
 expect(nestedExtensionPlanV1({asked:2048,minimum:2048,free:768})).toEqual({kind:"extend",withinMegabytes:768,extraMegabytes:1280,extraMinimumMegabytes:1280});
 expect(nestedExtensionPlanV1({asked:2048,minimum:2048,free:1638}).extraMinimumMegabytes,"the 1638 MB command grant of the log lacks 410 MB").toBe(410);
 expect(P.waitMilliseconds,"a loaded 16 GB worker needs seconds, not 2 s, to lend the few hundred megabytes a nested plan lacks (12-07 m16: 1689 of 2048 MB refused)").toBe(30000);
});
