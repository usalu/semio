import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import record from "./projection.json";
import schema from "../🧬️schema/coverage.json";
import vectors from "./coverage.json";
import {uncoveredChangePathV1,validProjectionFenceV1} from "../coverage.ts";

test("coverage and publish fences follow the shared neutral cases",()=>{
 const ajv=new Ajv({strict:false}),coverage=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/CoverageCase"}),seal=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/FenceCase"});
 for(const row of vectors.coverage){
  expect(coverage(row),row.name).toBe(true);
  expect(uncoveredChangePathV1(row.watch,row.scopes,row.opaque,row.insensitive)??null,row.name).toBe(row.refused);
 }
 for(const row of vectors.seals){
  expect(seal(row)).toBe(true);
  expect(validProjectionFenceV1(row.identityBefore,row.identityAfter,row.before,row.after,row.touched)).toBe(row.sealed);
 }
});

test("the neutral persistent record preserves its UTF-8 content digest",()=>{
 const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/ProjectionRecord"});
 expect(valid(record)).toBe(true);
 expect(createHash("sha256").update(record.payload).digest("hex")).toBe(record.digest);
 expect(JSON.parse(record.payload)).toEqual([{path:"src/Grüße.rs"}]);
 expect(valid({...record,cursor:{...record.cursor,seq:9007199254740992}})).toBe(false);
});

test("the independent python model reaches the same verdicts as the shared vectors",()=>{
 const python=(()=>{try{return spawnSync("python3",["-I","-c","print(1)"]).status===0?"python3":"python";}catch{return"python";}})();
 const run=spawnSync(python,["-I",join(dirname(fileURLToPath(import.meta.url)),"🐍️.py"),"coverage",join(dirname(fileURLToPath(import.meta.url)),"coverage.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout);
 expect(model.coverage).toEqual(vectors.coverage.map(row=>row.refused));
 expect(model.seals).toEqual(vectors.seals.map(row=>row.sealed));
});
