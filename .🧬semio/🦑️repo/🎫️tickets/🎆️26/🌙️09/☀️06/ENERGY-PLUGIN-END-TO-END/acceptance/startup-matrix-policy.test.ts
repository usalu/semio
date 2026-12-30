import {expect, test} from "bun:test";
import Ajv from "ajv";
import cases from "./startup-matrix-policy.json";
import {missingBrowserExecutable, startupMode, workerSupportsJspi} from "./startup-matrix-policy.ts";

const schema = {type:"object",required:["startup","launch","worker"],additionalProperties:false,properties:{startup:{type:"array",minItems:4,items:{type:"object",required:["explicit","capabilities","expected"],properties:{explicit:{type:"boolean"},capabilities:{type:"object",additionalProperties:{type:"boolean"}},expected:{enum:["mount","unsupported"]}}}},launch:{type:"array",minItems:4,items:{type:"object",required:["explicit","message","skip"],properties:{explicit:{type:"boolean"},message:{type:"string"},skip:{type:"boolean"}}}},worker:{type:"array",minItems:4,items:{type:"object",required:["suspending","promising","expected"],properties:{suspending:{type:"boolean"},promising:{type:"boolean"},expected:{type:"boolean"}}}}}};

test("explicit engines mount, discovery skips only missing executable, worker requires both JSPI functions",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of cases.startup) expect(startupMode(row.explicit,row.capabilities)).toBe(row.expected);
 for(const row of cases.launch) expect(!row.explicit&&missingBrowserExecutable(new Error(row.message))).toBe(row.skip);
 for(const row of cases.worker) expect(workerSupportsJspi(row)).toBe(row.expected);
 expect(workerSupportsJspi(null)).toBe(false);
 expect(workerSupportsJspi({suspending:true,promising:"true"})).toBe(false);
});
