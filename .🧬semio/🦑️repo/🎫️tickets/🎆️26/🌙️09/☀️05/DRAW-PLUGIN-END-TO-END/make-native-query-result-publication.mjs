/** 📬️ Stages a bounded registered query result in the native paid result-page ladder. */
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const wire = "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🦀️.rs";
const completionValues = root + "📜️declaration/👷️job/🩺️typed-operation-faults-and-raw-input/🦀️.rs";
const completionMethods = root + "📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs";
const commandRoutes = root + "🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs";
const operation = root + "🧵️retained-command/🔄️full-operation/🦀️.rs";
const mounted = root + "🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs";
const pending = root + "🧵️retained-command/🔄️full-operation/📃️pending/🦀️.rs";
const publish = root + "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs";
const probes = root + "🧪️testing/🧪️artifact-app-instance-laws/🔎️declared-verb-probing/🦀️.rs";
const stage = ".cache/drqp";
const paths = [wire, completionValues, completionMethods, commandRoutes, operation, mounted, pending, publish, probes];
const edits = new Map(await Promise.all(paths.map(async (path) => [path, { base: await readFile(path, "utf8") }])));

function change(path, before, after) {
  const entry = edits.get(path);
  const old = entry.source ?? entry.base;
  if (old.split(before).length !== 2) throw new Error(path + " lacks a unique anchor " + before.slice(0, 100));
  entry.source = old.replace(before, after);
}

change(wire, "    Diagnostic,\n}", "    Diagnostic,\n    QueryResult,\n}");
change(wire, "            Self::Diagnostic => 15,", "            Self::Diagnostic => 15,\n            Self::QueryResult => 16,");
change(wire, "tag <= Self::Diagnostic.renderer_tag()", "tag <= Self::QueryResult.renderer_tag()");
change(completionValues, "    Download(Result<ArtifactDownloadOutput, ArtifactCompletionFault>, EphemeralEmit<A>),", "    Download(Result<ArtifactDownloadOutput, ArtifactCompletionFault>, EphemeralEmit<A>),\n    QueryResult(Vec<u8>),");
change(completionMethods, "    pub fn complete_download(&self,download:", "    /// 📬️ Transfers one bounded query reply from the original job into its paid completion slot.\n    pub fn complete_query_result_original(&self, source: &mut Option<Vec<u8>>, published: &mut bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {\n        use semio_framework_value::{RetainedCloneProgress, ValueError};\n        cx.original_source_parent()?;\n        if *published {\n            if source.is_some() { return Err(ValueError::invariant(\"published query result cannot overwrite its completion\").into()); }\n            return Ok(true);\n        }\n        let Some(result) = source.as_ref() else { return Ok(false); };\n        if result.is_empty() || result.capacity() > semio_framework_actor::typed_operation_page::TYPED_OPERATION_RESULT_PAGE_BYTES {\n            return Err(ValueError::invariant(\"query result exceeds its bounded completion capacity\").into());\n        }\n        let copied = std::mem::size_of_val(source) + std::mem::size_of::<Option<ArtifactToolCompletionValue<A>>>() + std::mem::size_of_val(published);\n        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() };\n        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }\n        let Ok(mut slot) = self.inner.try_lock() else { return Ok(false); };\n        if slot.is_some() || self.inner.genesis_sealed() {\n            return Err(ValueError::invariant(\"query result completion receiver is occupied\").into());\n        }\n        cx.consume_retained(progress)?;\n        cx.consume_fuel(1);\n        *slot = Some(ArtifactToolCompletionValue::QueryResult(source.take().expect(\"nonempty bounded query source\")));\n        *published = true;\n        Ok(true)\n    }\n" + "\n    pub fn complete_download(&self,download:");

change(commandRoutes, '                ArtifactToolCompletionValue::Download(_,_)=>Some(ArtifactBoundedToolFault::from_fault(&plugin_sdk_fault("reserved producer completed with original download output"))),',
  '                ArtifactToolCompletionValue::Download(_,_)=>Some(ArtifactBoundedToolFault::from_fault(&plugin_sdk_fault("reserved producer completed with original download output"))),\n                ArtifactToolCompletionValue::QueryResult(_)=>Some(ArtifactBoundedToolFault::from_fault(&plugin_sdk_fault("reserved producer completed with a query result on the wrong route"))),');
change(commandRoutes, "                Some(value@ArtifactToolCompletionValue::Genesis(..))=>{state.publication=Some(value);",
  '                Some(value@ArtifactToolCompletionValue::QueryResult(..))=>{state.publication=Some(value);state.closing=true;return Err(agent_lane_uncarried_fault(verb,"a typed query result").into())},\n                Some(value@ArtifactToolCompletionValue::Genesis(..))=>{state.publication=Some(value);');
change(commandRoutes, '        if matches!(state.publication,Some(ArtifactToolCompletionValue::Genesis(..))){state.closing=true;',
  '        if matches!(state.publication,Some(ArtifactToolCompletionValue::QueryResult(..))){state.closing=true;return Err(agent_lane_uncarried_fault(verb,"a typed query result").into())}\n        if matches!(state.publication,Some(ArtifactToolCompletionValue::Genesis(..))){state.closing=true;');
