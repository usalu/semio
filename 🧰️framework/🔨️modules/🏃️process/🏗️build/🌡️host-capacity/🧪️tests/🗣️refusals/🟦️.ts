/** 🗣️ A starved request is refused with its reason and a reshaped one says so, each in English and German: the texts both languages fill from the one catalogue.
 * @see ../../📏️decision/🟦️.ts */
import {expect,test} from "bun:test";
import {formatHostCapacityErrorV1,formatHostCapacityV1} from "../../📏️decision/🟦️.ts";
import cases from "./🔣️.json";

test("the starved refusal and the reshaping line fill every placeholder in both languages",()=>{
 const values={operation:"run-direct",minimum:cases.least,total:cases.host.totalMegabytes,floor:cases.full.floorMegabytes,spare:cases.full.headroomMegabytes,seconds:cases.waitedMilliseconds/1000,holders:"a:build"};
 const {operation,seconds,available,asked,floor}=cases.reshaped;
 for(const language of ["en","de"] as const){
  for(const name of ["memoryStarved","memoryWaitedOut"] as const)expect(formatHostCapacityErrorV1(language,name,values)).not.toMatch(/\{|^starved$/u);
  expect(formatHostCapacityV1(language,"unsatisfiable",{operation,seconds,reserved:available,asked,available,floor})).not.toContain("{");
 }
});
