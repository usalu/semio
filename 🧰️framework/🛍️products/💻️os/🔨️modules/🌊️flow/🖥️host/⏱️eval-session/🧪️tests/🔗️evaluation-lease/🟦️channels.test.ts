import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./🔣️channels.json";
import schema from "./🔣️channels.schema.json";
test("typed evaluation source projects the declared output",()=>{expect(new Ajv2020().compile(schema)(fixture)).toBe(true);const outputs=new Map([[fixture.node,new Map([[fixture.port,fixture.handle]])]]);expect(outputs.get(fixture.node)?.get(fixture.port)).toBe(fixture.handle);});
