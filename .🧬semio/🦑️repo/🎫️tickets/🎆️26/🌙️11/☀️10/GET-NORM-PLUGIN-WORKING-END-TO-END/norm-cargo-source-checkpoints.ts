import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";

const job="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job";
const trace="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs";
const workContract="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs";
const archiveApplication="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs";
const decoder="🧰️framework/🔨️modules/🌱️value/🛬️decode";
const commands="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs";
const typedOperations="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging";
const mountedOperation="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs";
const producers="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs";
const causal="🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs";

/** 🔎️ Checks source-owner edges that have reverted during shared builds. */
export async function confirmRepairedInputs(root:string):Promise<void>{
 const records=join(root,job,"🧾️tool-records");
 const [entry,witness,archive,actor,projection,originalRead,exchange,contextStep,renderManifest,reservedRequest,reservedProducers,childGroup,publication,mounted,commandActions,commandManifest,nativeProtocol,ownedSlots,retirementControl,archiveApp,retainedWork]=await Promise.all([
  readFile(join(records,"🦀️.rs"),"utf8"),
  readFile(join(records,"🔎️reserved-outcome-witnesses/🦀️.rs"),"utf8"),
  readFile(join(root,trace),"utf8"),
  readFile(join(root,causal),"utf8"),
  readFile(join(root,job,"📸️projection/🦀️.rs"),"utf8"),
  readFile(join(root,job,"📖️original-read/📦️packages/🦀️rust/Cargo.toml"),"utf8"),
  readFile(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs"),"utf8"),
  readFile(join(root,"🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/Cargo.toml"),"utf8"),
  readFile(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📦️packages/🦀️rust/Cargo.toml"),"utf8"),
  readFile(join(root,job,"🧵️reserved-tool-job/🦀️.rs"),"utf8"),
  readFile(join(root,producers),"utf8"),
  readFile(join(root,typedOperations,"🪆️child-group/🦀️.rs"),"utf8"),
  readFile(join(root,typedOperations,"📬️publication/📬️typed-operation-unit/🦀️.rs"),"utf8"),
  readFile(join(root,mountedOperation),"utf8"),
  readFile(join(root,commands),"utf8"),
  readFile(join(root,commands,"../../../📦️packages/🦀️rust/Cargo.toml"),"utf8"),
  readFile(join(root,decoder,"🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs"),"utf8"),
  readFile(join(root,decoder,"🏭️construction/🧳️slots/🦀️.rs"),"utf8"),
  readFile(join(root,decoder,"♻️retirement/🦀️.rs"),"utf8"),
  readFile(join(root,archiveApplication),"utf8"),
  readFile(join(root,workContract),"utf8"),
 ]);
 for(const name of ["semio-plugin-decl-tool-records","semio-plugin-original-job-ownership","semio-plugin-reactor-tasks"])assert.ok(renderManifest.split("\n").some(line=>line.startsWith(name+" ")),`Render must declare its direct owner ${name}`);
 if(/\.cancel_unstarted_recovery\s*\(/u.test(nativeProtocol)||/\.cancel_unstarted_recovery\s*\(/u.test(ownedSlots))assert.match(retirementControl,/\bfn\s+cancel_unstarted_recovery\b/u,"The selected native recovery calls must have their retirement control owner");
 for(const [owner,crate] of [["viewer_actions","semio-plugin-decl-viewer-actions"],["tool_records","semio-plugin-decl-tool-records"]])if(commandActions.includes("use semio_plugin_decl_"+owner+"::"))assert.ok(commandManifest.split("\n").some(line=>line.startsWith(crate+" =")),`Command routing must declare ${crate}`);
 if(/dispatch_typed_command_inner\s*\([^;\n]*,\s*(?:false|commit_witness)\s*,\s*identity/u.test(commandActions)){const typed=await readFile(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"),"utf8");assert.match(typed,/fn\s+dispatch_typed_command_inner\s*\([^\n]*commit_witness\s*:\s*bool/u,"Typed dispatch must accept the commit witness");}
 assert.doesNotMatch(childGroup,/\.committed\s*=\s*Some\(mounted\.operation\.operation\)/u,"The picker must record its full committed revision");
 if(/\.advance_pending_result_page\s*\(\s*cx\s*,/u.test(publication))assert.match(mounted,/fn\s+advance_pending_result_page\(\s*&mut\s+self\s*,[^,]+,\s*claimed\s*:/u,"The mounted publication must accept the observed download metadata");
 assert.doesNotMatch(reservedProducers,/semio_plugin_decl_tool_records::NATURAL_SOURCE_TOOL_ID/u,"Dispatch must use the route identifier from its declared app contract");
 assert.match(reservedRequest,/pub\s+original_host\s*:/u,"The reserved tool request must carry its admitted original host");
 if(/^semio-framework-value-native-decoding-retirement\s*=/mu.test(contextStep)){
  const retirement=await readFile(join(root,decoder,"♻️retirement/📦️packages/🦀️rust/Cargo.toml"),"utf8");
  assert.match(retirement,/^\[lib\]\npath\s*=\s*"🦀️\.rs"/mu,"The retirement trait package must use its own crate entrypoint");
  assert.doesNotMatch(retirement,/^semio-framework-value-native-decoding\s*=/mu,"The lower retirement trait must not depend back on the decoder");
 }
 if(/advance_manifest_step\s*\(\s*runtime\s*,\s*instance_id\s*,\s*state\.commit_witness/u.test(exchange)){const manifest=await readFile(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs"),"utf8");assert.match(manifest,/fn\s+advance_manifest_step[^\n]*commit_witness\s*:\s*bool/u,"Manifest dispatch must accept the commit witness");}
 assert.match(projection,/use\s+semio_plugin_original_job_ownership::ArtifactReservedJob\s*;/u,"Projection must use its declared original-job owner");
 assert.match(originalRead,/^semio-plugin-decl-tool-records\s*=/mu,"Original read must directly declare its tool-records owner");
 assert.match(entry,/#\[path\s*=\s*"🔎️reserved-outcome-witnesses\/🦀️\.rs"\]/u,"The captured records crate must select its own reserved-outcome module");
 assert.match(witness,/pub\s+struct\s+ToolOwnerWitness\b/u,"The selected records owner must define ToolOwnerWitness");
 assert.match(witness,/pub\s+fn\s+close_result\b/u,"The selected records owner must expose the close adapter");
 for(const method of ["needs_after_publish","after_publish"])assert.ok(retainedWork.includes("fn "+method+"("),"The retained publication contract must expose "+method);
 assert.doesNotMatch(archiveApp,/ActiveDocumentArchiveLoad::new_paged\s*\([^;\n]*\.into_pages\s*\(/u,"Archive ingress must transfer its verified parent to the current loader");
 if(/\.(?:has_document_archive_trace_owner|trace_document_load_owners)\s*\(/u.test(archive)){const ladder=await readFile(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs"),"utf8");for(const name of ["has_document_archive_trace_owner","trace_document_load_owners"])assert.ok(ladder.includes("fn "+name+"("),`Maintenance ladder must expose ${name}`);}
 assert.doesNotMatch(archive,/option_env!\s*\(\s*"SEMIO_ARCHIVE_GUEST_TRACE"/u,"The archive trace must be a runtime setting");
 assert.match(actor,/pub\s+fn\s+canonical_envelope_actor\b/u,"The causal owner must define its exported actor selector");
}

