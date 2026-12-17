import {readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
const source="\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f50c}\uFE0Fplugin/\u{1f9f5}\uFE0Finstance/\u{1f9fe}\uFE0Ftyped-operations/\u{1f4e5}\uFE0Fstaging/\u{1f4ec}\uFE0Fpublication/\u{1f501}\uFE0Fstall-witness-and-unit-advance/\u{1f980}\uFE0F.rs";
const original=readFileSync(source,"utf8"),hash=createHash("sha256").update(original).digest("hex"),module=readFileSync(join(import.meta.dir,"wand-outer-probe.rs"),"utf8").replace(/^\/\/!.*\n/,"");
if(hash!=="220622dd225c830ccf98b433ef2245462467d4c6019152b54344589a18e1b999")throw Error("Mounted source changed; re-audit before staging");
let code=original;
function replace(a:string,b:string){if(code.split(a).length!==2)throw Error("Expected exactly one anchor: "+a);code=code.replace(a,b);}
replace("use super::*;", "use super::*;\n"+module);
replace("        self.tools.typed_publication_cursor = (index + 1) % ARTIFACT_LIVE_OUTPUT_SLOTS;", "        let outer_instance = self.tools.tool_operations.get(operation_id).map_or(0, |operation| operation.meta.instance_id);\n        let outer_enabled = semio_framework_job::runtime_diagnostics_enabled() && (wand_outer_probe::tracked(outer_instance, operation_id) || self.tools.tool_operations.get(operation_id).is_some_and(|operation| operation.verb == \"selectPixels\"));\n        let outer_clock = cx.clock_source();\n        self.tools.typed_publication_cursor = (index + 1) % ARTIFACT_LIVE_OUTPUT_SLOTS;");
replace("            return self.tools.drive_typed_operation_worker(&self.mounted_policy, operation_id, cx);", "            let _outer = wand_outer_probe::Scope::begin(outer_instance, operation_id, 0, outer_clock, outer_enabled);\n            return self.tools.drive_typed_operation_worker(&self.mounted_policy, operation_id, cx);");
replace("            return self.retire_typed_operation_run(operation_id,cx);", "            let outer = wand_outer_probe::Scope::begin(outer_instance, operation_id, 3, outer_clock, outer_enabled);\n            let result = self.retire_typed_operation_run(operation_id,cx);\n            drop(outer);\n            if outer_enabled && self.tools.tool_operations.get(operation_id).is_none() { wand_outer_probe::finish(outer_instance, operation_id); }\n            return result;");
replace("        let outcome=if mounted.borrows_original_emission_authority()", "        let outer_publication = wand_outer_probe::Scope::begin(outer_instance, operation_id, 1, outer_clock, outer_enabled);\n        let outcome=if mounted.borrows_original_emission_authority()");
replace("        let attempted = match outcome {", "        drop(outer_publication);\n        let attempted = match outcome {");
replace("        let driver_result=self.revalidate_mounted_publication(&mut mounted,identity,cx).await;", "        let outer_refresh = wand_outer_probe::Scope::begin(outer_instance, operation_id, 2, outer_clock, outer_enabled);\n        let driver_result=self.revalidate_mounted_publication(&mut mounted,identity,cx).await;\n        drop(outer_refresh);\n        if outer_enabled && mounted.terminal_seen && mounted.result_page.is_some() { wand_outer_probe::terminal_page(outer_instance, operation_id); }");
const rustfmt="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
const check=Bun.spawnSync([rustfmt,"--edition","2021","--emit","stdout"],{stdin:Buffer.from(code),stdout:"ignore",stderr:"pipe"});if(check.exitCode!==0)throw Error(check.stderr.toString());
writeFileSync(join(import.meta.dir,"wand-outer-probe.patch"),createTwoFilesPatch("a/"+source,"b/"+source,original,code));
writeFileSync(join(import.meta.dir,"wand-outer-probe-source.json"),JSON.stringify({source,sha256:hash},null,2)+"\n");
console.log("staged, rustfmt parsed, source sha256="+hash);

export {source,code};
