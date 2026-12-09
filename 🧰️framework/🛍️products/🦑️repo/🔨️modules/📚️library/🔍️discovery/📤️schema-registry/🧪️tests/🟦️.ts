import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { loadProductionSchemaEntriesV1 } from "../🟦️.ts";

const schema=JSON.parse(readFileSync(new URL("../../../../../../../🔨️modules/🧬️schema/🔣️.json",import.meta.url),"utf8"));
const examples=JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️.json",import.meta.url),"utf8"));
const oracle=new Ajv({strict:false}).compile(schema);

test("production schema registry consumes fresh producer output with independent JSON and Ajv",async()=>{
 for(const row of examples.cases){
  const dump={contractId:row.contractId??"schema-export-registry-entries-v1",generator:row.generator??"semio-framework-schema schema-export-entries",entries:[{scope:"framework.schema",export:"SchemaFormat",format:row.format??"rust"}]};
  expect(oracle(dump),row.name).toBe(row.expectedValid);
  let completed=false,calls=0;
  const producer={async produce(){calls++;await Promise.resolve();completed=true;return JSON.stringify(dump);}};
  if(row.expectedValid){
   expect(await loadProductionSchemaEntriesV1(producer,schema)).toEqual(JSON.parse(JSON.stringify(dump)));
   expect(completed).toBe(true);expect(calls).toBe(1);
   await loadProductionSchemaEntriesV1(producer,schema);expect(calls).toBe(2);
  }else await expect(loadProductionSchemaEntriesV1(producer,schema)).rejects.toThrow();
 }
});

test("production schema registry preserves failed and cancelled producer outcomes",async()=>{
 for(const reason of ["native failed","cancelled"]){
  const failure=Error(reason);
  await expect(loadProductionSchemaEntriesV1({async produce(){throw failure;}},schema)).rejects.toBe(failure);
 }
});

test("production schema registry refuses the genuine alternate entity catalog root",async()=>{
 const text=readFileSync(new URL("../../../../../../../🔨️modules/🧬️schema/🏷️entity-kinds/🔣️.json",import.meta.url),"utf8");
 const value=JSON.parse(text);
 expect(oracle(value)).toBe(true);
 const registryOracle=new Ajv({strict:false}).compile({...schema,$ref:"#/$defs/SchemaExportEntries"});
 expect(registryOracle(value)).toBe(false);
 await expect(loadProductionSchemaEntriesV1({async produce(){return text;}},schema)).rejects.toThrow();
});

