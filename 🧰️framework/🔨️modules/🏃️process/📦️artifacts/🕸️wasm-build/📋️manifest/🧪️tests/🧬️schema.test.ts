import {test,expect} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("discovery observation conforms to independent receipt schema",()=>{
 const sha256=createHash("sha256").update(JSON.stringify({version:1,rows:fixture.observations})).digest("hex"),value={version:1,coverage:"admitted-discovery-only",sha256,absent:1,rows:fixture.observations};
 const validate=new Ajv({strict:true}).compile(schema);expect(validate(value)).toBe(true);expect(validate({...value,coverage:"complete"})).toBe(false);
});
