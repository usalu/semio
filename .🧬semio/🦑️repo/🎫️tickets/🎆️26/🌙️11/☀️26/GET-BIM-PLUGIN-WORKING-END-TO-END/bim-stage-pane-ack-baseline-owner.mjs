(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-pane-reconcile-completion-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "a46ba0071f765754c2ac7182fd6530d97bbc5b915c80eea1e38ba625af0fa96a");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, row = JSON.parse(review).changes.find((x) => x.path.includes("ready-patches-and-publication-acks"));
  let source = fs.readFileSync(base + row.after, "utf8");
  assert.equal(sha(source), row.after);
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  source = replace(source, "impl PatchTracker {", `/// \uD83E\uDDF7\uFE0F A retained, issued-ACK baseline and its exact immutable document root.
pub struct PaneAcknowledgedBaseline {
    key: NativeCloseKey,
    generation: u64,
    revision: u64,
    patch_sequence: u64,
    lease: Option<ui_contract::UiDocumentLease>,
}

impl PaneAcknowledgedBaseline {
    /// \uD83E\uDDF9\uFE0F Retires the retained alias under the caller's original grant.
    pub fn close_step(&mut self, items: usize, bytes: usize) -> Result<bool, &'static str> {
        if let Some(lease) = self.lease.as_mut() { if !lease.close_read_step_with_grant(items, bytes)?.complete { return Ok(false); } }
        self.lease = None;
        Ok(true)
    }
}

impl PatchTracker {
    /// \uD83D\uDCE6\uFE0F Captures a confirmed baseline as one owned, explicitly retired authority.
    pub fn capture_issued_ack_baseline(&self, key: NativeCloseKey, surface: &str, generation: u64, revision: u64, patch_sequence: u64, target: &mut Option<PaneAcknowledgedBaseline>, admitted_bytes: usize) -> Result<bool, &'static str> {
        if target.is_some() { return Ok(false); }
        let Some(remaining) = admitted_bytes.checked_sub(std::mem::size_of::<PaneAcknowledgedBaseline>()) else { return Ok(false) };
        let mut lease = None;
        if !self.capture_issued_ack_document(key, surface, generation, revision, patch_sequence, &mut lease, remaining)? { return Ok(false); }
        let Some(lease) = lease else { return Err("issued ACK capture lost its document lease") };
        *target = Some(PaneAcknowledgedBaseline { key, generation, revision, patch_sequence, lease: Some(lease) });
        Ok(true)
    }

    /// \uD83D\uDD0E\uFE0F Compares a retained ACK baseline with a completed later reconcile root.
    /// This is not a challenged refresh receipt; the caller must bind the generation to its refresh owner.
    pub fn matches_issued_ack_baseline(&self, key: NativeCloseKey, surface: &str, current_generation: u64, baseline: &PaneAcknowledgedBaseline) -> Result<bool, &'static str> {
        if baseline.key != key { return Ok(false); }
        let Some(lease) = baseline.lease.as_ref() else { return Ok(false) };
        self.matches_issued_ack_root(key, surface, baseline.generation, baseline.revision, baseline.patch_sequence, current_generation, lease)
    }
`);
  const rootPath = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\u269B\uFE0Freactor/\uD83E\uDE79\uFE0Fpatches/\uD83E\uDD80\uFE0F.rs", rootSource = fs.readFileSync(path.join(root, rootPath));
  let patchRoot = replace(rootSource.toString(), "pub use ready_patches_and_publication_acks::{ready_output_is_admissible, PublishedAckVerdict};", "pub use ready_patches_and_publication_acks::{ready_output_is_admissible, PaneAcknowledgedBaseline, PublishedAckVerdict};");
  const out = gen + "bim-pane-ack-baseline-owner-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const [target, before, value] of [[row.path, row.after, source], [rootPath, sha(rootSource), patchRoot]]) {
    const after = sha(value);
    fs.writeFileSync(out + after, value);
    changes.push({ path: target, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
