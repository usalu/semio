import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./document-backbone.schema.json" with {type:"json"};
import fixture from "./document-backbone.json" with {type:"json"};
test("document egress fixture obeys its schema and independent routing model",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 for(const row of fixture.cases) expect(row.expected).toEqual(row.kind === "backbone" && row.address === fixture.actor ? fixture.payload : null);
});
