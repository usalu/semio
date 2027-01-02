(async function main() {
  const fs = require("fs"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "schedule-outline-disabled-pane-anchors-reviewed/", out = gen + "bim-pane-poll-fence-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), review = fs.readFileSync(base + "review.json");
  assert.equal(sha(review), "e6642f0178d8052941ba0afaa782b4614434f29ff8a99cc8e2aa516d92cb485e");
  const row = JSON.parse(review).changes.find((x) => x.path.endsWith("plugin/\uD83E\uDE9F\uFE0Fwindow/\uD83E\uDEE7\uFE0Ftransient/\uD83E\uDD80\uFE0F.rs"));
  assert.equal(row.after, "fe33482ab63b73df81e8bb3990e45eaea41e79c340c61605987f36980cf27234");
  const original = fs.readFileSync(base + row.after);
  assert.equal(sha(original), row.after);
  let s = original.toString();
  const replace = (a, b) => {
    assert.equal(s.split(a).length, 2, a);
    s = s.replace(a, b);
  };
  replace("    fn mount_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;", `    fn mount_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;
    fn mount_existing_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;
    fn pane_lookup_work(&self) -> u64;`);
  replace(`    fn retire_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {
        self.partitions.get_mut(window_id)`, `    fn pane_lookup_work(&self) -> u64 { u64::try_from(self.partitions.len()).unwrap_or(u64::MAX).saturating_add(1).saturating_mul(257) }

    fn mount_existing_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {
        self.partitions.get_mut(window_id).is_some_and(|partition| partition.pane_epoch.mount(epoch))
    }

    fn retire_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {
        self.partitions.get_mut(window_id)`);
  replace("pub struct WindowTransientOwnerRegistry {", `/// \uD83D\uDEA6\uFE0F Internal lifecycle fence action; a fence is not a terminal settlement receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollFenceAction { CommittedMount, Retired }

/// \uD83E\uDDF1\uFE0F Result of one bounded fence unit; pending has not changed the owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollFenceOutcome { Pending, Fenced, Rejected }

pub struct WindowTransientOwnerRegistry {`);
  replace("    /// \uD83C\uDF31\uFE0F Binds an existing pane partition to the epoch authenticated by its host lifecycle.", `    /// \uD83E\uDDF1\uFE0F Applies an already authenticated, exact-scoped fact to an existing pane without allocation.
    pub fn apply_pane_poll_fence(&mut self, kind: &str, id: &str, expected_kind: &str, expected_id: &str, epoch: u64, action: PanePollFenceAction, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PanePollFenceOutcome, semio_framework_job::OriginalTurnFailure> {
        let Some(epoch) = NonZeroU64::new(epoch) else { return Ok(PanePollFenceOutcome::Rejected) };
        if id.is_empty() || kind.is_empty() || id.len() > 256 || kind.len() > 256 || id != expected_id || kind != expected_kind { return Ok(PanePollFenceOutcome::Rejected); }
        let owner_work = u64::try_from(self.owners.len()).unwrap_or(u64::MAX).saturating_add(1).saturating_mul(257);
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < owner_work { return Ok(PanePollFenceOutcome::Pending); }
        cx.consume_fuel(owner_work);
        let Some(owner) = self.owners.get_mut(kind).and_then(Option::as_mut) else { return Ok(PanePollFenceOutcome::Rejected) };
        let pane_work = owner.pane_lookup_work();
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<PaneEpoch>(), ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < pane_work || !progress.fits(cx.retained_grant()) { return Ok(PanePollFenceOutcome::Pending); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(pane_work);
        let accepted = match action {
            PanePollFenceAction::CommittedMount => owner.mount_existing_pane(id, epoch),
            PanePollFenceAction::Retired => owner.retire_pane(id, epoch),
        };
        Ok(if accepted { PanePollFenceOutcome::Fenced } else { PanePollFenceOutcome::Rejected })
    }

    /// \uD83C\uDF31\uFE0F Binds an existing pane partition to the epoch authenticated by its host lifecycle.`);
  s = s.replace("/// 🗂️ Runtime registry of heterogeneous window-owned transient schemas.\n/// 🚦️", "/// 🚦️").replace("pub struct WindowTransientOwnerRegistry {", "/// 🗂️ Runtime registry of heterogeneous window-owned transient schemas.\npub struct WindowTransientOwnerRegistry {");
  const after = sha(s);
  fs.mkdirSync(out, { recursive: !0 });
  fs.writeFileSync(out + after, s);
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes: [{ path: row.path, before: row.after, after, source: "object", stage: "host" }], nativePin: "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01" }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), before: row.after, after }));
})();
