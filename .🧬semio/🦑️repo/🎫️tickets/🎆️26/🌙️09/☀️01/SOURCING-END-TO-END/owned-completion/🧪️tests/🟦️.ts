import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {readOwnedSourceEditPayloadV1} from "../🟦️.ts";

test("owned source edit payload agrees with independent JSON Schema validator",()=>{const validate=new Ajv({strict:true}).compile(schema);for(const row of cases){expect(validate(row.value)).toBe(row.accepted);if(row.accepted)expect(readOwnedSourceEditPayloadV1(row.value)).toEqual(row.value);else expect(()=>readOwnedSourceEditPayloadV1(row.value)).toThrow();}});
