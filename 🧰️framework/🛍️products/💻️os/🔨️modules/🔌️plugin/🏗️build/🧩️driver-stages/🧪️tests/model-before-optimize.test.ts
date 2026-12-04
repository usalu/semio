import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {componentStagePlanV1} from "../📋️contract/🟦️.ts";
import fixture from "./🔣️model-before-optimize.json" with {type:"json"};

test("each browser optimization waits for its own model",()=>{
 const rows=componentStagePlanV1({version:1,facet:"browser"},true),db=new Database(":memory:");
 try{db.exec("CREATE TABLE edge(stage TEXT, prerequisite TEXT)");for(const row of rows)for(const after of row.after)db.query("INSERT INTO edge VALUES(?,?)").run(row.name,after);
  for(const [stage,expected] of [["optimize",fixture.optimizeAfter],["model",fixture.modelAfter]] as const){const oracle=db.query("SELECT prerequisite FROM edge WHERE stage=? ORDER BY rowid").all(stage) as {prerequisite:string}[];expect(oracle.map(row=>row.prerequisite)).toEqual(expected);}
  const modelOnly=componentStagePlanV1({version:1,facet:"model"},true);expect(modelOnly.some(row=>row.name==="optimize")).toBe(false);
 }finally{db.close();}
});

test("model retains its global provenance seal and dependencies are guest scoped",()=>{
 const driver=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
 expect(driver).toContain("[...row.after,`provenance:${component.pass.id}`,RELEASE_PROVENANCE_COMPLETION_V1]");
 const rows=componentStagePlanV1({version:1,facet:"browser"},true),db=new Database(":memory:");
 try{db.exec("CREATE TABLE edge(guest TEXT,stage TEXT,prerequisite TEXT)");for(const guest of ["a","b"])for(const row of rows)for(const after of row.after)db.query("INSERT INTO edge VALUES(?,?,?)").run(guest,row.name,after);
  const blocked=db.query("SELECT guest FROM edge WHERE stage='optimize' AND prerequisite='model' AND guest NOT IN (SELECT value FROM json_each(?)) ORDER BY guest").all(JSON.stringify(["a"])) as {guest:string}[];
  expect(blocked).toEqual([{guest:"b"}]);
 }finally{db.close();}
});
