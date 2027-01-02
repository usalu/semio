(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), parent = fs.readFileSync(gen + "schedule-outline-disabled-worker-terminal/review.json");
  assert.equal(sha(parent), "e4f9d462fd64140c30a1645ea98c873b7257d9ac7287dd7c173fbdd19d83ba21");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, base = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\u269B\uFE0Freactor/\uD83E\uDE9F\uFE0Fsurfaces/", files = [base + "\uD83E\uDD80\uFE0F.rs", base + "lease.rs"], out = gen + "bim-pane-refresh-surface-scope-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  for (const target of files) {
    assert(!JSON.parse(parent).changes.some((x) => x.path === target));
    const original = fs.readFileSync(path.join(root, target));
    let s = original.toString();
    if (target.endsWith("lease.rs"))
      s = replace(s, "SurfaceWindowLease{source:self.source,context_version:self.version,slot,version:binding.version}", "SurfaceWindowLease{source:self.source,context_version:self.version,slot,version:binding.version,mounted_row:self.mounted.unwrap()}");
    else {
      s = replace(s, "pub struct SurfaceWindowLease {source:usize,context_version:u64,slot:usize,version:u64}", "pub struct SurfaceWindowLease {source:usize,context_version:u64,slot:usize,version:u64,mounted_row:usize}");
      s = replace(s, "    /// \uD83E\uDE9F\uFE0F The last host view this instance was refreshed or mounted with", `    /// \uD83E\uDDF7\uFE0F Borrows the same versioned window projection only for its exact surface, body and roster kind.
    pub fn borrow_window_lease_scoped<'a>(&'a self, lease: SurfaceWindowLease, surface: &str, body_key: &str, window_id: &str, window_kind: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<BorrowedSurfaceContext<'a>>, semio_framework_job::OriginalTurnFailure> {
        if [surface, body_key, window_id, window_kind].iter().any(|value| value.is_empty() || value.len() > 512) { return Ok(None); }
        let work = 3073;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work { return Ok(None); }
        cx.consume_fuel(work);
        let Some(context) = self.borrow_window_lease(lease) else { return Ok(None) };
        let Some(binding) = self.slots.get(lease.slot).and_then(Option::as_ref) else { return Ok(None) };
        let Some(row) = context.view_state.window_instances.get(lease.mounted_row) else { return Ok(None) };
        if binding.surface != surface || binding.body_key != body_key || binding.role.window_id() != Some(window_id) || context.view_state.window_id.as_deref() != Some(window_id) || row.id != window_id || row.window_kind_id != window_kind { return Ok(None); }
        Ok(Some(context))
    }

    /// \uD83E\uDE9F\uFE0F The last host view this instance was refreshed or mounted with`);
    }
    const after = sha(s);
    fs.writeFileSync(out + after, s);
    changes.push({ path: target, before: sha(original), after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
