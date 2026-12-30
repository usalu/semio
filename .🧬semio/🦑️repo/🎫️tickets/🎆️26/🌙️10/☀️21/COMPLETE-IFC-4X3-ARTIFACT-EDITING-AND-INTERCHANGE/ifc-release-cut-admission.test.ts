import {test,expect} from "bun:test";
import Ajv from "ajv";
import cases from "./ifc-release-cut-admission.json";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json";
import {rootDevPlaygroundRequestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
test("IFC release source-cut admission matches independent schema oracle",()=>{const validate=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest);for(const row of cases){expect(!!rootDevPlaygroundRequestV1(row.argv)).toBe(row.admitted);expect(!!validate(row.request)).toBe(row.admitted);}});
