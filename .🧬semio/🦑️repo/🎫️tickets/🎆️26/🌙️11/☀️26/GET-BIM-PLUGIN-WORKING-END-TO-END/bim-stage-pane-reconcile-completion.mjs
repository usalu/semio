(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), ack = gen + "bim-patch-ack-provenance-stage/", compare = gen + "bim-pane-ack-root-comparison-stage/", a = fs.readFileSync(ack + "review.json"), c = fs.readFileSync(compare + "review.json");
  assert.equal(sha(a), "9eb32a0858e6cd4036f73d88ce40241b6bd000a0aef4bcafeb5656c3a00a626f");
  assert.equal(sha(c), "1194fb90977856a8ed38bb705696a5288216a85651f7a33f6fec9d98565f62a4");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, sourceRows = JSON.parse(a).changes.filter((x) => x.path.includes("\uD83C\uDFB0\uFE0Fsurface-slots") || x.path.includes("\uD83D\uDEAA\uFE0Ftracker-admission") || x.path.includes("\uD83E\uDE79\uFE0Fpatches/\uD83E\uDDEA\uFE0Ftests/")), rootRow = JSON.parse(c).changes.find((x) => x.path.includes("ready-patches-and-publication-acks")), drive = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\u269B\uFE0Freactor/\uD83E\uDE79\uFE0Fpatches/\uD83C\uDFC3\uFE0Ftracker-drive-and-work-predicates/\uD83E\uDD80\uFE0F.rs", driveOriginal = fs.readFileSync(path.join(root, drive)), out = gen + "bim-pane-reconcile-completion-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  for (const row of sourceRows) {
    let s = fs.readFileSync(ack + row.after, "utf8");
    assert.equal(sha(s), row.after);
    if (row.path.includes("\uD83C\uDFB0\uFE0Fsurface-slots"))
      s = replace(s, "    pub(super) issued_ack: Option<(u64, u64, u64)>,", `    pub(super) issued_ack: Option<(u64, u64, u64)>,
    pub(super) completed_noop: Option<u64>,`);
    else {
      assert(s.includes("issued_ack: None,"));
      s = s.replaceAll("issued_ack: None,", "issued_ack: None, completed_noop: None,");
    }
    const after = sha(s);
    fs.writeFileSync(out + after, s);
    changes.push({ path: row.path, before: row.after, after, source: "object", stage: "host" });
  }
  let d = driveOriginal.toString();
  d = replace(d, `            Ok(SurfaceReconcileOutputTransfer::Empty) => {
                slot.acknowledged_revision = slot.reconciler.as_ref().expect("transferred canonical root").revision();
                output.closing = true;
            }`, `            Ok(SurfaceReconcileOutputTransfer::Empty) => {
                slot.acknowledged_revision = slot.reconciler.as_ref().expect("transferred canonical root").revision();
                output.closing = true;
                let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<u64>>(), ..Default::default() };
                if !cx.is_cancelled() && !cx.should_yield() && cx.fuel_remaining() >= 1 && progress.fits(cx.retained_grant()) {
                    cx.consume_retained(progress)?; cx.consume_fuel(1);
                    slot.completed_noop = Some(slot.generation);
                }
            }`);
  let after = sha(d);
  fs.writeFileSync(out + after, d);
  changes.push({ path: drive, before: sha(driveOriginal), after, source: "object", stage: "host" });
  let t = fs.readFileSync(compare + rootRow.after, "utf8");
  assert.equal(sha(t), rootRow.after);
  t = replace(t, "slot.generation != current_generation || slot.issued_ack != Some((ack_generation, ack_revision, patch_sequence))", "slot.generation != current_generation || slot.completed_noop != Some(current_generation) || slot.issued_ack != Some((ack_generation, ack_revision, patch_sequence))");
  after = sha(t);
  fs.writeFileSync(out + after, t);
  changes.push({ path: rootRow.path, before: rootRow.after, after, source: "object", stage: "host" });
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), count: changes.length }));
})();
