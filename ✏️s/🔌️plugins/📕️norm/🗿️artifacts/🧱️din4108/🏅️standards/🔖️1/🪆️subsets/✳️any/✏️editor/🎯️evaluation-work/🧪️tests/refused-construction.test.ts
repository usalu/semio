import Ajv from "ajv";
import {expect,test} from "bun:test";
import law from "./refused-construction.json";
import schema from "./refused-construction.schema.json";

test("a refused local admission ends DIN's evaluation once and publishes nothing",()=>{
 expect(new Ajv({allowUnionTypes:true}).compile(schema)(law)).toBe(true);
 for(const row of law.cases){expect(row.refusedQuotes).toBe(1);expect(row.revisionDelta).toBe(0);}
});
