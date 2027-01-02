(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), base = gen + "bim-patch-ack-witness-stage/", review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "8bd3364d77e65b0fdbe2344a734fe4a60a2bdc2d7c0a00147ad217db33e8a82b");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, tracker = JSON.parse(review).changes.find((x) => x.path.includes("ready-patches-and-publication-acks")), uiPath = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDDB1\uFE0Fui/\uD83E\uDDE0\uFE0Fruntime/\u267B\uFE0Freconcile/\uD83E\uDDEE\uFE0Fsurface-reconciler/\uD83E\uDD80\uFE0F.rs", ui = fs.readFileSync(path.join(root, uiPath));
  let s = ui.toString();
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  s = replace(s, "    /// \uD83E\uDDEC\uFE0F Returns the retained scalar revision without cloning the retained document.", `    /// \uD83D\uDD0E\uFE0F Tests whether the current canonical document is the exact retained root of a lease.
    pub fn document_root_matches(&self, baseline: &ui_contract::UiDocumentLease) -> bool {
        self.shadow.document_root_matches(Some(baseline))
    }

    /// \uD83E\uDDEC\uFE0F Returns the retained scalar revision without cloning the retained document.`);
  let t = fs.readFileSync(base + tracker.after, "utf8");
  assert.equal(sha(t), tracker.after);
  t = replace(t, "    pub fn mark_published_ack(&self, ack: &SurfaceReconcilePublishedAck)", `    /// \uD83D\uDD0E\uFE0F Compares a retained acknowledged root with the current exact surface root.
    /// A match alone does not prove a fresh render or authorize an unchanged receipt.
    pub fn matches_issued_ack_root(&self, key: NativeCloseKey, surface: &str, ack_generation: u64, ack_revision: u64, patch_sequence: u64, current_generation: u64, baseline: &ui_contract::UiDocumentLease) -> Result<bool, &'static str> {
        if ack_generation == 0 || ack_revision == 0 || patch_sequence == 0 || current_generation <= ack_generation { return Ok(false); }
        let state = self.state.try_borrow().map_err(|_| "issued ACK comparison source is busy")?;
        if state.closing_instances.iter().flatten().any(|closing| closing.key == key) || state.ready.iter().flatten().any(|ready| ready.key == key && ready.generation == current_generation) || state.rejected.iter().flatten().any(|rejected| rejected.key == key && rejected.surface.0.as_str() == surface) { return Ok(false); }
        let Some(slot) = state.slots.iter().flatten().find(|slot| slot.key == key && slot.surface.0.as_str() == surface) else { return Ok(false) };
        if slot.cancelled || slot.pending_render || slot.producer.is_some() || slot.job.is_some() || slot.generation != current_generation || slot.issued_ack != Some((ack_generation, ack_revision, patch_sequence)) { return Ok(false); }
        let Some(reconciler) = slot.reconciler.as_ref().filter(|reconciler| reconciler.revision().0 == ack_revision && reconciler.native_resource_loans_terminal_is_empty()) else { return Ok(false) };
        Ok(reconciler.document_root_matches(baseline))
    }

    pub fn mark_published_ack(&self, ack: &SurfaceReconcilePublishedAck)`);
  const out = gen + "bim-pane-ack-root-comparison-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  const changes = [];
  for (const [target, before, value] of [[uiPath, sha(ui), s], [tracker.path, tracker.after, t]]) {
    const after = sha(value);
    fs.writeFileSync(out + after, value);
    changes.push({ path: target, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
