import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import Ajv2020 from "ajv/dist/2020";
import faults from "./🔣️.json" with {type:"json"};
import faultSchema from "./🔣️.schema.json" with {type:"json"};
import children from "./child-refusal.json" with {type:"json"};
import childSchema from "./child-refusal.schema.json" with {type:"json"};

test("observed refusal fixtures match independent SQLite decisions",()=>{
 const ajv=new Ajv(),ajv2020=new Ajv2020(),db=new Database(":memory:");
 try{
  expect(ajv.validate(faultSchema,faults)).toBe(true);
  expect(ajv2020.validate(childSchema,children)).toBe(true);
  for(const row of faults){const actual=db.query("select ?1 = 'none' as value").get(row.fault) as {value:number};expect(Boolean(actual.value)).toBe(row.confirm);}
  for(const row of children){const actual=db.query("select not (?1 or ?2) as value").get(Number(row.childRefused),Number(row.observationRefused)) as {value:number};expect(Boolean(actual.value)).toBe(row.clean);}
 }finally{db.close();}
});
