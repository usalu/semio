(async function main() {
  const fs = require("fs"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", completion = gen + "bim-pane-reconcile-completion-stage/", baseline = gen + "bim-pane-ack-baseline-owner-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), cb = fs.readFileSync(completion + "review.json"), bb = fs.readFileSync(baseline + "review.json");
  assert.equal(sha(cb), "a46ba0071f765754c2ac7182fd6530d97bbc5b915c80eea1e38ba625af0fa96a");
  assert.equal(sha(bb), "3dcdeb73e7a367654d8d92f9b6f0c9f9220fd150dfe367347fe49ec4703c9d8b");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const row = JSON.parse(cb).changes.find((x) => x.path.includes("\uD83C\uDFB0\uFE0Fsurface-slots-and-reconcile-grant")), root = JSON.parse(bb).changes.find((x) => x.path.endsWith("reactor/\uD83E\uDE79\uFE0Fpatches/\uD83E\uDD80\uFE0F.rs"));
  let s = fs.readFileSync(completion + row.after, "utf8"), r = fs.readFileSync(baseline + root.after, "utf8");
  assert.equal(sha(s), row.after);
  assert.equal(sha(r), root.after);
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  s = replace(s, "pub struct MountedReconcileGrant {", `/// \uD83C\uDF9F\uFE0F Exact refresh request bound to one original mounted reconcile grant.
pub struct PaneRefreshGrantToken {
    pub(super) key: NativeCloseKey,
    pub(super) generation: u64,
    pub(super) surface_index: usize,
    sequence: u64,
    epoch: u64,
    refresh_id: u64,
    window: [u8; 512],
    window_len: u16,
    kind: [u8; 512],
    kind_len: u16,
}

impl PaneRefreshGrantToken {
    /// \uD83E\uDEAA\uFE0F Checks the complete original request without allocating.
    pub fn matches_request(&self, request: &semio_framework::kernel::PaneRefreshRequest) -> bool {
        request.lifetime == self.key.lifetime() && request.transition_sequence == self.sequence && request.pane_epoch == self.epoch && request.refresh_id == self.refresh_id
            && request.window_id.as_bytes() == &self.window[..usize::from(self.window_len)] && request.window_kind_id.as_bytes() == &self.kind[..usize::from(self.kind_len)]
    }
}

pub struct MountedReconcileGrant {`);
  s = replace(s, "impl MountedReconcileGrant {", `impl MountedReconcileGrant {
    /// \uD83E\uDDF7\uFE0F Binds a validated request to this exact reserved render without issuing a result.
    pub fn capture_pane_refresh_token(&self, request: &semio_framework::kernel::PaneRefreshRequest, expected_surface: &ui_contract::SurfaceId, live: NativeCloseKey, target: &mut Option<PaneRefreshGrantToken>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if target.is_some() || !self.active || self.key != live || request.lifetime != live.lifetime() || !request.is_valid() || !matches!(&self.owner, MountedReconcileOwner::Live { .. }) { return Ok(false); }
        let Ok(state) = self.state.try_borrow() else { return Ok(false) };
        let Some(slot) = state.slots.get(self.surface_index).and_then(Option::as_ref) else { return Ok(false) };
        if slot.key != live || slot.surface != *expected_surface || slot.output_index != Some(self.output_index) || !state.unadmitted.get(self.index).and_then(Option::as_ref).is_some_and(|entry| entry.key == live && entry.generation == self.generation) { return Ok(false); }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<PaneRefreshGrantToken>(), ..Default::default() };
        let work = (request.window_id.len() as u64).saturating_add(request.window_kind_id.len() as u64).saturating_add(1);
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(work);
        let mut window = [0; 512]; window[..request.window_id.len()].copy_from_slice(request.window_id.as_bytes());
        let mut kind = [0; 512]; kind[..request.window_kind_id.len()].copy_from_slice(request.window_kind_id.as_bytes());
        *target = Some(PaneRefreshGrantToken { key: live, generation: self.generation, surface_index: self.surface_index, sequence: request.transition_sequence, epoch: request.pane_epoch, refresh_id: request.refresh_id, window, window_len: request.window_id.len() as u16, kind, kind_len: request.window_kind_id.len() as u16 });
        Ok(true)
    }
`);
  const anchor = "pub use ready_patches_and_publication_acks::{ready_output_is_admissible, PaneAcknowledgedBaseline, PublishedAckVerdict};";
  r = replace(r, anchor, anchor + `
pub use surface_slots_and_reconcile_grant::PaneRefreshGrantToken;`);
  s = s.replace("/// 🎟️ Exact mounted render reservation; the tree cannot exist before its fixed slot does.\n/// 🎟️ Exact refresh", "/// 🎟️ Exact refresh").replace("pub struct MountedReconcileGrant {", "/// 🎟️ Exact mounted render reservation; the tree cannot exist before its fixed slot does.\npub struct MountedReconcileGrant {");
  const out = gen + "bim-pane-refresh-grant-token-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const [target, before, value] of [[row.path, row.after, s], [root.path, root.after, r]]) {
    const after = sha(value);
    fs.writeFileSync(out + after, value);
    changes.push({ path: target, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
