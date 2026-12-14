import {expect, test} from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {compileJsonSchemaSubset} from "../../🟦️.ts";

test("draft-07 property and schema dependencies match Ajv",()=>{
 const independent=new Ajv({strict:false}).compile(schema), owned=compileJsonSchemaSubset(schema);
 for(const row of cases){expect(independent(row.value)).toBe(row.valid);expect(owned.validate(row.value).length===0).toBe(row.valid);}
});
