import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"pw"), out=join(gen,"pz");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("pw changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("pw postimage changed: "+r.path);
const file="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
let source=Buffer.from(images.get(file)!).toString("utf8");
const marker="fn finished(job: &mut ExportJob, snapshot: &ModelSnapshot) -> (Output, Vec<&'static str>) {";
if(source.split(marker).length!==2)throw Error("test anchor");
const addition=`
#[semio_framework_async_macros::async_test]
async fn mounted_bcf_issued_read_emits_or_cancels_and_retires() {
    use semio_framework_job::RevisionId;
    use semio_os_kernel::os_store::{SnapshotReadRegistryHandle, snapshot_read::{SnapshotRead, SnapshotReadRegistryAliasRetirement, snapshot_registry_alias_demands, snapshot_registry_alias_close_step}};
    use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
    use semio_plugin::{AppOperationContext, AppRenderOperationContext, ChildContentView, HistoryView, MountedOwnerPolicyV1};
    use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::ModelExportWork;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_view_inference;
    use std::{cell::RefCell, sync::Arc};

    for cancel_during_writer in [false, true] {
        let snapshot = Arc::new(demo());
        let registry = SnapshotReadRegistryHandle::new();
        assert!(registry.publish_authority(1, [7; 32]));
        let lease = registry.try_issue(snapshot.clone()).unwrap_or_else(|_| panic!("issuer refused original snapshot"));
        let read = SnapshotRead::new(snapshot.clone(), lease);
        let (_, lease_index, lease_generation) = read.lease_identity().expect("issued lease identity");
        let slot = RefCell::new(Some(read));
        let owner = empty_instance();
        let history = HistoryView::empty();
        let operation = AppOperationContext {
            app_instance_id: 1, parent_document_id: "bim-model".into(), operation_id: 1, generation: 1,
            canonical_base_revision: [7; 32], retained: CLOSE_STOCK, authoring_seed: String::new(),
        };
        let render = AppRenderOperationContext {
            app_instance_id: 1, base_revision: RevisionId(1), canonical_base_revision: [7; 32],
            generation: Generation(1), mounted_policy: MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
        };
        let doc = ArtifactView::with_render_context(snapshot.as_ref(), &history, ChildContentView::EMPTY, render, "bim-test", None).await
            .with_committed_render_snapshot(true);
        with_view_inference(Some(&owner), &doc, |_| ());
        let command = BimCommand::ExportModel(ExportModel { format: "bcf".into(), pressed: None });
        let config = NoConfig::default();
        let interaction = protocol::InteractionState::default();
        let hover = Default::default();
        let mut work = ModelExportWork::new("exportModel", owner.clone());
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);
        let mut family_turns = 0;
        let mut completed = false;
        let mut canceled = false;
        for _ in 0..10_000 {
            let result = caller.turn(CLOSE_GRANT, |cx| {
                let input = ArtifactCommandInputs::<EditorApp<BimModelApp>> {
                    command: &command, snapshot: snapshot.as_ref(), snapshot_owner: Some(&snapshot),
                    snapshot_read: ArtifactCommandSnapshotRead { original: Some(&slot), operation: &operation, source: Some(semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx)) },
                    config: &config, history: &history, interaction: &interaction, hover: &hover,
                    context: None, operation: &operation,
                };
                Ok(work.step(&input, cx))
            }).expect("funded mounted export turn");
            match result {
                Ok(ArtifactCommandWorkStep::Progress { stage, .. }) if ifc::STAGES.iter().any(|(family, _)| *family == stage) => {
                    family_turns += 1;
                    if cancel_during_writer && family_turns == 1 { caller.cancel().cancel().await; }
                }
                Ok(ArtifactCommandWorkStep::Progress { .. } | ArtifactCommandWorkStep::Pending { .. }) => {}
                Ok(ArtifactCommandWorkStep::Complete(output)) => {
                    assert!(!cancel_during_writer);
                    let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }] = output.effects.as_slice() else { panic!("BCF emits one download") };
                    assert!(filename.ends_with(".bcfzip"));
                    assert_eq!(mime_type, "application/zip");
                    assert_eq!(encoding.as_deref(), Some(MEDIA_EXPORT_BASE64_ENCODING));
                    let bytes = semio_framework_io_base64::base64_standard_decode(data).expect("BCF base64");
                    assert!(bytes.starts_with(b"PK\\x03\\x04"), "actual BCF zip bytes");
                    completed = true;
                    break;
                }
                Err(_) if cancel_during_writer && family_turns == 1 => { canceled = true; break; }
                _ => panic!("unexpected mounted BCF state"),
            }
        }
        assert!(family_turns > 0);
        assert_eq!((completed, canceled), (!cancel_during_writer, cancel_during_writer));
        assert!(slot.borrow().is_none(), "work transferred the exact read");
        work.begin_close();
        for _ in 0..(1 << 18) {
            if work.terminal_is_empty() { break; }
            caller.retirement_turn(CLOSE_GRANT, |cx| work.close_step(cx)).expect("funded BCF writer and read retirement");
        }
        assert!(work.terminal_is_empty(), "BCF work and issued read must close");
        close_projection(&owner, &mut caller);
        if registry.contains(lease_index, lease_generation) {
            caller.turn(CLOSE_STOCK, |cx| {
                drop(registry.try_take(lease_index, lease_generation)?);
                cx.consume_retained(semio_framework_job::RetainedCloneProgress {
                    copied_items: 1, copied_bytes: std::mem::size_of::<Arc<dyn std::any::Any + Send + Sync>>(), ..Default::default()
                })?;
                cx.consume_fuel(1);
                Ok(())
            }).expect("issuer takes the returned read");
        }
        assert!(registry.terminal_is_empty(), "issuer has no leased reads");
        let mut issuer = Some(SnapshotReadRegistryAliasRetirement::new(registry));
        while issuer.is_some() {
            caller.retirement_turn(CLOSE_STOCK, |cx| {
                let demand = snapshot_registry_alias_demands(&issuer)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| snapshot_registry_alias_close_step(&mut issuer, effect))
            }).expect("funded issuer closure");
        }
        caller.retire(CLOSE_STOCK);
    }
}
`;
source=source.replace(marker,addition+"\n"+marker);
const old=Buffer.from(before.get(file)!).toString("utf8");if(!old.endsWith("\n")||!source.endsWith("\n")||old.includes("\r")||source.includes("\r"))throw Error("line endings");
const x=old.slice(0,-1).split("\n"),y=source.slice(0,-1).split("\n");
const sec=`diff --git a/${file} b/${file}\n--- a/${file}\n+++ b/${file}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("");
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>part.startsWith(`diff --git a/${file} b/${file}\n`)?(count++,sec):part).join("");
if(count!==1)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(r.path!==file&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,fixture:files.find((r:{path:string})=>r.path===file),verified:true}));
