(async function main() {
  const fs = require("fs"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-pane-exact-coherence-gate-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "b82a0ae75abd1b19cfb79e1ccfafa1339c168e4bf7c5b099ae8db703410b2782");
  const row = JSON.parse(review).changes[0];
  let s = fs.readFileSync(base + row.after, "utf8");
  assert.equal(sha(s), row.after);
  s = ((s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  })(s, "if self.scope.is_some(){return Err(invalid().into())}if paid(cx,demand::<Displaced>())?{*self.displaced=Some((registry.slots[self.slot].take(),None,Default::default()));self.phase=6}", "if self.scope.is_some(){return Err(invalid().into())}if registry.leases_exhausted{return Err(invalid().into())}let version=registry.version.checked_add(1).ok_or_else(invalid)?;let mut grant=demand::<Displaced>();grant.copy_bytes=grant.copy_bytes.saturating_add(size_of::<u64>());if paid(cx,grant)?{registry.version=version;*self.displaced=Some((registry.slots[self.slot].take(),None,Default::default()));self.phase=6}");
  const start = s.indexOf("   5=>{", s.indexOf("fn advance_inner")), end = s.indexOf(`
   6=>{`, start);
  assert(start >= 0 && end > start);
  const body = `   5=>{
    if registry.leases_exhausted || self.new.is_none() || self.slot>registry.slots.len() || (self.slot<registry.slots.len() && registry.slots[self.slot].is_none()) { return Err(invalid().into()); }
    let version=registry.version.checked_add(1).ok_or_else(invalid)?;
    let mut grant=demand::<Displaced>();grant.copy_bytes=grant.copy_bytes.saturating_add(2*size_of::<u64>()+size_of::<bool>());
    if paid(cx,grant)?{
     let mut next=self.new.take().expect("validated original projection");let mut old:[Option<String>;4]=Default::default();
     registry.version=version;
     if self.slot<registry.slots.len(){
      old[0]=next.window_id.take();old[1]=next.active_window_kind_id.take();old[2]=next.active_utility_id.take();if !self.focus_valid{old[3]=next.focused_window_id.take()}
      next.window_id=self.strings[0].take();next.active_window_kind_id=self.strings[1].take();next.active_utility_id=self.strings[2].take();
      let binding=registry.slots[self.slot].as_mut().expect("validated original surface slot");binding.version=version;
      let previous=binding.view_state.replace(next);*self.displaced=Some((None,previous,old));
      if self.scope.is_some(){self.scope_committed=true;}
     }else{*self.displaced=Some((None,registry.view_state.replace(next),old));}
     self.phase=6;
    }
   },`;
  s = s.slice(0, start) + body + s.slice(end);
  const out = gen + "bim-surface-refresh-version-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  const after = sha(s);
  fs.writeFileSync(out + after, s);
  const nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01", result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes: [{ path: row.path, before: row.after, after, source: "object", stage: "host" }], nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), after }));
})();
