/** 🧰️ Stages a paid native receipt for an explicitly registered query output. */
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const registry = "📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs";
const ingress = "🧵️instance/📥️staging/🚪️ingress/🦀️.rs";
const receipt = "👷️job/📨️emission/🎟️capture/🦀️.rs";
const command = "🎮️command/🎟️typed/🦀️.rs";
const dispatch = "🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs";
const stage = ".cache/drqr";
const sources = new Map(await Promise.all([registry, ingress, receipt, command, dispatch].map(async (relative) => {
  const path = root + relative;
  return [relative, { base: await readFile(path, "utf8") }];
})));

function change(relative, before, after) {
  const value = sources.get(relative);
  const old = value.source ?? value.base;
  if (old.split(before).length !== 2) throw new Error(relative + " lacks a unique anchor " + before.slice(0, 100));
  value.source = old.replace(before, after);
}

change(registry, "    Interaction,\n}", "    Interaction,\n    /// 📬️ Returns a bounded actor-owned query result without publishing mutations.\n    QueryResult,\n}");
change(registry,
  "\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ArtifactToolPublicationContract",
  "\nimpl ArtifactToolPublicationLane {\n    pub fn is_exclusive(self) -> bool {\n        matches!(self, Self::HostOnly | Self::QueryResult)\n    }\n}\n\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ArtifactToolPublicationContract");
change(registry,
  "lanes.contains(&ArtifactToolPublicationLane::HostOnly) && lanes.len() != 1",
  "lanes.len() != 1 && lanes.iter().any(|lane| lane.is_exclusive())");
change(ingress,
  "                ArtifactToolPublicationLane::Interaction => None,",
  "                ArtifactToolPublicationLane::Interaction | ArtifactToolPublicationLane::QueryResult => None,");

change(receipt,
  " use semio_framework::kernel::{InvocationId,InvocationResult,UiDirtyScope,UndoGroup};",
  " admit_original_emission_receipt_for(operation,false,cx,admission,output)\n}\n\nfn admit_original_emission_receipt_for(\n operation: semio_framework_job::Operation,\n query_result: bool,\n cx: &mut StepContext<'_>,\n admission: &mut OriginalConstructionAdmission,\n output: &mut Option<semio_framework::kernel::InvocationResult>,\n)->Result<bool,OriginalTurnFailure>{\n use semio_framework::kernel::{InvocationId,InvocationResult,UiDirtyScope,UndoGroup};");
change(receipt,
  ' let text_bytes="operationId".len()+"generation".len()+id.len()+generation.len()+invocation_len;\n let fields_bytes=2*size_of::<(String,DslValue)>();',
  ' const QUERY_ACCEPTED: &str = "typed-operation-accepted-v1";\n let marker_bytes=if query_result{"kind".len()+QUERY_ACCEPTED.len()}else{0};\n let fields=if query_result{3}else{2};\n let text_bytes="operationId".len()+"generation".len()+id.len()+generation.len()+invocation_len+marker_bytes;\n let fields_bytes=fields*size_of::<(String,DslValue)>();');
change(receipt,
  '  let fields=vec![\n   ("operationId".to_owned(),DslValue::String(id.to_owned())),\n   ("generation".to_owned(),DslValue::String(generation.to_owned())),\n  ];',
  '  let mut output_fields=Vec::with_capacity(fields);\n  if query_result{\n   output_fields.push(("generation".to_owned(),DslValue::String(generation.to_owned())));\n   output_fields.push(("kind".to_owned(),DslValue::String(QUERY_ACCEPTED.to_owned())));\n   output_fields.push(("operationId".to_owned(),DslValue::String(id.to_owned())));\n  }else{\n   output_fields.push(("operationId".to_owned(),DslValue::String(id.to_owned())));\n   output_fields.push(("generation".to_owned(),DslValue::String(generation.to_owned())));\n  }');
change(receipt, "   output:DslValue::Object(fields),", "   output:DslValue::Object(output_fields),");
change(receipt,
  "pub struct OriginalEmissionReceipt{operation:semio_framework_job::Operation,binding:",
  "pub struct OriginalEmissionReceipt{operation:semio_framework_job::Operation,query_result:bool,binding:");
change(receipt,
  ' pub fn capture(operation:semio_framework_job::Operation,cx:&semio_framework_job::StepContext<\'_>)->Result<Self,semio_framework_job::OriginalTurnFailure>{let decoder=',
  ' pub fn capture(operation:semio_framework_job::Operation,cx:&semio_framework_job::StepContext<\'_>)->Result<Self,semio_framework_job::OriginalTurnFailure>{Self::capture_registered(operation,false,cx)}\n pub fn capture_registered(operation:semio_framework_job::Operation,query_result:bool,cx:&semio_framework_job::StepContext<\'_>)->Result<Self,semio_framework_job::OriginalTurnFailure>{let decoder=');
change(receipt, "Ok(Self{operation,binding:semio_framework_job::OriginalSourceBinding::borrow(cx),decoder})}", "Ok(Self{operation,query_result,binding:semio_framework_job::OriginalSourceBinding::borrow(cx),decoder})}");
change(receipt,
  ' pub fn operation(self,cx:&semio_framework_job::StepContext<\'_>)',
  ' pub fn admit(self,cx:&mut StepContext<\'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<semio_framework::kernel::InvocationResult>)->Result<bool,OriginalTurnFailure>{let operation=self.operation(cx)?;admit_original_emission_receipt_for(operation,self.query_result,cx,admission,output)}\n pub fn operation(self,cx:&semio_framework_job::StepContext<\'_>)');

change(command, "  let operation=stamp.operation(cx)?;\n  if self.result.is_none(){\n   semio_plugin_job::original_emission::admit_original_emission_receipt(operation,cx,&mut self.construction,&mut self.result)?;", "  if self.result.is_none(){\n   stamp.admit(cx,&mut self.construction,&mut self.result)?;");
change(command, "  if self.qualification.is_some()||self.registration.is_some()||self.admitting.is_some()||self.producer.is_some()\n   ||", "  stamp.operation(cx)?;\n  if self.qualification.is_some()||self.registration.is_some()||self.admitting.is_some()||self.producer.is_some()\n   ||");
change(dispatch,
  "        let receipt=semio_plugin_job::original_emission::OriginalEmissionReceipt::capture(operation,cx)?;",
  "        let query_result=matches!(registration.publication_lanes,[semio_plugin_decl_app::tool_contract::ArtifactToolPublicationLane::QueryResult]);\n        let receipt=semio_plugin_job::original_emission::OriginalEmissionReceipt::capture_registered(operation,query_result,cx)?;");

const bases = {};
for (const [relative, { base, source }] of sources) {
  const path = root + relative;
  if (await readFile(path, "utf8") !== base) throw new Error("Source changed during capture " + path);
  bases[path] = new Bun.CryptoHasher("sha256").update(base).digest("hex");
  const destination = stage + "/tree/" + path;
  await mkdir(dirname(destination), { recursive: true });
  await writeFile(destination, source, { flag: "wx" });
}
await writeFile(stage + "/stage.json", JSON.stringify({ version: 1, id: "native-query-result-receipt", lane: "agent", title: "Native Query Result Receipt", bases, deletes: [] }, null, 2) + "\n", { flag: "wx" });
console.log(Object.keys(bases).length + " guarded paths");
