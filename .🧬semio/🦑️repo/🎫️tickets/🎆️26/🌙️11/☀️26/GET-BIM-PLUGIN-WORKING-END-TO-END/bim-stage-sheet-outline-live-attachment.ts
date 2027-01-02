import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),base=join(gen,"bim-sheet-request-owner-close-stage"),out=join(gen,"bim-sheet-outline-live-attachment-stage"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),bytes=await readFile(join(base,"review.json"));if(sha(bytes)!=="9b869da5b25b95f53ef1cb206b2b4e50a2ebdbe4207861d607ea2ccef070b3e4")throw Error("owner-close review changed");const parent=JSON.parse(bytes.toString()),row=parent.changes[0],before=await readFile(join(base,row.after),"utf8");if(sha(before)!==row.after)throw Error("owner source changed");
const native=String.raw`
fn same_sheet_window_authority(authority: semio_plugin::WindowConfigAuthorityIdentity, window: &str, generation: u64, revision: [u8; 32], live: Option<&semio_plugin::WindowConfigBorrow<'_>>) -> bool {
    live.is_some_and(|live| live.authority == authority && live.window_id == window && live.window_kind_id == sheet::WINDOW_KIND_ID && live.generation == generation && live.revision == revision)
}

fn sheet_live_source_matches(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, window: &str, sheet_id: &str, revision: [u8; 32], total: usize, snapshot: &ModelSnapshot, inference: &ModelInference, captured: &semio_plugin::WindowConfigSnapshot, live: Option<&semio_plugin::WindowConfigBorrow<'_>>, roster: Option<&semio_plugin::ViewModel>) -> bool {
    let Some(live) = live else { return false };
    let Some(roster) = roster else { return false };
    if roster.window_instances.len() > 64 || window.is_empty() || window.len() > 256 || sheet_id.is_empty() || sheet_id.len() > 4096 { return false; }
    let mut windows = roster.window_instances.iter().filter(|entry| entry.id == window);
    if !windows.next().is_some_and(|entry| entry.window_kind_id == sheet::WINDOW_KIND_ID) || windows.next().is_some() { return false; }
    if captured.window_id() != window || captured.window_kind_id() != sheet::WINDOW_KIND_ID || !same_sheet_window_authority(captured.authority(), window, captured.generation(), captured.revision(), Some(live)) { return false; }
    let Some(config) = live.get::<sheet::config::BimSheetWindowConfigOwner>() else { return false };
    if config.sheet != sheet_id || !snapshot.sheets.contains_key(sheet_id) { return false; }
    if !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::rendered_revision_ready(Some(owner), revision) || semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference) { return false; }
    inference.sheet_layouts.get(sheet_id).is_some_and(|layout| layout.sheet == sheet_id && layout.viewports.len() == total)
}

/// 🔏 Attaches only while an owner-lent live Sheet partition, roster and rendered inference match.
pub fn attach_sheet_outline_live(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, window: &str, sheet_id: &str, revision: [u8; 32], generation: u64, snapshot: &ModelSnapshot, inference: &ModelInference, captured: &semio_plugin::WindowConfigSnapshot, live: Option<&semio_plugin::WindowConfigBorrow<'_>>, roster: Option<&semio_plugin::ViewModel>) -> Result<SheetOutlineAttachment, semio_framework_job::OriginalTurnFailure> {
    let Some(layout) = inference.sheet_layouts.get(sheet_id) else { return Ok(SheetOutlineAttachment::Inactive) };
    let total = layout.viewports.len();
    if !sheet_live_source_matches(owner, window, sheet_id, revision, total, snapshot, inference, captured, live, roster) { return Ok(SheetOutlineAttachment::Inactive); }
    attach_sheet_outline(owner, window, sheet_id, revision, total, generation, window_stamp(captured), |_| true)
}

/// 🔎 Rechecks the attached request against owner-lent live facts for each job step.
pub fn sheet_outline_live_current(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, request: &SheetOutlineRequest, snapshot: &ModelSnapshot, inference: &ModelInference, captured: &semio_plugin::WindowConfigSnapshot, live: Option<&semio_plugin::WindowConfigBorrow<'_>>, roster: Option<&semio_plugin::ViewModel>) -> bool {
    request.window_stamp == window_stamp(captured) && sheet_outline_request_current(owner, request) && sheet_live_source_matches(owner, &request.window, &request.sheet, request.revision, request.total, snapshot, inference, captured, live, roster)
}
`;
const tests=String.raw`
    #[test]
    fn sheet_live_authority_rejects_replaced_and_revised_partition() {
        let authority = semio_plugin::WindowConfigAuthorityIdentity::issue().unwrap();
        let other = semio_plugin::WindowConfigAuthorityIdentity::issue().unwrap();
        let state = ();
        let make = |authority, generation, revision| semio_plugin::WindowConfigBorrow { authority, window_id: "w", window_kind_id: sheet::WINDOW_KIND_ID, generation, revision, state: &state };
        assert!(same_sheet_window_authority(authority, "w", 4, [7; 32], Some(&make(authority, 4, [7; 32]))));
        assert!(!same_sheet_window_authority(authority, "w", 4, [7; 32], Some(&make(other, 4, [7; 32]))));
        assert!(!same_sheet_window_authority(authority, "w", 4, [7; 32], Some(&make(authority, 5, [7; 32]))));
        assert!(!same_sheet_window_authority(authority, "w", 4, [7; 32], Some(&make(authority, 4, [8; 32]))));
        assert!(!same_sheet_window_authority(authority, "other", 4, [7; 32], Some(&make(authority, 4, [7; 32]))));
        assert!(!same_sheet_window_authority(authority, "w", 4, [7; 32], None));
    }
`;
const anchor='/// 📨 Requests an exact Sheet outline on the existing instance owner.',idx=before.indexOf('pub fn request_sheet_outline('),insert=before.lastIndexOf('\n///',idx);if(idx<0||insert<0)throw Error("request boundary missing");let s=before.slice(0,insert)+'\n'+native+before.slice(insert);const end=s.indexOf('\n}\n\n#[derive(Default)]\nstruct SectionOutlineQueue');if(end<0)throw Error("native tests boundary missing");s=s.slice(0,end)+tests+s.slice(end);const once=(text:string,needle:string,replacement:string)=>{const i=text.indexOf(needle);if(i<0||text.indexOf(needle,i+needle.length)>=0)throw Error("anchor "+needle);return text.slice(0,i)+replacement+text.slice(i+needle.length)};
s=once(s,'#[derive(semio_framework_value::RetireOwned)]\npub struct SheetOutlineRequest {','#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]\npub struct SheetOutlineWindowStamp { authority: semio_plugin::WindowConfigAuthorityIdentity, generation: u64, revision: [u8; 32] }\n\nfn window_stamp(snapshot: &semio_plugin::WindowConfigSnapshot) -> SheetOutlineWindowStamp { SheetOutlineWindowStamp { authority: snapshot.authority(), generation: snapshot.generation(), revision: snapshot.revision() } }\n\n#[derive(semio_framework_value::RetireOwned)]\npub struct SheetOutlineRequest {');
s=once(s,'    pub total: usize,\n    generation: u64,\n}', '    pub total: usize,\n    window_stamp: SheetOutlineWindowStamp,\n    generation: u64,\n}');
s=once(s,'fn request(&mut self, window: &str, sheet: &str, revision: [u8; 32], total: usize) -> SheetRequestStatus {','fn request(&mut self, window: &str, sheet: &str, revision: [u8; 32], total: usize, window_stamp: SheetOutlineWindowStamp) -> SheetRequestStatus {');
s=once(s,'request.revision == revision && request.total == total { return SheetRequestStatus::Existing; }','request.revision == revision && request.total == total && request.window_stamp == window_stamp { return SheetRequestStatus::Existing; }');
s=once(s,'sheet: sheet.to_string(), revision, total, generation }),','sheet: sheet.to_string(), revision, total, window_stamp, generation }),');
s=once(s,'fn attach(&mut self, window: &str, sheet: &str, revision: [u8; 32], total: usize, generation: u64, shown:', 'fn attach(&mut self, window: &str, sheet: &str, revision: [u8; 32], total: usize, generation: u64, window_stamp: SheetOutlineWindowStamp, shown:');
s=once(s,'request.total != total || request.generation != generation || !slot.dispatched','request.total != total || request.generation != generation || request.window_stamp != window_stamp || !slot.dispatched');
s=once(s,'pub fn request_sheet_outline(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, sheet: &str, revision: [u8; 32], total: usize) {\n    if let Some(owner) = instance { let _ = owner.with_original_mut::<GestureOwner, _>(|owner| Ok(owner.sheet_outline.request(window, sheet, revision, total))); }','pub fn request_sheet_outline(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, sheet: &str, revision: [u8; 32], total: usize, captured: &semio_plugin::WindowConfigSnapshot) {\n    if captured.window_id() != window || captured.window_kind_id() != sheet::WINDOW_KIND_ID { return; }\n    if let Some(owner) = instance { let _ = owner.with_original_mut::<GestureOwner, _>(|owner| Ok(owner.sheet_outline.request(window, sheet, revision, total, window_stamp(captured)))); }');
s=once(s,'pub fn attach_sheet_outline(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, window: &str, sheet: &str, revision: [u8; 32], total: usize, generation: u64, shown:', 'fn attach_sheet_outline(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, window: &str, sheet: &str, revision: [u8; 32], total: usize, generation: u64, window_stamp: SheetOutlineWindowStamp, shown:');
s=once(s,'owner.sheet_outline.attach(window, sheet, revision, total, generation, shown)','owner.sheet_outline.attach(window, sheet, revision, total, generation, window_stamp, shown)');
s=s.replaceAll('let mut queue = SheetOutlineRequests::default();','let mut queue = SheetOutlineRequests::default();\n        let stamp = SheetOutlineWindowStamp { authority: semio_plugin::WindowConfigAuthorityIdentity::issue().unwrap(), generation: 1, revision: [4; 32] };');
s=s.replaceAll('queue.request("w", "s", [1; 32], 8)', 'queue.request("w", "s", [1; 32], 8, stamp)').replaceAll('queue.request("w", "other", [1; 32], 8)', 'queue.request("w", "other", [1; 32], 8, stamp)');
s=s.replaceAll('8, request.generation(), |_|', '8, request.generation(), stamp, |_|').replaceAll('9, request.generation(), |_|', '9, request.generation(), stamp, |_|').replaceAll('8, request.generation() + 1, |_|', '8, request.generation() + 1, stamp, |_|');
s=once(s,'        assert!(queue.attach("other", "s", [1; 32], 8, request.generation(), stamp, |_| true).is_none());','        let replaced = SheetOutlineWindowStamp { authority: semio_plugin::WindowConfigAuthorityIdentity::issue().unwrap(), ..stamp };\n        assert!(queue.attach("w", "s", [1; 32], 8, request.generation(), replaced, |_| true).is_none());\n        assert!(queue.attach("other", "s", [1; 32], 8, request.generation(), stamp, |_| true).is_none());');
const requestBase=join(gen,"bim-sheet-outline-request-stage"),requestReview=JSON.parse(await readFile(join(requestBase,"review.json"),"utf8")),appRow=requestReview.changes.find((v:{path:string})=>v.path.endsWith("✏️editor/🖥️play-app/🦀️.rs"));if(!appRow)throw Error("app missing");let app=await readFile(join(requestBase,appRow.after),"utf8");if(sha(app)!==appRow.after)throw Error("app changed");
app=once(app,'if let (Some(window), Some(sheet), Some(revision), Some(layout)) = (view_state.window_id.as_deref(), active.as_deref(), committed, layout) {\n                    if layout.sheet == sheet { semio_s_artifact_bim_model_gestures::editor::bim::gestures::request_sheet_outline(instance, window, sheet, revision, layout.viewports.len()); }','if let (Some(window), Some(sheet), Some(revision), Some(layout), Some(captured)) = (view_state.window_id.as_deref(), active.as_deref(), committed, layout, cfg.window) {\n                    if layout.sheet == sheet { semio_s_artifact_bim_model_gestures::editor::bim::gestures::request_sheet_outline(instance, window, sheet, revision, layout.viewports.len(), captured); }');
await mkdir(out,{recursive:true});const changes=[];for(const [v,content] of [[row,s],[appRow,app]] as const){const after=sha(content);await writeFile(join(out,after),content);changes.push({path:v.path,before:v.after,after,source:"object",stage:"guest"})}const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes},null,2)+"\n";await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
