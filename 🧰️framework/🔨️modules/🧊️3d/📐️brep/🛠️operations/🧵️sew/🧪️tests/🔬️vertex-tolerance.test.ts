import {expect,test} from "bun:test";
import Ajv from "ajv";
import rows from "./🔣️vertex-tolerance.json" with {type:"json"};
import schema from "./🔣️vertex-tolerance.schema.json" with {type:"json"};

test("sewing tolerance vectors have a closed language-neutral shape",()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 expect(new Set(rows.map(row=>row.id)).size).toBe(rows.length);
});
