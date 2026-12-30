const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const [editor, output] = process.argv.slice(2);
assert.ok(editor && output, "Pass the live IFC editor and ticket-generated output paths");

function patch(file, changes) {
  let source = fs.readFileSync(path.join(editor, file), "utf8");
  for (const [before, after] of changes) {
    assert.equal(source.split(before).length, 2, `${file} drifted around ${before.slice(0, 100)}`);
    source = source.replace(before, after);
  }
  fs.writeFileSync(path.join(output, file), source, { flag: "wx" });
}

fs.mkdirSync(output, { recursive: false });
const anchor = "use crate::details::{IfcTypeInputSourceWork,IfcPreparedTypeInputSource,Ifc4x3DetailsProfile};";
const work = "work.as_ref().ok_or_else(invalid)?";
const mutate = "work.as_mut().ok_or_else(invalid)?";
const changes = [
  [anchor, anchor + "\nuse super::super::{beam_resize, beam_resize_stage_producer::BeamResizeStageProducer};"],
  ["enum GuidedKind{Template,TypeInput}", "enum GuidedKind{Template,TypeInput,BeamResize}"],
  ["{Some(Self::TypeInput)}else{None}", "{Some(Self::TypeInput)}else if action==beam_resize::ACTION{Some(Self::BeamResize)}else{None}"],
  ["    TypeInput{work:Option<IfcTypeInputSourceWork<Ifc4x3DetailsProfile>>,source:Option<IfcPreparedTypeInputSource>},", "    TypeInput{work:Option<IfcTypeInputSourceWork<Ifc4x3DetailsProfile>>,source:Option<IfcPreparedTypeInputSource>},\n    BeamResize{work:Option<BeamResizeStageProducer>},"],
  ["Self::TypeInput{..}=>GuidedKind::TypeInput", "Self::TypeInput{..}=>GuidedKind::TypeInput,Self::BeamResize{..}=>GuidedKind::BeamResize"],
  ["GuidedKind::TypeInput=>Self::TypeInput{work:Some(Default::default()),source:None}", "GuidedKind::TypeInput=>Self::TypeInput{work:Some(Default::default()),source:None},GuidedKind::BeamResize=>Self::BeamResize{work:Some(Default::default())}"],
];
const dispatch = [
  ["work,..", "work.as_ref().is_some_and(IfcTypeInputSourceWork::original_request_received)", "work", "work.as_ref().is_some_and(BeamResizeStageProducer::received)"],
  ["source,..", "source.is_some()", "work", "work.as_ref().is_some_and(|producer|producer.body().is_some())"],
  ["work,source", `if let Some(source)=source{source.context_matches(window,locale)}else{${work}.context_matches(window,locale)}`, "work", `${work}.context_matches(window,locale)`],
  ["work,..", `${mutate}.receive(request,snapshot,revision,cx)`, "work", `${mutate}.receive(request,cx)`],
  ["work,..", `${mutate}.advance(owner,revision,cx)`, "work", `${mutate}.advance(owner,snapshot,revision,instance,view.window_id.as_deref(),view.locale,cx)`],
  ["work,source", `${mutate}.take(source,cx)`, "..", "Err(invalid().into())"],
  ["source,..", "body.demand(source.as_ref().ok_or_else(invalid)?)", "work", `body.demand(${work}.body().ok_or_else(invalid)?)`],
  ["source,..", "build_body(source.as_ref().ok_or_else(invalid)?,body,output,cx)", "work", `build_body(${work}.body().ok_or_else(invalid)?,body,output,cx)`],
  ["work,source", "work.is_none()&&source.is_none()", "work", "work.is_none()"],
];
for (const [typeFields, current, beamFields, beam] of dispatch) {
  const prior = `Self::TypeInput{${typeFields}}=>${current}`;
  changes.push([prior, `${prior},Self::BeamResize{${beamFields}}=>${beam}`]);
}
changes.push(
  ["owner:&std::sync::Arc<IfcSnapshot>,snapshot:&IfcSnapshot,revision:[u8;32],cx", "owner:&std::sync::Arc<IfcSnapshot>,snapshot:&IfcSnapshot,revision:[u8;32],instance:u32,view:&semio_plugin::ViewModel,cx"],
  [`if let GuidedProducer::TypeInput{work,..}=&self.producer{let child=${work}.demands()?;`, `let child=match &self.producer{GuidedProducer::Template{..}=>None,GuidedProducer::TypeInput{work,..}=>Some(${work}.demands()?),GuidedProducer::BeamResize{work}=>Some(${work}.demands()?)};if let Some(child)=child{`],
  ["doc:&ArtifactView<'_,IfcSnapshot>,revision:[u8;32],view:", "doc:&ArtifactView<'_,IfcSnapshot>,revision:[u8;32],instance:u32,view:"],
  ["self.producer.advance(source,doc.snapshot,revision,cx)?", "self.producer.advance(source,doc.snapshot,revision,instance,view,cx)?"],
  ["return self.retirement.next_owner_demands::<IfcPreparedTypeInputSource>(true,&None,body);}}", "return self.retirement.next_owner_demands::<IfcPreparedTypeInputSource>(true,&None,body);}}\n            GuidedProducer::BeamResize{work}=>{if work.is_some(){return self.retirement.next_owner_demands::<BeamResizeStageProducer>(true,&None,body);}}"],
  ['"Guided type input source omitted its owner");}}', '"Guided type input source omitted its owner");}}\n            GuidedProducer::BeamResize{work}=>{if work.is_some(){return owned_step(self.retirement.begin_granted(work,effect),"Guided beam resize omitted its owner");}}'],
  ["GuidedProducer::TypeInput{work:Some(work),..}=>work.close_work(body),_=>", "GuidedProducer::TypeInput{work:Some(work),..}=>work.close_work(body),GuidedProducer::BeamResize{work:Some(work)}=>work.close_work(body),_=>"],
);
patch("guided-work.rs", changes);
patch("render-work.rs", [
  [".render(source,doc,binding.revision,view,cx);", ".render(source,doc,binding.revision,operation.app_instance_id,view,cx);"],
]);
const modules = [
  ["beam_resize", "beam-resize.rs"],
  ["beam_affine", "beam-affine.rs"],
  ["beam_resize_body", "beam-resize-body.rs"],
  ["beam_resize_command_input", "beam-resize-command-input.rs"],
  ["beam_resize_factory", "beam-resize-factory.rs"],
  ["beam_resize_launch", "beam-resize-launch.rs"],
  ["beam_resize_preview", "beam-resize-preview.rs"],
  ["beam_resize_stage_build", "beam-resize-stage-build.rs"],
  ["beam_resize_stage_input", "beam-resize-stage-input.rs"],
  ["beam_resize_stage_owner", "beam-resize-stage-owner.rs"],
  ["beam_resize_stage_producer", "beam-resize-stage-producer.rs"],
  ["beam_resize_work", "beam-resize-work.rs"],
];
const anchorModule = '#[path = "name-cas.rs"]\nmod name_cas;';
patch("🦀️.rs", [
  [anchorModule, [anchorModule, ...modules.map(([name, file]) => `#[path = "${file}"]\nmod ${name};`)].join("\n\n")],
  ["    EditSelectedName { application: DslValue },", "    EditSelectedName { application: DslValue },\n    ResizeRectangularBeam { application: DslValue },"],
  ["        name_cas::ACTION,", "        name_cas::ACTION,\n        beam_resize::ACTION,"],
  ["        proofs.push(name_cas::factory::proof());", "        proofs.push(name_cas::factory::proof());\n        proofs.push(beam_resize_factory::proof());"],
  ["        name_cas::factory::register(registry)", "        name_cas::factory::register(registry)?;\n        beam_resize_factory::register(registry)"],
  ["        template_factory::build(request, output, cx)", "        if request.as_ref().is_some_and(|request| request.tool_id == beam_resize::ACTION) {\n            return beam_resize_factory::build(request, output, cx);\n        }\n        template_factory::build(request, output, cx)"],
  ["            Ifc4x3EditCommand::EditSelectedName { .. } => name_cas::ACTION,", "            Ifc4x3EditCommand::EditSelectedName { .. } => name_cas::ACTION,\n            Ifc4x3EditCommand::ResizeRectangularBeam { .. } => beam_resize::ACTION,"],
  ["        if action == APPLY_TEMPLATE_ACTION {", "        if action == beam_resize::ACTION {\n            return args.take().map(|application| Ifc4x3EditCommand::ResizeRectangularBeam { application }).ok_or_else(|| Fault::from(\"Beam dimension authority payload is missing\"));\n        }\n        if action == APPLY_TEMPLATE_ACTION {"],
  ['            Ifc4x3EditCommand::EditSelectedName { .. } => Err(Fault::from("Selected Name requires its retained native tool job")),', '            Ifc4x3EditCommand::EditSelectedName { .. } => Err(Fault::from("Selected Name requires its retained native tool job")),\n            Ifc4x3EditCommand::ResizeRectangularBeam { .. } => Err(Fault::from("Beam resize requires its retained native tool job")),'],
  [".window_kind_def(inspector::window_definition(false))", ".window_kind_def(beam_resize_launch::inspector_window(inspector::window_definition(false)))"],
  ['                editing::render_snapshot_details_subtree_provider_revisioned(&crate::details::Ifc4x3DetailsProvider::new(doc.snapshot), &path, revision, view_state.locale, IFC4X3_CONTROLLER, windows)', '                let details = editing::render_snapshot_details_subtree_provider_revisioned(&crate::details::Ifc4x3DetailsProvider::new(doc.snapshot), &path, revision, view_state.locale, IFC4X3_CONTROLLER, windows)?;\n                beam_resize_launch::selected_details(projection, details, view_state.locale)'],
  ["    .command(name_cas::factory::command())", "    .command(name_cas::factory::command())\n    .command(beam_resize_factory::command())"],
  ["    .action_interactive_job(name_cas::ACTION, semio_plugin::InteractiveJobClassification::Migrated)", "    .action_interactive_job(name_cas::ACTION, semio_plugin::InteractiveJobClassification::Migrated)\n    .action_interactive_job(beam_resize::ACTION, semio_plugin::InteractiveJobClassification::Migrated)"],
]);
