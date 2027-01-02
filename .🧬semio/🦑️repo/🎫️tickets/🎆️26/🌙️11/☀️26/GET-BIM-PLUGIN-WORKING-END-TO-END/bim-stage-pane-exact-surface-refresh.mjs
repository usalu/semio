(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), base = gen + "bim-pane-refresh-roster-stage/", review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "01cc5c83ab4f93432712ca51094368ce82a46e9cebf106ad8ed998e2d22e915c");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, roster = JSON.parse(review).changes.find((x) => x.path.endsWith("refresh-roster.rs"));
  let r = fs.readFileSync(base + roster.after, "utf8");
  assert.equal(sha(r), roster.after);
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  r = replace(r, "    /// \uD83E\uDE9F\uFE0F Validates the selected window and exactly one matching roster kind one byte per funded turn.", `    /// \uD83E\uDEAA\uFE0F Checks that this completed cursor still names its immutable original inputs.
    pub fn valid_for(&self, view: &ViewModel, window: &str, kind: &str) -> bool {
        self.phase == 4 && self.source == view as *const _ as usize && self.window_ptr == window.as_ptr() as usize && self.window_len == window.len() && self.kind_ptr == kind.as_ptr() as usize && self.kind_len == kind.len()
    }

    /// \uD83E\uDE9F\uFE0F Validates the selected window and exactly one matching roster kind one byte per funded turn.`);
  const target = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\u269B\uFE0Freactor/\uD83E\uDE9F\uFE0Fsurfaces/native.rs", original = fs.readFileSync(path.join(root, target));
  let s = original.toString();
  s = replace(s, "pub struct OriginalSurfaceRefresh{binding:", `const PANE_EXACT_REFRESH_ENABLED: bool = false;
pub struct OriginalSurfaceRefresh{scope:Option<SurfaceWindowLease>,scope_view:usize,scope_committed:bool,binding:`);
  s = replace(s, "Self{binding,decoder,registry:None,body,", "Self{scope:None,scope_view:0,scope_committed:false,binding,decoder,registry:None,body,");
  s = replace(s, " pub fn advance(&mut self,registry:&mut SurfaceContexts,view:&mut Option<Arc<ViewModel>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{", ` /// \uD83E\uDDF7\uFE0F Selects one already validated surface lease without mutating its binding.
 pub fn select_exact_scope(&mut self, registry:&SurfaceContexts, lease:SurfaceWindowLease, cursor:&refresh_roster::PaneRefreshRosterCursor, view:&ViewModel, surface:&str, body_key:&str, window:&str, kind:&str, cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !PANE_EXACT_REFRESH_ENABLED || self.phase!=0 || self.scope.is_some() || self.source.is_some() || !cursor.valid_for(view,window,kind) { return Ok(false); }
  if registry.borrow_window_lease_scoped(lease,surface,body_key,window,kind,cx)?.is_none() { return Ok(false); }
  if !paid(cx,demand::<(Option<SurfaceWindowLease>,usize,usize)>())? { return Ok(false); }
  self.scope=Some(lease); self.scope_view=view as *const _ as usize; self.slot=lease.slot; Ok(true)
 }
 /// \uD83D\uDEE1\uFE0F Requires the caller's exact pane epoch witness on every original turn.
 pub fn advance_exact(&mut self,registry:&mut SurfaceContexts,view:&mut Option<Arc<ViewModel>>,cx:&mut StepContext<'_>,epoch_current:impl FnOnce()->bool)->Result<bool,OriginalTurnFailure>{
  if !PANE_EXACT_REFRESH_ENABLED || self.scope.is_none() || !epoch_current() { return Err(invalid().into()); }
  self.advance_inner(registry,view,cx,true)
 }
 pub fn advance(&mut self,registry:&mut SurfaceContexts,view:&mut Option<Arc<ViewModel>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{ self.advance_inner(registry,view,cx,false) }
 fn advance_inner(&mut self,registry:&mut SurfaceContexts,view:&mut Option<Arc<ViewModel>>,cx:&mut StepContext<'_>,exact_authorized:bool)->Result<bool,OriginalTurnFailure>{`);
  s = replace(s, "  self.validate(cx)?;if self.closing{return Err(invalid().into())}", `  self.validate(cx)?;
  if self.scope.is_some() && !exact_authorized { return Err(invalid().into()); }
  if let Some(lease)=self.scope {
   if !self.scope_committed && registry.borrow_window_lease(lease).is_none() { return Err(invalid().into()); }
   let current = view.as_ref().map(|value| Arc::as_ptr(value) as usize).or_else(|| self.source.as_ref().filter(|source| !source.publication_pending()).map(|source| source.borrow().get() as *const ViewModel as usize));
   if current.is_some_and(|address| address != self.scope_view) { return Err(invalid().into()); }
  }
  if self.closing{return Err(invalid().into())}`);
  s = replace(s, "if !exists&&matches!(binding.role,SurfaceRole::Window(_)){if paid(cx,demand::<Displaced>())?", "if !exists&&matches!(binding.role,SurfaceRole::Window(_)){if self.scope.is_some(){return Err(invalid().into())}if paid(cx,demand::<Displaced>())?");
  s = replace(s, "   5=>{if paid(cx,demand::<Displaced>())?{let mut next=self.new.take().ok_or_else(invalid)?;", "   5=>{let next_version=if self.scope.is_some(){if registry.leases_exhausted{return Err(invalid().into())}Some(registry.version.checked_add(1).ok_or_else(invalid)?)}else{None};let mut grant=demand::<Displaced>();if next_version.is_some(){grant.copy_bytes=grant.copy_bytes.saturating_add(2*size_of::<u64>()+size_of::<bool>());}if paid(cx,grant)?{let mut next=self.new.take().ok_or_else(invalid)?;");
  s = replace(s, "*self.displaced=Some((None,previous,old));}else{*self.displaced=Some((None,registry.view_state.replace(next),old));}", "*self.displaced=Some((None,previous,old));if let Some(version)=next_version{registry.version=version;registry.slots[self.slot].as_mut().ok_or_else(invalid)?.version=version;self.scope_committed=true;}}else{*self.displaced=Some((None,registry.view_state.replace(next),old));}");
  s = replace(s, "self.focus_valid=true;self.slot+=1;self.phase=1}},", "self.focus_valid=true;if self.scope.is_some(){self.phase=7}else{self.slot+=1;self.phase=1}}},");
  const out = gen + "bim-pane-exact-surface-refresh-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const [file, before, value] of [[roster.path, roster.after, r], [target, sha(original), s]]) {
    const after = sha(value);
    fs.writeFileSync(out + after, value);
    changes.push({ path: file, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
