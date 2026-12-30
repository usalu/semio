import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import cases from "./wfc-grid2d-image-proof-cases.json" with {type:"json"};
const editor="✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
test("the literal-only proof roster retains both authored image command IDs",()=>{
 const source=readFileSync(editor+"🦀️.rs","utf8"),image=readFileSync(editor+"🎮️commands/🖼️tile-image/🦀️.rs","utf8"),proof=source.split("semio_plugin::bounded_first_step_tool_proofs! {")[1]?.split("\n    }")[0];
 expect(proof).toBeDefined();
 for(const row of cases.cases){expect(image).toContain('pub const '+row.constant+': &str = "'+row.value+'";');expect(proof).toContain('"'+row.value+'"');}
});
