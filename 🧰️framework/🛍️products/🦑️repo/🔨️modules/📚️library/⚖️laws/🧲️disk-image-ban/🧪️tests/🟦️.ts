import {describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {DISK_IMAGE_BAN_RULES_V1,diskImageFindingTextV1,diskImageFindingsV1,scanDiskImageBanV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),framework=resolve(here,"../../../../../../..");

describe("disk image ban law",()=>{
 test("keeps its fixture valid against the schema with a third-party validator",()=>{
  const ajv=new (Ajv as any)({strict:false,allErrors:true});
  ajv.addSchema(schema,"law");
  expect(ajv.validate({$ref:"law#/definitions/Fixture"},fixture),JSON.stringify(ajv.errors)).toBe(true);
 });

 test("finds the same banned mentions as the language-agnostic expectation and the independent oracle",()=>{
  const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py"),join(here,"..","🧬️schema","🔣️.json"),join(here,"🧫️fixtures","🔣️.json")],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  const oracle=JSON.parse(run.stdout) as unknown[];
  fixture.cases.forEach((entry,index)=>{
   const rows=diskImageFindingsV1(entry.path,entry.text).map(row=>[row.line,row.id]);
   expect(rows,entry.name).toEqual(entry.expect);
   expect(oracle[index],entry.name).toEqual(entry.expect);
  });
 });

 test("says every finding in both languages",()=>{
  const text=diskImageFindingTextV1({path:"a",line:3,id:"hdiutil"});
  expect(text).toContain("a:3 names hdiutil");
  expect(text).toContain(" / ");
  expect(DISK_IMAGE_BAN_RULES_V1.denied.map(row=>row.id)).toContain("diskimagesiod");
 });

 test("no framework source spawns hdiutil or diskutil, names diskimagesiod or creates image files",()=>{
  expect(scanDiskImageBanV1(framework).map(diskImageFindingTextV1)).toEqual([]);
 });
});
