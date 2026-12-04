import {expect,test} from "bun:test";
import Ajv from "ajv";
import law from "./🧫️fixtures/pending-settlement.json" with {type:"json"};
import schema from "./🧫️fixtures/pending-settlement.schema.json" with {type:"json"};
test("pending settlement fixture has distinct funded outcomes",()=>{const valid=new Ajv({strict:true}).compile(schema);expect(valid(law)).toBe(true);expect(new Set(law.cases).size).toBe(2);expect(valid({...law,work:0})).toBe(false);});
