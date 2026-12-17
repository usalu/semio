import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "./catalogue-budget.json";

test("IFC UTF-8 input budget agrees with the independent encoder",()=>{
 const validate=new Ajv().compile({type:"array",items:{type:"object",additionalProperties:false,required:["id","fields","prior","limit","accepted","total"],properties:{id:{type:"string"},fields:{type:"array",items:{type:"object",additionalProperties:false,required:["text","max"],properties:{text:{type:"string"},max:{type:"integer",minimum:0}}}},prior:{type:"integer",minimum:0},limit:{type:"integer",minimum:0},accepted:{type:"boolean"},total:{type:["integer","null"]}}}});
 expect(validate(rows),JSON.stringify(validate.errors)).toBe(true);
 for(const row of rows){const sizes=row.fields.map(field=>new TextEncoder().encode(field.text).length),total=row.prior+sizes.reduce((a,b)=>a+b,0),accepted=sizes.every((size,index)=>size<=row.fields[index]!.max)&&total<=row.limit;expect(accepted,row.id).toBe(row.accepted);expect(accepted?total:null,row.id).toBe(row.total)}
});
