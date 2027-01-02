import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import law from "./natural-json-provenance.fixture.json" with {type:"json"};
import schema from "./natural-json-provenance.schema.json" with {type:"json"};
test("staged birth retains the session value until the original source and full grant agree",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);
 for(const row of law.cases){let value=row.ready?{id:7}:null,staged=row.occupied?{id:9}:null;const before=value;const result=!row.sameSource||!value||staged?"refuse":!row.funded?"yield":row.cancelled?"cancel":"move";if(result==="move"){staged=value;value=null}expect(result).toBe(row.expected);expect(result==="move"?staged:value).toBe(before)}
 const source=readFileSync("🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🎟️source/🦀️.rs","utf8");const body=source.split("pub fn paid_session_typed_source_step")[1].split("pub fn receive_step")[0];expect(body.indexOf("session.validate_source(input)")).toBeLessThan(body.indexOf("take_output_into"));expect(body.indexOf("effect.funds(demand,work)")).toBeLessThan(body.indexOf("take_output_into"));
});
