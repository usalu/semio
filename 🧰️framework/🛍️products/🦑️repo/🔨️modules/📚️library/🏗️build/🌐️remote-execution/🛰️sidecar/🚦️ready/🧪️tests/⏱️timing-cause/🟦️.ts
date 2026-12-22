/** ⏱️ Contract: a timed stage run of `ready-timings.json` may carry its cause, and that cause is exactly `Cause` of `🔬️stage-cause`: the readiness schema repeats it (its subset validator resolves references only inside one document), and every cause of the stage-cause vectors is a valid `cause` of a run for the first-party validator and for Ajv alike.
 * @see ../../🧬️schema/🔣️.json `StageCause` `Timings` @see ../../🔬️stage-cause/🧬️schema/🔣️.json `Cause` */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import ready from "../../🧬️schema/🔣️.json" with {type:"json"};
import stage from "../../🔬️stage-cause/🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../../🔬️stage-cause/🧪️vectors.json" with {type:"json"};
import {readyStageCauseV1,type ReadyStageCauseInputV1} from "../../🔬️stage-cause/🟦️.ts";

type Node=unknown;
const resolved=(node:Node,definitions:Readonly<Record<string,Node>>):Node=>{
 if(Array.isArray(node))return node.map(item=>resolved(item,definitions));
 if(typeof node!=="object"||node===null)return node;
 const {description:_description,...rest}=node as Record<string,Node>;
 if(typeof rest.$ref==="string")return resolved(definitions[rest.$ref.replace("#/definitions/","")],definitions);
 return Object.fromEntries(Object.entries(rest).map(([key,value])=>[key,resolved(value,definitions)]));
};

test("the cause of a timed run is the stage cause, field for field",()=>{
 expect(resolved(ready.definitions.StageCause,ready.definitions)).toEqual(resolved(stage.definitions.Cause,stage.definitions));
});

test("every cause of the stage-cause vectors is a valid cause of a timed run, for the first-party validator and for Ajv",()=>{
 const ajv=new Ajv({strict:false}).compile({definitions:ready.definitions,$ref:"#/definitions/Timings"});
 for(const row of vectors.causes){
  const cause=readyStageCauseV1(row.input as ReadyStageCauseInputV1);
  const timings={version:1,origin:"g1-m16",updatedMs:2000,runs:[{stage:"repo-mcp",startedMs:1000,endedMs:2000,seconds:1,exit:cause.exitCode,outcome:"stage-failed",peakMegabytes:null,attempts:1,digest:null,cause}]};
  expect(validateJsonSchemaSubset(ready.definitions.Timings,timings,ready),row.name).toEqual([]);
  expect(ajv(timings),row.name).toBe(true);
 }
 const wrong={version:1,origin:"g1-m16",updatedMs:2000,runs:[{stage:"repo-mcp",startedMs:1000,endedMs:2000,seconds:1,exit:1,outcome:"stage-failed",peakMegabytes:null,attempts:1,digest:null,cause:{kind:"crash"}}]};
 expect(validateJsonSchemaSubset(ready.definitions.Timings,wrong,ready).length).toBeGreaterThan(0);
 expect(ajv(wrong)).toBe(false);
});