change(commandRoutes, "            Some(ArtifactToolCompletionValue::Genesis(..))=>unreachable!",
  '            Some(ArtifactToolCompletionValue::QueryResult(..))=>unreachable!("a typed query preview enters retained close before extracting its output"),\n            Some(ArtifactToolCompletionValue::Genesis(..))=>unreachable!');

change(mounted, "pub effect_handed_off:bool,", "pub effect_handed_off:bool,pub query_result_acked:bool,");
change(mounted, "effect_handed_off:false,failure:None", "effect_handed_off:false,query_result_acked:false,failure:None");
change(mounted, 'PublicationRawReason::Complete=>b"typed-operation-complete",',
  'PublicationRawReason::Complete=>b"typed-operation-complete",PublicationRawReason::QueryResult=>match self.publication.as_ref(){Some(ArtifactToolCompletionValue::QueryResult(result))=>result.as_slice(),_=>return Err(ValueError::invariant("mounted query page lost its immutable result bytes"))},');
change(pending, "pub enum PublicationRawReason{Complete,Cancelled,Fault,Empty,AdmissionCancelled}", "pub enum PublicationRawReason{Complete,Cancelled,Fault,Empty,AdmissionCancelled,QueryResult}");
change(operation, "        self.result_sequence = self.result_sequence.checked_add(1).ok_or_else(", "        if lane == TypedOperationResultLane::QueryResult && (self.page_publication.query_result_acked || !matches!(self.publication, Some(ArtifactToolCompletionValue::QueryResult(_)))) {\n            return Err(plugin_sdk_fault(\"query result acknowledgement lost its exact publication owner\"));\n        }" + "\n        self.result_sequence = self.result_sequence.checked_add(1).ok_or_else(");
change(operation,
  "        self.stage = if matches!(lane, TypedOperationResultLane::Terminal | TypedOperationResultLane::Fault | TypedOperationResultLane::Download) {",
  "        if lane == TypedOperationResultLane::QueryResult { self.page_publication.query_result_acked = true; }\n        self.stage = if matches!(lane, TypedOperationResultLane::Terminal | TypedOperationResultLane::Fault | TypedOperationResultLane::Download) {");
change(publish, '        let intent = match mounted.publication.as_mut().expect("publication owner was installed") {',
  "        let query_result = matches!(publication_lanes, [ArtifactToolPublicationLane::QueryResult]);\n        if query_result && !matches!(mounted.publication.as_ref(), Some(ArtifactToolCompletionValue::QueryResult(_)) | Some(ArtifactToolCompletionValue::Emit(Err(_), _))) {\n            return Err(plugin_sdk_fault(\"query operation returned an output outside its registered publication contract\").into());\n        }" + '\n        let intent = match mounted.publication.as_mut().expect("publication owner was installed") {\n            ArtifactToolCompletionValue::QueryResult(_) => {\n                if !query_result { return Err(plugin_sdk_fault("typed query result requires its exact exclusive publication contract").into()); }\n                if !mounted.page_publication.query_result_acked {\n                    PublicationPageIntent::Raw { lane: TypedOperationResultLane::QueryResult, reason: PublicationRawReason::QueryResult }\n                } else {\n' + "                    let copy_bytes = std::mem::size_of::<Option<PublicationPagePlan>>() + std::mem::size_of::<TypedOperationCompletionWitness>();\n                    let demand = semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() };\n                    if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(()); }\n                    if self.tools.typed_completion_outbox.push(TypedOperationCompletionWitness { operation: token.operation, ui_scope: semio_framework::kernel::UiDirtyScope::None }).is_err() { return Ok(()); }\n                    mounted.page_publication.plan = Some(PublicationPagePlan { token, intent: PublicationPageIntent::Raw { lane: TypedOperationResultLane::Terminal, reason: PublicationRawReason::Complete } });\n                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;\n                    cx.consume_fuel(1);\n                    return Ok(());" + '\n                }\n            }');
change(probes, '    TypedOperationResultLane::Diagnostic => "diagnostic",','    TypedOperationResultLane::Diagnostic => "diagnostic",\n    TypedOperationResultLane::QueryResult => "queryResult",');

const bases = {};
for (const [path, { base, source }] of edits) {
  if (await readFile(path, "utf8") !== base) throw new Error("Source changed during capture " + path);
  bases[path] = new Bun.CryptoHasher("sha256").update(base).digest("hex");
  const destination = stage + "/tree/" + path;
  await mkdir(dirname(destination), { recursive: true });
  await writeFile(destination, source, { flag: "wx" });
}
await writeFile(stage + "/stage.json", JSON.stringify({ version: 1, id: "native-query-result-publication", lane: "agent", title: "Native Query Result Publication", bases, deletes: [] }, null, 2) + "\n", { flag: "wx" });
console.log(Object.keys(bases).length + " guarded paths");
