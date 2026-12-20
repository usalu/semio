/** 🪙️ Contract: a running Cargo grows its job tokens toward what it asked for while the cores our observed CPU use leaves free allow it, shrinks when they run out and never goes under the jobs its grant booked; the hand-computed vectors equal the Rust function.
 * @see ./🔣️.json
 * @see ./🦀️.rs
 * @see ../../📏️decision/🪙️job-tokens/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {hostJobCpuCeilingV1,hostJobTokensV1} from "../../📏️decision/🪙️job-tokens/🟦️.ts";
import fixture from "./🔣️.json";

test.each(fixture.cases)("$name",({name:_,expected,...facts})=>{expect(hostJobTokensV1(facts)).toBe(expected);});

test.each(fixture.hostCases)("$name",({logicalCores,availableCores,perCoreCeiling,busy,expectedCeiling,expectedTokens})=>{
 const db=new Database(":memory:");
 try {
  expect(db.query("select min(?1 * ?3, ?1, ?2) as ceiling").get(logicalCores,availableCores,perCoreCeiling)).toEqual({ceiling:expectedCeiling});
  const ceiling=hostJobCpuCeilingV1(logicalCores,availableCores,perCoreCeiling);
  expect(ceiling).toBe(expectedCeiling);
  expect(hostJobTokensV1({booked:1,preferred:10,current:1,busy,ceiling,cpuPerJob:1})).toBe(expectedTokens);
 } finally {db.close();}
});
