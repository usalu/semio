import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {build as buildBase} from "./aligned-checkpoint-bundle.ts";
const app="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs";
const proof="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs";
const sha=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");
export async function build(){
 const base=await buildBase(),original=await readFile(app,"utf8"),macro=await readFile(proof,"utf8");
 assert.equal(sha(original),"58afa75cee894fb07a5d9e73095e11ff2fe91713b3484614a0bfa8e11c6cd70b","app proof source changed");
 const expression='tools:{"selectPixels"=>ToolExecutionContract::resumable(RASTER_SELECT_PIXELS_RAW_BYTES,4096,1024,RASTER_SELECT_PIXELS_OUTPUT_BYTES,7500,64,RASTER_SELECT_PIXELS_PROGRESS_EVERY_STEPS)}';
 assert.equal(original.split(expression).length,2,"selection proof anchor changed");
 assert(macro.includes('tools: { $($tool:literal => $contract:expr),+ $(,)? }')&&macro.includes('fn bounded_first_step_tool_proofs() -> Vec<'));
 assert(macro.includes('                    $contract,'),"proof contract must be evaluated inside the generated runtime function");
 const candidate=original.replace(expression,'tools:{"selectPixels"=>crate::retained_commands::raster_select_pixels_contract()}');
 const routes=[...base.changed].find(([path])=>path.endsWith("🧵️retained-commands/🦀️.rs"))?.[1];assert(routes?.includes('fn execution_contract(&self)->ToolExecutionContract{raster_select_pixels_contract()}'));
 base.originals.set(app,original);base.changed.set(app,candidate);base.expected.set(app,sha(original));
 return base;
}
if(import.meta.main){const {changed}=await build();for(const [path,value] of changed)console.log(sha(value),path);console.log("in-memory only");}
