import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./ifc-global-id-inspector.schema.json";
import cases from "./ifc-global-id-inspector.json";
test("inspector vectors satisfy the neutral contract",()=>{expect(new Ajv2020().compile(schema)(cases)).toBe(true);});
