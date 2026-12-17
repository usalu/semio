/** 🧮 Checks the staged picker threshold against real retained-command contracts. */
import { test, expect } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
const ticket=dirname(import.meta.path);
const editor="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const framework="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const read=(path:string)=>readFileSync(path,"utf8");
test("staged issue cannot pass the real command work cap",()=>{
 const schema=JSON.parse(read(join(ticket,"image-picker-budget.schema.json")));
 const fixture=JSON.parse(read(join(ticket,"image-picker-budget-cases.json")));
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const proofs=read(join(editor,"🔏️proof-catalogs/🦀️.rs"));
 const bounded=proofs.match(/struct DrawingBoundedProofs;[\s\S]*?contract: semio_framework::ToolExecutionContract::bounded_first_step\(65_536, 4_096, (\d+),/);
 const image=proofs.match(/struct DrawingImageProofs;[\s\S]*?contract: semio_framework::ToolExecutionContract::resumable\(89_481_584, 4_096, (\d+),/);
 expect(bounded).not.toBeNull(); expect(image).not.toBeNull();
 expect(proofs.slice(proofs.indexOf("struct DrawingBoundedProofs;")).includes("\"addLayer\"")).toBe(true);
 const scheduler=read(join(framework,"🧵️retained-command/🔄️full-operation/🦀️.rs"));
 expect(scheduler).toContain("cx.fuel_remaining().min(contract.max_work_units_per_step)");
 const staged=read(join(ticket,"image-root-picker-candidate.patch"));
 const required=Number(staged.match(/fuel_remaining\(\)<(\d+)/)?.[1]);
 expect(required).toBe(1030);
 for(const row of fixture.cases){expect(Math.min(row.offered,Number(bounded![1]))).toBe(row.addLayer);expect(Math.min(row.offered,Number(image![1]))).toBe(row.importImage);expect(row.addLayer>=required).toBe(row.pickerAdmitted);}
});
test("capture and adoption retain exact authority and fixed initialization",()=>{
 const media=join(framework,"📜️declaration/🎞️media/📥️original-media");
 const receiver=read(join(media,"📥️receiver.rs"));
 expect(receiver).toContain("const DOCUMENT_BYTES: usize = 256 * 4;");
 expect(receiver).toContain("let mut document = [0; DOCUMENT_BYTES];");
 expect(receiver).toContain("document[..name.len()].copy_from_slice(name);");
 const issue=read(join(media,"📨️issue.rs"));
 for(const field of ["operation_id","generation","instance_id","base_revision","document_id"]) expect(issue).toContain(field);
 const runtime=read(join(framework,"⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📤️picker.rs"));
 expect(runtime).toContain("key.instance() != instance_id || live != issued");
 expect(runtime).toContain("decoded.prepare(&mut offered, cx)?");
});
