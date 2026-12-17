import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "./projection-pages.json" with { type: "json" };

test("projection pages follow contiguous bounded extent",()=>{
 const number={type:"integer",minimum:0},schema={type:"array",items:{type:"object",additionalProperties:false,required:["offset","total","maximum","length","terminal","valid"],properties:{offset:number,total:number,maximum:number,length:number,terminal:{type:"boolean"},valid:{type:"boolean"}}}};
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 for(const row of rows){const end=BigInt(row.offset)+BigInt(row.length),expected=row.maximum>0&&row.maximum<=65536&&row.length<=row.maximum&&end<=BigInt(row.total)&&row.terminal===(end===BigInt(row.total))&&(row.length>0||row.terminal);expect(row.valid).toBe(expected);}
});
