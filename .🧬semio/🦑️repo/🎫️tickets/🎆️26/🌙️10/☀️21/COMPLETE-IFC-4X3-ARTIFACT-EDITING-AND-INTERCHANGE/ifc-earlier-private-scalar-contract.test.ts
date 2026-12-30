import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-private-scalar-cases.json";
import schema from "./ifc-earlier-private-scalar.schema.json";
test("neutral scalar fixtures have the closed schema and matched types",()=>{
 const valid=new Ajv({strict:true}).compile(schema);
 expect(valid(cases)).toBe(true);
 expect(valid({...cases,extra:true})).toBe(false);
 expect(valid({...cases,cases:[{...cases.cases[0],beforeValue:null},cases.cases[1]]})).toBe(false);
 expect(cases.cases.map(row=>[row.id,row.type,row.before,row.after])).toEqual([["boolean","IFCBOOLEAN","IFCBOOLEAN(.T.)","IFCBOOLEAN(.F.)"],["integer","IFCINTEGER","IFCINTEGER(7)","IFCINTEGER(-42)"]]);
});
