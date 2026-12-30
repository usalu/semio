import fs from "node:fs";
import assert from "node:assert/strict";
const source=fs.readFileSync("🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🦀️.rs","utf8");
const advance=source.slice(source.indexOf("pub fn advance(&mut self,source:&str"),source.indexOf("pub fn cancel(&mut self)"));
for(const fragment of ["source.as_ptr()as usize!=self.source_identity||source.len()!=self.source_length", "grant.maximum_items", "next_copy_byte_demand()", "next_capacity_byte_demand()", "next_depth_demand()", "effect.remaining_work_units()", "self.step(source,child,effect)", "self.jpeg.as_ref().map_or(Default::default(),JpegDecodeJob::last_turn_progress)"]){assert(advance.includes(fragment),fragment)}
const take=source.slice(source.indexOf("pub fn take_result(&mut self,grant:"),source.indexOf("/// ⛽️ Records"));
for(const fragment of ["self.result()?", "grant.maximum_items==0", "grant.maximum_copy_bytes<size_of::<RasterImage>()", "grant.maximum_depth==0", `self.phase="transferred"`, "std::mem::take(&mut self.output)"])assert(take.includes(fragment),fragment);
console.log("actual ImageDecodeJob source identity, grants, partial receipt and one-shot handoff anchors present");
