import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./natural-energy-classification.schema.json" with {type:"json"};
import law from "./natural-energy-classification.fixture.json" with {type:"json"};
test("Energy schema has precedence over an object Building group",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);
 for(const row of law.cases){const value=JSON.parse(row.wire),object=value!==null&&typeof value==="object"&&!Array.isArray(value);const result=object&&Object.hasOwn(value,"schema")?(value.schema==="energy.model"?"native":"refused"):object&&value.Building!==null&&typeof value.Building==="object"&&!Array.isArray(value.Building)?"epjson":"refused";expect(result).toBe(row.expected)}
 for(const turn of law.turns){const actual=!turn.sameSource||!turn.sameWork?"refuse":!turn.funded?"yield":turn.cancelled?"cancel":"advance";expect(actual).toBe(turn.expected)}
 const snapshot=readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs","utf8");expect(snapshot).toContain("ENERGY_MODEL_DOCUMENT_SCHEMA: &str = \"energy.model\"");
});
