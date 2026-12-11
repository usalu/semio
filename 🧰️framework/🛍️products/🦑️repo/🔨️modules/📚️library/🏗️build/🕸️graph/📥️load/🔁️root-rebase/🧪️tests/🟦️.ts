import {expect,test} from "bun:test";
import {selectedAdmissionFactsV1} from "../../🟦️.ts";

test("a seeded owner memo holds its global rows under the root of the running load, not the root it was observed under",()=>{
  const old="/u/s/repo-6",now="/u/s/repo-7",path=JSON.stringify(["owner-registry",old,["row","a"]]),rows=[{kind:"global",path,fact:"1"},{kind:"file",path:"f",fact:"d"}];
  selectedAdmissionFactsV1.seed("scope-rebase","owner-a",{ok:1},rows,now);
  selectedAdmissionFactsV1.seed("scope-rebase","owner-b",{ok:2},rows);
  const found=Object.fromEntries(selectedAdmissionFactsV1.entries("scope-rebase").map(entry=>[entry.suffix,entry.rows]));
  expect((found["owner-a"]![0] as {path:string}).path).toBe(JSON.stringify(["owner-registry",now,["row","a"]]));
  expect(found["owner-a"]![1]).toEqual(rows[1]);
  expect((found["owner-b"]![0] as {path:string}).path).toBe(path);
});
