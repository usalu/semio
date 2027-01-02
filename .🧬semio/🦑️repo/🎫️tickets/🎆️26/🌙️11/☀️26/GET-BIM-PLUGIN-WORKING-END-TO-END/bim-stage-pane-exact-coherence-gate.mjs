(async function main() {
  const fs = require("fs"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", exact = gen + "bim-pane-exact-surface-refresh-stage/", coherence = gen + "bim-pane-global-view-coherence-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), a = fs.readFileSync(exact + "review.json"), b = fs.readFileSync(coherence + "review.json");
  assert.equal(sha(a), "62ffb427bcff16aabb0feb44de853adb56793216841cd96b5d200751a68b60f4");
  assert.equal(sha(b), "91ca9684fbea6d1ba1336038a4dd73a9068ac78cf839787fc6ead4cb17cca992");
  const row = JSON.parse(a).changes.find((x) => x.path.endsWith("surfaces/native.rs"));
  let s = fs.readFileSync(exact + row.after, "utf8");
  assert.equal(sha(s), row.after);
  const old = ` pub fn select_exact_scope(&mut self, registry:&SurfaceContexts, lease:SurfaceWindowLease, cursor:&refresh_roster::PaneRefreshRosterCursor, view:&ViewModel, surface:&str, body_key:&str, window:&str, kind:&str, cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !PANE_EXACT_REFRESH_ENABLED || self.phase!=0 || self.scope.is_some() || self.source.is_some() || !cursor.valid_for(view,window,kind) { return Ok(false); }
  if registry.borrow_window_lease_scoped(lease,surface,body_key,window,kind,cx)?.is_none() { return Ok(false); }`, next = ` pub fn select_exact_scope(&mut self, registry:&SurfaceContexts, lease:SurfaceWindowLease, cursor:&refresh_roster::PaneRefreshRosterCursor, candidate:&Arc<ViewModel>, witness:Option<&refresh_coherence::PaneGlobalViewWitness>, live:semio_framework::kernel::ActorInstanceLifetime, allocation:usize, surface:&str, body_key:&str, window:&str, kind:&str, cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !PANE_EXACT_REFRESH_ENABLED || self.phase!=0 || self.scope.is_some() || self.source.is_some() { return Ok(false); }
  if !matches!(refresh_coherence::assess_global_view_identity(registry,witness,live,allocation,candidate,cx)?,refresh_coherence::PaneGlobalCoherence::Identical) { return Ok(false); }
  let view = Arc::as_ref(candidate);
  if !cursor.valid_for(view,window,kind) || registry.borrow_window_lease_scoped(lease,surface,body_key,window,kind,cx)?.is_none() { return Ok(false); }`;
  assert.equal(s.split(old).length, 2);
  s = s.replace(old, next);
  const out = gen + "bim-pane-exact-coherence-gate-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  const after = sha(s);
  fs.writeFileSync(out + after, s);
  const nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01", result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes: [{ path: row.path, before: row.after, after, source: "object", stage: "host" }], nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), after }));
})();
