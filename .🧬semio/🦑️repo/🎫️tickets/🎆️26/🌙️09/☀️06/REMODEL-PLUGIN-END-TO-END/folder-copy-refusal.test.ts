import {expect,test} from "bun:test";
import Ajv from "ajv";
import rows from "./folder-copy-refusal.json" with {type:"json"};
import schema from "./folder-copy-refusal.schema.json" with {type:"json"};
test("folder copy refusal corpus has the declared neutral shape",()=>{expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);expect(rows.filter(row=>row.action==="begin-copy").every(row=>row.refused)).toBe(true);});
