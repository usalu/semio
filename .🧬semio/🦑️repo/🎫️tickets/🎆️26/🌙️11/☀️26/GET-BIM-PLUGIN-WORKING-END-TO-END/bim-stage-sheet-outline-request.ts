import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),base=join(gen,"bim-sheet-outline-retirement-stage"),out=join(gen,"bim-sheet-outline-request-stage"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),bytes=await readFile(join(base,"review.json"));if(sha(bytes)!=="6050dd95f1971709e7843fbedd27b259b502c859db431539d4883d0ae6535e15")throw Error("retirement review changed");const rootBytes=await readFile(join(gen,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"));if(sha(rootBytes)!=="9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69")throw Error("root review changed");const root=JSON.parse(rootBytes.toString()),find=(s:string)=>{const x=root.changes.find((v:{path:string})=>v.path.endsWith(s));if(!x)throw Error("missing "+s);return x},gesture=find("\u270F️editor/🧵️gestures/🦀️.rs"),app=find("\u270F️editor/🖥️play-app/🦀️.rs"),once=(text:string,needle:string,replacement:string)=>{const i=text.indexOf(needle);if(i<0||text.indexOf(needle,i+needle.length)>=0)throw Error("anchor "+needle);return text.slice(0,i)+replacement+text.slice(i+needle.length)};
let g=await readFile(join(gen,"sheet-objects",gesture.after),"utf8"),a=await readFile(join(gen,"sheet-objects",app.after),"utf8");if(sha(g)!==gesture.after||sha(a)!==app.after)throw Error("source changed");
const native=String.raw`
/// 🪪 Captures one internal Sheet request without lending browser input authority.
pub struct SheetOutlineRequest {
    pub window: String,
    pub sheet: String,
    pub revision: [u8; 32],
    pub total: usize,
    generation: u64,
    cancelled: std::sync::atomic::AtomicBool,
}

impl SheetOutlineRequest {
    /// 🔖 Returns the exact owner generation for typed dispatch.
    pub fn generation(&self) -> u64 { self.generation }
    fn cancel(&self) { self.cancelled.store(true, std::sync::atomic::Ordering::Release); }
    fn cancelled(&self) -> bool { self.cancelled.load(std::sync::atomic::Ordering::Acquire) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SheetRequestStatus { Queued, Existing, Retiring, Invalid }

struct SheetOutlineSlot { request: Arc<SheetOutlineRequest>, dispatched: bool, attached: bool }

#[derive(Default)]
struct SheetOutlineRequests { generation: u64, slot: Option<SheetOutlineSlot> }

impl SheetOutlineRequests {
    fn request(&mut self, window: &str, sheet: &str, revision: [u8; 32], total: usize) -> SheetRequestStatus {
        if window.is_empty() || window.len() > 256 || sheet.is_empty() || sheet.len() > 4096 { return SheetRequestStatus::Invalid; }
        if let Some(slot) = &self.slot {
            let request = &slot.request;
            if !request.cancelled() && request.window == window && request.sheet == sheet && request.revision == revision && request.total == total { return SheetRequestStatus::Existing; }
            request.cancel();
            return SheetRequestStatus::Retiring;
        }
        let Some(generation) = self.generation.checked_add(1) else { return SheetRequestStatus::Invalid };
        self.generation = generation;
        self.slot = Some(SheetOutlineSlot { request: Arc::new(SheetOutlineRequest { window: window.to_string(), sheet: sheet.to_string(), revision, total, generation, cancelled: Default::default() }), dispatched: false, attached: false });
        SheetRequestStatus::Queued
    }

    fn claim(&mut self, revision: [u8; 32], shown: impl FnOnce(&str) -> bool) -> Option<Arc<SheetOutlineRequest>> {
        let slot = self.slot.as_mut()?;
        if slot.request.cancelled() { return None; }
        if slot.request.revision != revision || !shown(&slot.request.window) { slot.request.cancel(); return None; }
        if slot.dispatched { return None; }
        slot.dispatched = true;
        Some(Arc::clone(&slot.request))
    }

    fn attach(&mut self, window: &str, sheet: &str, revision: [u8; 32], total: usize, generation: u64, shown: impl FnOnce(&str) -> bool) -> Option<Arc<SheetOutlineRequest>> {
        let slot = self.slot.as_mut()?;
        let request = &slot.request;
        if request.cancelled() || request.window != window || request.sheet != sheet || request.revision != revision || request.total != total || request.generation != generation || !slot.dispatched || slot.attached { return None; }
        if !shown(window) { request.cancel(); return None; }
        slot.attached = true;
        Some(Arc::clone(request))
    }
}

/// 📨 Requests an exact Sheet outline on the existing instance owner.
pub fn request_sheet_outline(instance: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, window: &str, sheet: &str, revision: [u8; 32], total: usize) {
    if let Some(owner) = instance { let _ = owner.with_original_mut::<GestureOwner, _>(|owner| Ok(owner.sheet_outline.request(window, sheet, revision, total))); }
}

/// 🧭 Distinguishes owner contention from an idle or exact dispatched request.
pub enum SheetOutlineClaim { Idle, Busy, Requested(Arc<SheetOutlineRequest>) }

/// 📨 Claims only the current revision and a live Sheet roster window.
pub fn claim_sheet_outline(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, revision: [u8; 32], shown: impl FnOnce(&str) -> bool) -> SheetOutlineClaim {
    match owner.with_original_mut::<GestureOwner, _>(|owner| Ok(owner.sheet_outline.claim(revision, shown))) {
        Ok(Some(Some(request))) => SheetOutlineClaim::Requested(request),
        Ok(Some(None)) => SheetOutlineClaim::Idle,
        Ok(None) => SheetOutlineClaim::Busy,
        Err(_) => SheetOutlineClaim::Idle,
    }
}

/// 🔏 Identifies exact typed job attachment without accepting foreign generations.
pub enum SheetOutlineAttachment { Busy, Inactive, Attached(Arc<SheetOutlineRequest>) }

/// 📎 Attaches one issued request after a fresh owner and roster check.
pub fn attach_sheet_outline(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, window: &str, sheet: &str, revision: [u8; 32], total: usize, generation: u64, shown: impl FnOnce(&str) -> bool) -> Result<SheetOutlineAttachment, semio_framework_job::OriginalTurnFailure> {
    let attached = owner.with_original_mut::<GestureOwner, _>(|owner| Ok(owner.sheet_outline.attach(window, sheet, revision, total, generation, shown)))?;
    Ok(match attached { None => SheetOutlineAttachment::Busy, Some(None) => SheetOutlineAttachment::Inactive, Some(Some(request)) => SheetOutlineAttachment::Attached(request) })
}
`;
const tests=String.raw`
#[cfg(test)]
mod sheet_outline_request_tests {
    use super::*;

    #[test]
    fn sheet_outline_request_deduplicates_and_retains_cancelled() {
        let mut queue = SheetOutlineRequests::default();
        assert_eq!(queue.request("w", "s", [1; 32], 8), SheetRequestStatus::Queued);
        assert_eq!(queue.request("w", "s", [1; 32], 8), SheetRequestStatus::Existing);
        let request = queue.claim([1; 32], |window| window == "w").unwrap();
        assert!(queue.claim([1; 32], |_| true).is_none());
        assert!(queue.attach("w", "s", [1; 32], 8, request.generation(), |_| true).is_some());
        assert!(queue.attach("w", "s", [1; 32], 8, request.generation(), |_| true).is_none());
        assert_eq!(queue.request("w", "other", [1; 32], 8), SheetRequestStatus::Retiring);
        assert!(request.cancelled());
        assert_eq!(queue.request("w", "other", [1; 32], 8), SheetRequestStatus::Retiring);
        assert!(queue.slot.is_some());
    }

    #[test]
    fn sheet_outline_request_identity_and_roster_are_exact() {
        let mut queue = SheetOutlineRequests::default();
        assert_eq!(queue.request("w", "s", [1; 32], 8), SheetRequestStatus::Queued);
        let request = queue.claim([1; 32], |_| true).unwrap();
        assert!(queue.attach("other", "s", [1; 32], 8, request.generation(), |_| true).is_none());
        assert!(queue.attach("w", "s", [2; 32], 8, request.generation(), |_| true).is_none());
        assert!(queue.attach("w", "s", [1; 32], 9, request.generation(), |_| true).is_none());
        assert!(queue.attach("w", "s", [1; 32], 8, request.generation() + 1, |_| true).is_none());
        assert!(queue.attach("w", "s", [1; 32], 8, request.generation(), |_| false).is_none());
        assert!(request.cancelled());
        assert!(queue.attach("w", "s", [1; 32], 8, request.generation(), |_| true).is_none());
    }
}
`;
g=once(g,'    section_outline: SectionOutlineQueue,','    section_outline: SectionOutlineQueue,\n    sheet_outline: SheetOutlineRequests,');const insert=g.indexOf('struct SectionOutlineQueue {');const pos=g.lastIndexOf('#[derive(Default)]',insert);if(insert<0||pos<0)throw Error("section anchor");g=g.slice(0,pos)+native+tests+'\n'+g.slice(pos);
a=once(a,'//#region 🔖️BimModelApp','const SHEET_OUTLINE_PREPARE_ENABLED: bool = false;\n\n//#region 🔖️BimModelApp');a=once(a,'            let committed = operation.as_ref().map(|value| value.canonical_base_revision);','            let committed = operation.as_ref().map(|value| value.canonical_base_revision);\n            if SHEET_OUTLINE_PREPARE_ENABLED {\n                if let (Some(window), Some(sheet), Some(revision), Some(layout)) = (view_state.window_id.as_deref(), active.as_deref(), committed, layout) {\n                    if layout.sheet == sheet { semio_s_artifact_bim_model_gestures::editor::bim::gestures::request_sheet_outline(instance, window, sheet, revision, layout.viewports.len()); }\n                }\n            }');
a=once(a,'        if !claim_background(Some(owner), doc.render_operation().canonical_base_revision)', '        if SHEET_OUTLINE_PREPARE_ENABLED {\n            if let Some(roster) = view {\n                use semio_s_artifact_bim_model_gestures::editor::bim::gestures::{claim_sheet_outline, SheetOutlineClaim};\n                match claim_sheet_outline(owner, doc.render_operation().canonical_base_revision, |window| roster.window_instances.iter().any(|entry| entry.id == window && entry.window_kind_id == semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID)) {\n                    SheetOutlineClaim::Requested(request) => {\n                        let args = DslValue::object([("window".to_string(), DslValue::String(request.window.clone())), ("windowId".to_string(), DslValue::String(request.window.clone())), ("sheet".to_string(), DslValue::String(request.sheet.clone())), ("generation".to_string(), DslValue::String(request.generation().to_string()))]);\n                        return vec![semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: "prepareSheetOutline".into(), args: Some(args), delay_ms: 0 }];\n                    }\n                    SheetOutlineClaim::Busy => analyse_model::reask(doc.render_operation().app_instance_id),\n                    SheetOutlineClaim::Idle => {}\n                }\n            }\n        }\n        if !claim_background(Some(owner), doc.render_operation().canonical_base_revision)');
await mkdir(out,{recursive:true});const changes=[];for(const [row,content] of [[gesture,g],[app,a]] as const){const after=sha(content);await writeFile(join(out,after),content);changes.push({path:row.path,before:row.after,after,source:"object",stage:"guest"})}const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes},null,2)+"\n";await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
