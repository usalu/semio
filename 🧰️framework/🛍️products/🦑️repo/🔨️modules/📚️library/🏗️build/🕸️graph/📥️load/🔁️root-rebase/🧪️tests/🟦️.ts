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

test("a seeded owner memo reads the rows of other snapshot lanes under the lane of the running load and leaves its own rows",()=>{
  const lane="/u/s/repo",other="/u/s/repo-3",rows=[{kind:"lstat",path:other,fact:"directory"},{kind:"file",path:other+"/a.ts",fact:"d"},{kind:"file",path:lane+"/b.ts",fact:"e"}];
  selectedAdmissionFactsV1.seed("scope-lanes","owner-a",{ok:1},rows,lane,[other]);
  selectedAdmissionFactsV1.seed("scope-lanes","owner-b",{ok:2},rows,lane);
  const found=Object.fromEntries(selectedAdmissionFactsV1.entries("scope-lanes").map(entry=>[entry.suffix,entry.rows.map(row=>(row as {path:string}).path)]));
  expect(found["owner-a"]).toEqual([lane,lane+"/a.ts",lane+"/b.ts"]);
  expect(found["owner-b"]).toEqual([other,other+"/a.ts",lane+"/b.ts"]);
});

 test("memo seed restores the declared owner script in its selected lane",()=>{
 const old="/u/s/repo",now="/u/s/repo-2",script=old+"/x/📜️script.ts",facts={project:{name:"owner",targets:{support:{options:{command:'repo "🏃️process/🧭️routing/📥️owner-command/📜️script.ts" owner-command --cwd "x" -- repo "'+script+'" support'}}}},files:[],dependencies:[]};
 selectedAdmissionFactsV1.seed("scope-script","owner",facts,[],now,[old]);
 const entry=selectedAdmissionFactsV1.entries("scope-script")[0]!;
 expect(JSON.stringify(entry.facts)).toContain(now+"/x/📜️script.ts");
 });
