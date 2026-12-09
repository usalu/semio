import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {HELP_OPERATION_FIELDS_V1,HELP_RUNTIME_FILE_V1,HELP_RUNTIME_SOURCE_V1,helpRuntimeTextV1} from "../../📖️help/🗜️runtime/🟦️.ts";

test("the checked-in help catalogue is exactly what the generator writes",()=>{
 expect(readFileSync(HELP_RUNTIME_FILE_V1,"utf8")).toBe(helpRuntimeTextV1());
});

test("every kept field equals the authored one and nothing else of an operation survives",()=>{
 const authored=JSON.parse(readFileSync(HELP_RUNTIME_SOURCE_V1,"utf8")),help=JSON.parse(readFileSync(HELP_RUNTIME_FILE_V1,"utf8"));
 expect({...help,operations:undefined}).toEqual({...authored,operations:undefined});
 expect(help.operations.length).toBe(authored.operations.length);
 help.operations.forEach((operation:Record<string,unknown>,index:number)=>{
  expect(Object.keys(operation).every(key=>(HELP_OPERATION_FIELDS_V1 as readonly string[]).includes(key))).toBe(true);
  for(const key of Object.keys(operation))expect(operation[key]).toEqual(authored.operations[index][key]);
  for(const key of HELP_OPERATION_FIELDS_V1)if(key in authored.operations[index])expect(key in operation).toBe(true);
 });
});
