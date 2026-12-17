/** 📂 Stages the root Add Layer picker under its retained command source. */
import {createTwoFilesPatch} from "diff";
const path="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧾️bounded-commands/🦀️.rs";
const before=await Bun.file(path).text();
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor: "+a);return s.replace(a,b);};
let s=before;
s=replace(s,`    fn work_demands(&self, _input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<DrawingPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })`,`    fn work_demands(&self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<DrawingPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if input.operation.app_instance_id != 0 && matches!(input.command, DrawingCommand::AddLayer(value) if value.kind == "image") { return Ok(semio_framework_value::RetirementDemand { copy_bytes: 8192, capacity_bytes: 4096, depth: 2, ..Default::default() }); }
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })`);
s=replace(s,`        let original: Result<_, Fault> = (|| {
        use semio_plugin::retained_command::ArtifactCommandWorkStep;`,`        if input.operation.app_instance_id != 0 && matches!(input.command, DrawingCommand::AddLayer(value) if value.kind == "image") {
            use semio_plugin::original_media::{OriginalMediaLoan, RawMediaIntent, ORIGINAL_MEDIA_COMMAND_KIND, RAW_MEDIA_BYTES, issue::issue_args};
            use semio_framework_value::retained_clone::RetainedCloneProgress;
            use semio_plugin::retained_command::ArtifactCommandWorkStep;
            if self.completed { return Err(Fault::from("drawing-window-work-terminal").into()); }
            let charge=RetainedCloneProgress{copied_items:4,copied_bytes:8192,retained_capacity_bytes:4096,..Default::default()};
            if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining()<1030 || cx.retained_grant().maximum_depth<2 || !charge.fits(cx.retained_grant()) { return Ok(ArtifactCommandWorkStep::Pending{stage:"picker-admission",preview:b""}); }
            let operation=input.operation;
            let loan=OriginalMediaLoan{operation_id:operation.operation_id,generation:operation.generation,instance_id:operation.app_instance_id,document_id:&operation.parent_document_id,base_revision:&operation.canonical_base_revision};
            let mut intent=None;
            if !RawMediaIntent::issue(loan,[0;8],ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES,&mut intent,cx)? { return Ok(ArtifactCommandWorkStep::Pending{stage:"picker-admission",preview:b""}); }
            let args=issue_args(intent.as_ref().expect("admitted image picker"),cx)?.ok_or_else(||Fault::from("Image picker exhausted its reserved emission grant"))?;
            let accept="image/png,image/jpeg,.png,.jpg,.jpeg".to_owned();
            let import_action="importImage".to_owned();
            let lexical=accept.capacity()+import_action.capacity();
            let emit=Emit::effect(semio_plugin::Effect::RequestFileOpen{req:semio_plugin::RequestId(0x4452494d),accept,read_as:None,import_action,multiple:false,args:Some(args),max_file_bytes:Some(RAW_MEDIA_BYTES as u32)});
            let emission=lexical+emit.effects.capacity()*size_of::<semio_plugin::Effect>();
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:emission,retained_capacity_bytes:emission,..Default::default()})?;
            cx.consume_fuel(1);self.completed=true;
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        let original: Result<_, Fault> = (|| {
        use semio_plugin::retained_command::ArtifactCommandWorkStep;`);
await Bun.write(new URL("image-root-picker-candidate.patch",import.meta.url),createTwoFilesPatch("a/"+path,"b/"+path,before,s,"","",{context:3}));
console.log("staged root picker; requires both PNG and JPEG reserved workers");
