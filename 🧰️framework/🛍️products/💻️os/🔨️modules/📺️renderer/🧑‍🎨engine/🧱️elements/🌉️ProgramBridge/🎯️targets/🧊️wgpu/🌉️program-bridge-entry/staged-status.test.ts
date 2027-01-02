import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./staged-status.schema.json";
import cases from "./staged-status-cases.json";
test("staged status neutral vectors obey the schema and paged diagnostics",()=>{
 const valid=new Ajv().compile(schema);
 for(const row of cases.cases){
  const value=row.status;
  const accepted=Boolean(valid(value))&&(()=>{const offset=BigInt(value.diagnosticOffset),total=BigInt(value.diagnosticTotal);return offset<=18446744073709551615n&&total<=18446744073709551615n&&offset+BigInt(value.diagnostics.length)<=total;})();
  expect({id:row.id,accepted}).toEqual({id:row.id,accepted:row.accept});
 }
});
