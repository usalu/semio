import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
test("host failure fixture preserves independent primary and cleanup messages",()=>{
 const cases=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🔬️guest-job-failure/🔣️.json","utf8"));
 const schema={type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["name","primary","cleanup","display"],properties:{name:{type:"string"},primary:{type:"string"},cleanup:{type:"string"},display:{type:"string"}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");try{for(const row of cases){const result=db.query("select ?1 || '; cleanup: native io: ' || ?2 as display").get(row.primary,row.cleanup) as {display:string};expect(result.display,row.name).toBe(row.display);}}finally{db.close();}
});
