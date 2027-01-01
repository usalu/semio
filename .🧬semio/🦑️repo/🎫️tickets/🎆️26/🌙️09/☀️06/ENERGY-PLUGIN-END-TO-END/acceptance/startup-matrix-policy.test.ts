import {expect, test} from "bun:test";
import Ajv from "ajv";
import {inflateRawSync} from "node:zlib";
import cases from "./startup-matrix-policy.json";
import {missingBrowserExecutable, startupMode, workerSupportsStartup} from "./startup-matrix-policy.ts";

const schema = {type:"object",required:["startup","launch","worker","deflate"],additionalProperties:false,properties:{startup:{type:"array",minItems:4,items:{type:"object",required:["explicit","capabilities","expected"],properties:{explicit:{type:"boolean"},capabilities:{type:"object",additionalProperties:{type:"boolean"}},expected:{enum:["mount","unsupported"]}}}},launch:{type:"array",minItems:4,items:{type:"object",required:["explicit","message","skip"],properties:{explicit:{type:"boolean"},message:{type:"string"},skip:{type:"boolean"}}}},worker:{type:"array",minItems:4,items:{type:"object",required:["suspending","promising","deflate","expected"],properties:{suspending:{type:"boolean"},promising:{type:"boolean"},deflate:{type:"boolean"},expected:{type:"boolean"}}}},deflate:{type:"object",required:["compressed","expected"],properties:{compressed:{type:"array",minItems:1,items:{type:"integer",minimum:0,maximum:255}},expected:{type:"array",minItems:1,items:{type:"integer",minimum:0,maximum:255}}}}}};

test("explicit engines mount, discovery skips only missing executable, worker requires JSPI and native Deflate",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 expect([...inflateRawSync(Uint8Array.from(cases.deflate.compressed))]).toEqual(cases.deflate.expected);
 for(const row of cases.startup) expect(startupMode(row.explicit,row.capabilities)).toBe(row.expected);
 for(const row of cases.launch) expect(!row.explicit&&missingBrowserExecutable(new Error(row.message))).toBe(row.skip);
 for(const row of cases.worker) expect(workerSupportsStartup(row)).toBe(row.expected);
 expect(workerSupportsStartup(null)).toBe(false);
 expect(workerSupportsStartup({suspending:true,promising:"true"})).toBe(false);
});
