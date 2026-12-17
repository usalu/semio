/** 🧪️ Compares structural parsing with an independent JSON Schema implementation. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./owned-svg-replacement-intent.json";
import schema from "./owned-svg-replacement-intent.schema.json";
import {parseReplacementIntent} from "./owned-svg-replacement-intent";
const validate=new Ajv({strict:true,allErrors:true}).compile(schema);
test("replacement intent preserves an exact origin and a scoped pair of domains",()=>{
 for(const row of fixture.cases){expect(validate(row.intent),row.id).toBe(row.schemaValid);expect(Boolean(parseReplacementIntent(row.intent)),row.id).toBe(row.valid);}
});
