import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),base=join(gen,"bim-sheet-outline-request-stage"),out=join(gen,"bim-sheet-request-owner-close-stage"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),bytes=await readFile(join(base,"review.json"));if(sha(bytes)!=="533c951489011364a05dae98c3dabd756a21b95fd0bf0e04131cef289c8a03d3")throw Error("request review changed");const parent=JSON.parse(bytes.toString()),row=parent.changes.find((v:{path:string})=>v.path.endsWith("🧵️gestures/🦀️.rs"));if(!row)throw Error("owner absent");let s=await readFile(join(base,row.after),"utf8");if(sha(s)!==row.after)throw Error("owner changed");const once=(text:string,needle:string,replacement:string)=>{const i=text.indexOf(needle);if(i<0||text.indexOf(needle,i+needle.length)>=0)throw Error("anchor "+needle);return text.slice(0,i)+replacement+text.slice(i+needle.length)};
s=once(s,'pub struct SheetOutlineRequest {','#[derive(semio_framework_value::RetireOwned)]\npub struct SheetOutlineRequest {');s=once(s,'    generation: u64,\n    cancelled: std::sync::atomic::AtomicBool,\n}\n\nimpl SheetOutlineRequest {','    generation: u64,\n}\n\nimpl SheetOutlineRequest {');s=once(s,'    fn cancel(&self) { self.cancelled.store(true, std::sync::atomic::Ordering::Release); }\n    fn cancelled(&self) -> bool { self.cancelled.load(std::sync::atomic::Ordering::Acquire) }\n','');s=once(s,'struct SheetOutlineSlot { request: Arc<SheetOutlineRequest>, dispatched: bool, attached: bool }','struct SheetOutlineSlot { request: Arc<SheetOutlineRequest>, dispatched: bool, attached: bool, cancelled: bool }\ntype SheetRequestLease = semio_framework_value::retirement::arc_custody::ArcLease<SheetOutlineRequest>;');s=once(s,'struct SheetOutlineRequests { generation: u64, slot: Option<SheetOutlineSlot> }','struct SheetOutlineRequests { generation: u64, slot: Option<SheetOutlineSlot>, retired: Option<SheetRequestLease>, close: semio_framework_value::retained_clone::RetainedCloneClose }');s=once(s,'        if let Some(slot) = &self.slot {\n            let request = &slot.request;\n            if !request.cancelled() && request.window == window && request.sheet == sheet && request.revision == revision && request.total == total { return SheetRequestStatus::Existing; }\n            request.cancel();\n            return SheetRequestStatus::Retiring;\n        }','        if let Some(slot) = &mut self.slot {\n            let request = &slot.request;\n            if !slot.cancelled && request.window == window && request.sheet == sheet && request.revision == revision && request.total == total { return SheetRequestStatus::Existing; }\n            slot.cancelled = true;\n            return SheetRequestStatus::Retiring;\n        }\n        if !self.retirement_empty() { return SheetRequestStatus::Retiring; }');s=once(s,'generation, cancelled: Default::default() }), dispatched: false, attached: false','generation }), dispatched: false, attached: false, cancelled: false');s=once(s,'        if slot.request.cancelled() { return None; }\n        if slot.request.revision != revision || !shown(&slot.request.window) { slot.request.cancel(); return None; }','        if slot.cancelled { return None; }\n        if slot.request.revision != revision || !shown(&slot.request.window) { slot.cancelled = true; return None; }');s=once(s,'        if request.cancelled() || request.window != window','        if slot.cancelled || request.window != window');s=once(s,'        if !shown(window) { request.cancel(); return None; }','        if !shown(window) { slot.cancelled = true; return None; }');
const native=String.raw`
    fn current(&self, request: &SheetOutlineRequest) -> bool {
        self.slot.as_ref().is_some_and(|slot| !slot.cancelled && slot.attached && std::ptr::eq(slot.request.as_ref(), request))
    }

    fn cancel_window(&mut self, window: &str) {
        if let Some(slot) = self.slot.as_mut().filter(|slot| slot.request.window == window) { slot.cancelled = true; }
    }

    fn retirement_empty(&self) -> bool { self.retired.is_none() && self.close.is_empty() }
    fn is_empty(&self) -> bool { self.slot.is_none() && self.retirement_empty() }

    fn transfer_demand(&self) -> Option<semio_framework_value::RetirementDemand> {
        let slot = self.slot.as_ref()?;
        if !slot.cancelled || slot.attached || Arc::strong_count(&slot.request) != 1 || Arc::weak_count(&slot.request) != 0 || !self.retirement_empty() { return None; }
        Some(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<SheetOutlineSlot>() + std::mem::size_of::<Option<SheetRequestLease>>(), depth: 1, ..Default::default() })
    }

    fn retirement_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.retirement_empty() {
            let quote = self.slot.as_ref().filter(|slot| !slot.attached && Arc::strong_count(&slot.request) == 1 && Arc::weak_count(&slot.request) == 0).map(|_| semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<SheetOutlineSlot>() + std::mem::size_of::<Option<SheetRequestLease>>(), depth: 1, ..Default::default() });
            Ok(quote.unwrap_or_default())
        } else { self.close.next_owner_demands::<SheetRequestLease>(self.retired.is_some(), &None, body) }
    }

    fn detach_funded(&mut self, demand: semio_framework_value::RetirementDemand, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
        if self.transfer_demand() != Some(demand) || !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let slot = self.slot.take().expect("quoted Sheet request");
        self.retired = Some(SheetRequestLease::new(slot.request));
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn retire_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        use semio_framework_value::{RetirementPollExit, retained_clone::RetainedCloneStep};
        let mut work = 0;
        let result = (|| {
            if self.retirement_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !self.close.is_empty() {
                let turn = RetirementPollExit::settled(self.close.step_granted(effect.grant().maximum_copy_bytes, effect))?;
                work += turn.work;
                return turn.result.map_err(Into::into);
            }
            let turn = self.close.begin_granted(&mut self.retired, effect);
            work += turn.work;
            Ok(turn.result?.unwrap_or_else(|| RetainedCloneStep::Progress(Default::default())))
        })();
        RetirementPollExit::finish(result, work)
    }

    fn close_request(&mut self, closing: bool, cx: &mut semio_framework_job::StepContext<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<PluginLifecycleStep>, semio_plugin::PluginLifecycleFailure> {
        if closing { if let Some(slot) = &mut self.slot { slot.cancelled = true; } }
        if let Some(slot) = &self.slot {
            if !slot.cancelled { return Ok(None); }
            if slot.attached { return Ok(closing.then_some(PluginLifecycleStep::Blocked { reason: "Sheet work needs its original command close turn" })); }
            if Arc::strong_count(&slot.request) != 1 || Arc::weak_count(&slot.request) != 0 { return Ok(closing.then_some(PluginLifecycleStep::Blocked { reason: "Sheet request still has an outstanding owner" })); }
        }
        let loan = semio_plugin::app::original_lifecycle_grant(cx, grant);
        if let Some(demand) = self.transfer_demand() {
            let step = cx.with_retained_loan(loan, |cx| cx.with_original_retirement(|cx| semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| self.detach_funded(demand, effect)))).map_err(semio_plugin::PluginLifecycleFailure::from)?;
            return Ok(Some(PluginLifecycleStep::Progress(step.progress())));
        }
        if self.retirement_empty() { return Ok(None); }
        let demand = self.retirement_demand(grant.maximum_copy_bytes)?;
        let step = cx.with_retained_loan(loan, |cx| cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| self.retire_step(effect)))).map_err(semio_plugin::PluginLifecycleFailure::from)?;
        Ok(Some(PluginLifecycleStep::Progress(step.progress())))
    }
`;
const boundary=s.indexOf('pub fn request_sheet_outline('),insert=s.lastIndexOf('\n}',boundary);if(boundary<0||insert<0)throw Error("request boundary missing");s=s.slice(0,insert)+native+s.slice(insert);s=s.replaceAll('assert!(request.cancelled());','assert!(queue.slot.as_ref().unwrap().cancelled);');
s=once(s,'pub fn claim_sheet_outline(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, revision: [u8; 32], shown: impl FnOnce(&str) -> bool) -> SheetOutlineClaim {','/// 🪪 Rechecks exact owner-held attachment; the caller must also revalidate its roster and Sheet.\npub fn sheet_outline_request_current(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, request: &SheetOutlineRequest) -> bool {\n    matches!(owner.with_original_mut::<GestureOwner, _>(|owner| Ok(owner.sheet_outline.current(request))), Ok(Some(true)))\n}\n\npub fn claim_sheet_outline(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, revision: [u8; 32], shown: impl FnOnce(&str) -> bool) -> SheetOutlineClaim {');
s=once(s,'        self.section_outline.wanted.remove(window);','        self.sheet_outline.cancel_window(window);\n        self.section_outline.wanted.remove(window);');s=once(s,'        if self.section_outline.retired_rows.is_empty() {\n            Ok(self.section_outline.owner_transfer_demand())\n        } else {\n            self.section_outline.retired_rows.demand(body)\n        }','        let section = if self.section_outline.retired_rows.is_empty() { self.section_outline.owner_transfer_demand() } else { self.section_outline.retired_rows.demand(body)? };\n        let sheet = self.sheet_outline.retirement_demand(body)?;\n        Ok(semio_framework_value::RetirementDemand { copy_bytes: section.copy_bytes.max(sheet.copy_bytes), capacity_bytes: section.capacity_bytes.max(sheet.capacity_bytes), release_bytes: section.release_bytes.max(sheet.release_bytes), depth: section.depth.max(sheet.depth) })');s=once(s,'        let step = self.section_outline.close_rows(false, cx, grant)?;\n        Ok(step.unwrap_or_else(|| PluginLifecycleStep::Complete(Default::default())))','        if let Some(step) = self.section_outline.close_rows(false, cx, grant)? { return Ok(step); }\n        Ok(self.sheet_outline.close_request(false, cx, grant)?.unwrap_or_else(|| PluginLifecycleStep::Complete(Default::default())))');s=once(s,'        if let Some(step) = self.section_outline.close_rows(true, cx, grant)? { return Ok(step); }\n        self.sessions.clear();','        if let Some(step) = self.section_outline.close_rows(true, cx, grant)? { return Ok(step); }\n        if let Some(step) = self.sheet_outline.close_request(true, cx, grant)? { return Ok(step); }\n        self.sessions.clear();');s=once(s,'&& self.section_outline.retired_rows.is_empty() && self.section_outline.ready.is_empty()','&& self.section_outline.retired_rows.is_empty() && self.section_outline.ready.is_empty() && self.sheet_outline.is_empty()');
const tests=String.raw`
    #[test]
    fn sheet_request_paid_close_waits_for_alias_and_attachment() {
        use semio_framework_value::{AuthoringWallet, retained_clone::RetainedCloneGrant};
        let mut queue = SheetOutlineRequests::default();
        assert_eq!(queue.request("w", "s", [1; 32], 8), SheetRequestStatus::Queued);
        assert!(queue.retirement_demand(4096).unwrap().copy_bytes > 0);
        assert!(queue.transfer_demand().is_none());
        let request = queue.claim([1; 32], |_| true).unwrap();
        queue.cancel_window("w");
        assert!(queue.transfer_demand().is_none());
        drop(request);
        let demand = queue.transfer_demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let mut wallet = AuthoringWallet::self_funded();
        let denied = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
        if let Some(turn) = wallet.run_invoked(denied, 1, |effect| queue.detach_funded(demand, effect)).unwrap() { assert_eq!(turn.output.result.unwrap().progress().copied_items, 0); }
        assert!(queue.slot.is_some());
        let turn = wallet.run_invoked(grant, 1, |effect| queue.detach_funded(demand, effect)).unwrap().unwrap();
        assert_eq!(turn.output.result.unwrap().progress().copied_items, 1);
        for _ in 0..4096 {
            if queue.retirement_empty() { break; }
            let demand = queue.retirement_demand(4096).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let (turn, _) = wallet.run_settled(grant, 1024, |effect| queue.retire_step(effect)).unwrap().expect("funded Sheet request retirement");
            wallet.post(turn.result.unwrap().progress()).unwrap();
        }
        assert!(queue.is_empty());
        assert_eq!(queue.request("w", "s", [1; 32], 8), SheetRequestStatus::Queued);
        let request = queue.claim([1; 32], |_| true).unwrap();
        let attached = queue.attach("w", "s", [1; 32], 8, request.generation(), |_| true).unwrap();
        assert!(queue.current(&request));
        queue.cancel_window("w");
        assert!(!queue.current(&request));
        drop(attached); drop(request);
        assert!(queue.transfer_demand().is_none());
        assert!(!queue.is_empty());
    }
`;
const end=s.indexOf('\n}\n\n#[derive(Default)]\nstruct SectionOutlineQueue');if(end<0)throw Error("native tests anchor");s=s.slice(0,end)+tests+s.slice(end);await mkdir(out,{recursive:true});const after=sha(s);await writeFile(join(out,after),s);const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes:[{path:row.path,before:row.after,after,source:"object",stage:"guest"}]},null,2)+"\n";await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),after}));
