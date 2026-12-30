import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-revolve-neutral-cases.json";
import schema from "./ifc-revolve-neutral.schema.json";
import {makeRevolveFixture} from "./ifc-revolve-fixture.ts";
test("neutral revolve fixture is closed and source-pinned",async()=>{const valid=new Ajv({strict:true}).compile(schema);expect(valid(cases)).toBe(true);expect(valid({...cases,extra:true})).toBe(false);for(const row of cases.cases){const source=await makeRevolveFixture(row.id);expect(source).toContain("#13=IFCREVOLVEDAREASOLID(");expect(source).toContain("#16=IFCWALL(");expect(source).toContain("#7=IFCUNITASSIGNMENT((#6,#24));");expect(source).toContain("#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);");}await expect(makeRevolveFixture("unknown")).rejects.toThrow();});
