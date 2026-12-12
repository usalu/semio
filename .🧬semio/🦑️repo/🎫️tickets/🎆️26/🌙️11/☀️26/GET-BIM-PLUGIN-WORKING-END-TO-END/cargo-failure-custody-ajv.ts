import Ajv from "ajv/dist/2020";
import {readFileSync} from "node:fs";
const root=process.argv[2],schema=JSON.parse(readFileSync(new URL("./cargo-failure-custody-schema.json",import.meta.url),"utf8"));
const result=JSON.parse(readFileSync(root+"/result.json","utf8")),validate=new Ajv({strict:false}).compile(schema);
for(const value of [result.first,result.overflow])if(!validate(value))throw Error(JSON.stringify(validate.errors));
if(result.first.records.map((r:any)=>r.package).join(",")!=="early,late"||!result.first.stderr.some((line:string)=>line.includes("undefined symbol"))||result.overflow.dropped!==8||result.incomplete!==1)throw Error("unexpected fixture");
if(validate({...result.first,unexpected:true}))throw Error("open record accepted");
console.log("AJV schema and independent outcomes passed");
