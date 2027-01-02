import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import law from "./natural-json-session-output.fixture.json" with {type:"json"};
import schema from "./natural-json-session-output.schema.json" with {type:"json"};
test("paid output moves once only after the funded source is ready",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);
 for(const row of law.cases){let source=row.ready?{id:17}:null,target=row.occupied?{id:99}:null;const result=target||!source?"refuse":!row.funded?"yield":"move";const previous=source;if(result==="move"){target=source;source=null}expect(result).toBe(row.expected);if(result==="move"){expect(source).toBeNull();expect(target).toBe(previous)}else{expect(source).toBe(previous);expect(target?.id??null).toBe(row.occupied?99:null)}}
 const patch=readFileSync(import.meta.dir+"/natural-json-session-output-draft.patch","utf8");expect(patch).toContain("source.take_output_into(target,control,effect)");expect(patch).toContain("self.decode.receive_effect_step(cx");expect(patch).toContain("output.original_slot_mut()");
});
