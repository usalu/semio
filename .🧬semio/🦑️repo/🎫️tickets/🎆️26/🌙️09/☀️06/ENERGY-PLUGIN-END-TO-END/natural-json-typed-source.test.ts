import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import law from "./natural-json-typed-source.fixture.json" with {type:"json"};
import schema from "./natural-json-typed-source.schema.json" with {type:"json"};
test("source birth preserves the original until the move is funded",()=>{expect(new Ajv2020().compile(schema)(law)).toBe(true);for(const row of law.cases){let value=row.value?{id:7}:null,source=row.source?{id:9}:null;const result=!value||source?"refuse":!row.funded?"yield":"move",before=value;if(result==="move"){source=value;value=null}expect(result).toBe(row.expected);if(result==="move"){expect(value).toBeNull();expect(source).toBe(before)}else expect(value).toBe(before)}const p=readFileSync(import.meta.dir+"/natural-json-typed-source-draft.patch","utf8");expect(p.indexOf("effect.funds(demand,work)")).toBeLessThan(p.indexOf("input.take()"));expect(p).toContain("StagedSourceAdmission::owned");expect(p).toContain("control.checkpoint()");});
