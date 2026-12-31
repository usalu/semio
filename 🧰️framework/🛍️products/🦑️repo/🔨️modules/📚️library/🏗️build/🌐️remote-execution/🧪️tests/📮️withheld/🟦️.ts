import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {remoteExecutionNeedReportV1,remoteExecutionNeedWithheldV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {remoteExecutionOptionalFieldsV1} from "../../🌡️load/📣️refusal/🟦️.ts";
import schema from "../../../🏃️execution/🧬️schema/🌐️remote-execution.json";
import sent from "../🏷️refusal-cause/🔣️.json";
import fixture from "./🔣️.json";

const oracle=()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","..","..","🏃️execution","🧬️schema","🌐️remote-execution.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {withheld:string[][];before:boolean[]};
};

test("the report names what keeps a machine from a gate job and admits exactly when nothing does",()=>{
 const want=oracle().withheld;
 fixture.withheld.forEach((row,index)=>{
  const got=remoteExecutionNeedWithheldV1(row.facts);
  expect(got).toEqual(row.expected as never);expect(want[index]).toEqual(row.expected);
  const need=remoteExecutionNeedReportV1({withheld:got,floorMegabytes:2457,host:{availableMegabytes:6000,swapOutMegabytesPerSecond:0},warden:null,nowMs:0,staleMilliseconds:1,ledger:{roomMegabytes:0,limit:"memory"}});
  expect(need.admits).toBe(row.expected.length===0);expect(need.withheld).toEqual(row.expected.length===0?undefined:got);
  expect(remoteExecutionOptionalFieldsV1({need})).toEqual(row.expected.length===0?["need.ledger"]:["need.ledger","need.withheld"]);
 });
});

test("a scheduler with the report schema as it was before refuses a report that carries the causes",()=>{
 const before=structuredClone(schema) as unknown as {definitions:{NeedReport:{properties:Record<string,unknown>}}};
 delete before.definitions.NeedReport.properties.withheld;
 const want=oracle().before;
 fixture.before.forEach((row,index)=>{
  const report={...sent.report,need:{...sent.report.need,...row.withheld===null?{}:{withheld:row.withheld}}};
  expect(validateJsonSchemaSubset({$ref:"#/definitions/LoadReport"},report,before as never).length===0).toBe(row.expected);
  expect(want[index]).toBe(row.expected);
 });
});
