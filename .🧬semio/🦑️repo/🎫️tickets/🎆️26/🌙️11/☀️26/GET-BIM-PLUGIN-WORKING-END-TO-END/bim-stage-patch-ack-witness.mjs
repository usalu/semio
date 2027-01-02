(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-patch-ack-provenance-stage/", out = gen + "bim-patch-ack-witness-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "9eb32a0858e6cd4036f73d88ce40241b6bd000a0aef4bcafeb5656c3a00a626f");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, pendingPath = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\u269B\uFE0Freactor/\uD83D\uDCE8\uFE0Fpending/\uD83E\uDD80\uFE0F.rs", pending = fs.readFileSync(path.join(root, pendingPath)), selected = JSON.parse(review).changes.filter((x) => x.path.includes("ready-patches-and-publication-acks") || x.path.includes("event-dispatch/\uD83E\uDD80\uFE0F.rs"));
  assert.equal(selected.length, 2);
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  let ps = pending.toString();
  ps = replace(ps, "pub struct PendingPatchAuthority {", `/// \uD83E\uDDFE\uFE0F A borrowed proof produced only after an exact issued ACK is advanced.
#[derive(Clone, Copy)]
pub struct ConfirmedIssuedPatchAck<'a> { receipt: ActorUiPatchReceipt, surface: &'a str, generation: u64, revision: u64 }

impl<'a> ConfirmedIssuedPatchAck<'a> {
    pub fn receipt(&self) -> ActorUiPatchReceipt { self.receipt }
    pub fn surface(&self) -> &'a str { self.surface }
    pub fn generation(&self) -> u64 { self.generation }
    pub fn revision(&self) -> u64 { self.revision }
}

pub struct PendingPatchAuthority {`);
  ps = replace(ps, "    pub fn apply_issued_ack(&mut self, receipt: ActorUiPatchReceipt", `    /// \uD83D\uDEC2\uFE0F Issues evidence only when the exact issued ACK was accepted and its reconciler advanced.
    pub fn apply_issued_ack_with_evidence<'a>(&mut self, receipt: ActorUiPatchReceipt, surface: &'a str, revision: u64, admitted_bytes: usize, advance: impl FnOnce(&SurfaceReconcilePublishedAck) -> Result<(bool, bool), &'static str>) -> Result<Option<ConfirmedIssuedPatchAck<'a>>, &'static str> {
        let mut generation = None;
        let applied = self.apply_issued_ack(receipt, surface, revision, admitted_bytes, |ack| {
            let (done, advanced) = advance(ack)?;
            if done && advanced { generation = Some(ack.generation()); }
            Ok(done)
        })?;
        Ok(if applied { generation.map(|generation| ConfirmedIssuedPatchAck { receipt, surface, generation, revision }) } else { None })
    }

    pub fn apply_issued_ack(&mut self, receipt: ActorUiPatchReceipt`);
  for (const row of selected) {
    let s = fs.readFileSync(base + row.after, "utf8");
    assert.equal(sha(s), row.after);
    if (row.path.includes("ready-patches"))
      s = replace(s, `    pub fn record_issued_ack(&self, key: NativeCloseKey, surface: &str, generation: u64, revision: u64, patch_sequence: u64) -> Result<bool, &'static str> {
        if generation == 0 || revision == 0 || patch_sequence == 0 { return Ok(false); }`, `    pub fn record_issued_ack(&self, key: NativeCloseKey, evidence: &semio_plugin_reactor_lifecycle::ConfirmedIssuedPatchAck<'_>) -> Result<bool, &'static str> {
        let receipt = evidence.receipt(); let surface = evidence.surface(); let generation = evidence.generation(); let revision = evidence.revision(); let patch_sequence = receipt.patch_sequence;
        if key.lifetime() != receipt.lifetime || generation == 0 || revision == 0 || patch_sequence == 0 { return Ok(false); }`);
    else {
      s = replace(s, `                let mut advanced = None;
                let applied = with_pending_patches(|pending| pending.borrow_mut().apply_issued_ack(receipt, &surface, revision, semio_ui_runtime::SURFACE_RECONCILE_PAGE_BYTES, |ack| PATCHES.with(|patches| {
                    let verdict = patches.mark_published_ack_with_verdict(ack)?;
                    if verdict == semio_plugin_reactor_patches::PublishedAckVerdict::Advanced { advanced = Some(ack.generation()); }
                    Ok(verdict != semio_plugin_reactor_patches::PublishedAckVerdict::Pending)
                }))).map_err(|reason| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.patch-ack-authority"), reason))?;
                if let (true, Some(generation), Ok(key)) = (applied, advanced, runtime.live_instance_key(receipt.lifetime.instance_id)) {`, `                let evidence = with_pending_patches(|pending| pending.borrow_mut().apply_issued_ack_with_evidence(receipt, &surface, revision, semio_ui_runtime::SURFACE_RECONCILE_PAGE_BYTES, |ack| PATCHES.with(|patches| {
                    let verdict = patches.mark_published_ack_with_verdict(ack)?;
                    Ok((verdict != semio_plugin_reactor_patches::PublishedAckVerdict::Pending, verdict == semio_plugin_reactor_patches::PublishedAckVerdict::Advanced))
                }))).map_err(|reason| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.patch-ack-authority"), reason))?;
                if let (Some(evidence), Ok(key)) = (evidence, runtime.live_instance_key(receipt.lifetime.instance_id)) {`);
      s = replace(s, "patches.record_issued_ack(key, &surface, generation, revision, receipt.patch_sequence)", "patches.record_issued_ack(key, &evidence)");
    }
    const after = sha(s);
    fs.writeFileSync(out + after, s);
    changes.push({ path: row.path, before: row.after, after, source: "object", stage: "host" });
  }
  const testPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📨️pending/🧪️tests/🩹️receipt/🦀️.rs";
  const testOriginal = fs.readFileSync(path.join(root,testPath));
  const testSource = testOriginal.toString() + "\n#[test]\nfn external_or_unmatched_ack_never_mints_reconcile_witness() {\n    let fixture: serde_json::Value = serde_json::from_str(include_str!(\"../🧫️fixtures/🩹️receipt.json\")).unwrap();\n    let mut pending = PendingPatchAuthority::new();\n    pending.push_external(patch(&fixture[\"issued\"])).unwrap();\n    let patch = take(&mut pending);\n    let issued = receipt(&fixture[\"issued\"]);\n    pending.stage_emission(issued, std::iter::once(&patch)).unwrap();\n    pending.commit_emission();\n    let foreign = ActorUiPatchReceipt { patch_sequence: issued.patch_sequence + 1, ..issued };\n    assert!(pending.apply_issued_ack_with_evidence(foreign, &patch.surface.0, patch.revision.0, 65536, |_| unreachable!()).unwrap().is_none());\n    assert!(pending.apply_issued_ack_with_evidence(issued, &patch.surface.0, patch.revision.0, 65536, |_| unreachable!()).unwrap().is_none());\n    close(&mut pending);\n}\n";
  const testAfter = sha(testSource); fs.writeFileSync(out+testAfter,testSource);
  changes.push({path:testPath,before:sha(testOriginal),after:testAfter,source:"object",stage:"host"});
  const after = sha(ps);
  fs.writeFileSync(out + after, ps);
  changes.push({ path: pendingPath, before: sha(pending), after, source: "object", stage: "host" });
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
