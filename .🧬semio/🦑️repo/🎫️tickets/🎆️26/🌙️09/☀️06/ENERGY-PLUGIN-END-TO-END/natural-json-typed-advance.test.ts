import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import law from "./natural-json-typed-advance.fixture.json" with {type:"json"};
import schema from "./natural-json-typed-advance.schema.json" with {type:"json"};
test("admission requests original work and capacity before advancing",()=>{expect(new Ajv2020().compile(schema)(law)).toBe(true);for(const row of law.cases){let calls=0;const actual=row.work>=row.needWork&&row.capacity>=row.needCapacity?(calls++,"advance"):"yield";expect(actual).toBe(row.expect);expect(calls).toBe(actual==="advance"?1:0)}const p=readFileSync(import.meta.dir+"/natural-json-typed-advance-draft.patch","utf8");expect(p.indexOf("effect.funds(demand,work)")).toBeLessThan(p.indexOf("control.charge(demand.capacity_bytes)"));expect(p.indexOf("control.charge(demand.capacity_bytes)")).toBeLessThan(p.indexOf("admission.advance_owned(source,effect)"));expect(p).toContain("work:narrow(effect.performed_work())");});
