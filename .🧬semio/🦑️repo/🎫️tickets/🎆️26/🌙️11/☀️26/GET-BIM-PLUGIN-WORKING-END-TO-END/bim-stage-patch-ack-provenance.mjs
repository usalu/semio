(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), parent = fs.readFileSync(gen + "schedule-outline-disabled-worker-terminal/review.json");
  assert.equal(sha(parent), "e4f9d462fd64140c30a1645ea98c873b7257d9ac7287dd7c173fbdd19d83ba21");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, base = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\u269B\uFE0Freactor/", files = [base + "\uD83E\uDE79\uFE0Fpatches/\uD83C\uDFB0\uFE0Fsurface-slots-and-reconcile-grant/\uD83E\uDD80\uFE0F.rs", base + "\uD83E\uDE79\uFE0Fpatches/\uD83D\uDEAA\uFE0Ftracker-admission-and-reservation/\uD83E\uDD80\uFE0F.rs", base + "\uD83E\uDE79\uFE0Fpatches/\uD83D\uDCEC\uFE0Fready-patches-and-publication-acks/\uD83E\uDD80\uFE0F.rs", base + "\uD83D\uDD04\uFE0Fturn/\uD83D\uDCE8\uFE0Fevent-dispatch/\uD83E\uDD80\uFE0F.rs", base + "\uD83E\uDE79\uFE0Fpatches/\uD83E\uDDEA\uFE0Ftests/\uD83D\uDD2C\uFE0Funit/\uD83C\uDF2A\uFE0Fstale-generation-resize-and-terminal-saturation/\uD83E\uDD80\uFE0F.rs", base + "\uD83E\uDE79\uFE0Fpatches/\uD83E\uDDEA\uFE0Ftests/\uD83D\uDD2C\uFE0Funit/\uD83D\uDD14\uFE0Fobsolete-feedback-acks-and-reservation-cap/\uD83E\uDD80\uFE0F.rs", base + "\uD83E\uDE79\uFE0Fpatches/\uD83E\uDDEA\uFE0Ftests/\uD83D\uDD2C\uFE0Funit/\u267E\uFE0Fgeneration-exhaustion-and-abandoned-jobs/\uD83E\uDD80\uFE0F.rs"], out = gen + "bim-patch-ack-provenance-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const target of files) {
    assert(!JSON.parse(parent).changes.some((x) => x.path === target));
    const original = fs.readFileSync(path.join(root, target));
    let s = original.toString();
    const replace = (a, b) => {
      assert.equal(s.split(a).length, 2, a);
      s = s.replace(a, b);
    };
    if (target.includes("\uD83C\uDFB0\uFE0Fsurface-slots"))
      replace("    pub(super) acknowledged_revision: ui_contract::UiRevision,", `    pub(super) acknowledged_revision: ui_contract::UiRevision,
    pub(super) issued_ack: Option<(u64, u64, u64)>,`);
    else if (target.includes("tracker-admission") || target.includes("\uD83E\uDDEA\uFE0Ftests/")) {
      const count = s.split("acknowledged_revision: ui_contract::UiRevision::default(),").length - 1;
      assert(count >= 1);
      s = s.replaceAll("acknowledged_revision: ui_contract::UiRevision::default(),", "acknowledged_revision: ui_contract::UiRevision::default(), issued_ack: None,");
    } else if (target.includes("ready-patches"))
      replace("    pub fn mark_published_ack(&self, ack: &SurfaceReconcilePublishedAck)", `    /// \uD83E\uDDFE\uFE0F Retains only a confirmed issued ACK after the pending owner accepted it.
    pub fn record_issued_ack(&self, key: NativeCloseKey, surface: &str, generation: u64, revision: u64, patch_sequence: u64) -> Result<bool, &'static str> {
        if generation == 0 || revision == 0 || patch_sequence == 0 { return Ok(false); }
        let mut state = self.state.try_borrow_mut().map_err(|_| "issued ACK target is busy")?;
        let Some(slot) = state.slots.iter_mut().flatten().find(|slot| slot.key == key && slot.surface.0.as_str() == surface) else { return Ok(false) };
        if slot.generation != generation || slot.acknowledged_revision.0 != revision || slot.reconciler.as_ref().is_none_or(|reconciler| reconciler.revision().0 != revision) { return Ok(false); }
        slot.issued_ack = Some((generation, revision, patch_sequence));
        Ok(true)
    }

    /// \uD83D\uDCF8\uFE0F Aliases only the current issued-ACK baseline under the exact live allocation key.
    pub fn capture_issued_ack_document(&self, key: NativeCloseKey, surface: &str, generation: u64, revision: u64, patch_sequence: u64, target: &mut Option<ui_contract::UiDocumentLease>, admitted_bytes: usize) -> Result<bool, &'static str> {
        if target.is_some() || generation == 0 || revision == 0 || patch_sequence == 0 { return Ok(false); }
        let state = self.state.try_borrow().map_err(|_| "issued ACK source is busy")?;
        if state.closing_instances.iter().flatten().any(|closing| closing.key == key) || state.ready.iter().flatten().any(|ready| ready.key == key && ready.generation == generation) || state.rejected.iter().flatten().any(|rejected| rejected.key == key && rejected.surface.0.as_str() == surface) { return Ok(false); }
        let Some(slot) = state.slots.iter().flatten().find(|slot| slot.key == key && slot.surface.0.as_str() == surface) else { return Ok(false) };
        if slot.cancelled || slot.pending_render || slot.producer.is_some() || slot.job.is_some() || slot.generation != generation || slot.issued_ack != Some((generation, revision, patch_sequence)) || slot.acknowledged_revision.0 != revision { return Ok(false); }
        let Some(reconciler) = slot.reconciler.as_ref().filter(|reconciler| reconciler.revision().0 == revision && reconciler.native_resource_loans_terminal_is_empty()) else { return Ok(false) };
        reconciler.capture_document(target, admitted_bytes).map_err(|_| "issued ACK document capture failed")
    }

    pub fn mark_published_ack(&self, ack: &SurfaceReconcilePublishedAck)`);
    else if (target.includes("event-dispatch"))
      replace(`                with_pending_patches(|pending| pending.borrow_mut().apply_issued_ack(receipt, &surface, revision, semio_ui_runtime::SURFACE_RECONCILE_PAGE_BYTES, |ack| PATCHES.with(|patches| patches.mark_published_ack(ack))))
                    .map_err(|reason| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.patch-ack-authority"), reason))?;`, `                let mut advanced = None;
                let applied = with_pending_patches(|pending| pending.borrow_mut().apply_issued_ack(receipt, &surface, revision, semio_ui_runtime::SURFACE_RECONCILE_PAGE_BYTES, |ack| PATCHES.with(|patches| {
                    let verdict = patches.mark_published_ack_with_verdict(ack)?;
                    if verdict == semio_plugin_reactor_patches::PublishedAckVerdict::Advanced { advanced = Some(ack.generation()); }
                    Ok(verdict != semio_plugin_reactor_patches::PublishedAckVerdict::Pending)
                }))).map_err(|reason| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.patch-ack-authority"), reason))?;
                if let (true, Some(generation), Ok(key)) = (applied, advanced, runtime.live_instance_key(receipt.lifetime.instance_id)) {
                    let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<(u64,u64,u64)>>(), ..Default::default() };
                    if key.lifetime() == receipt.lifetime && !cx.is_cancelled() && !cx.should_yield() && cx.fuel_remaining() >= 1 && progress.fits(cx.retained_grant()) {
                        cx.consume_retained(progress)?; cx.consume_fuel(1);
                        let _ = PATCHES.with(|patches| patches.record_issued_ack(key, &surface, generation, revision, receipt.patch_sequence));
                    }
                }`);
    const after = sha(s);
    fs.writeFileSync(out + after, s);
    changes.push({ path: target, before: sha(original), after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes: changes.length }));
})();
