(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json");
  assert.equal(sha(receipt), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
  const root = JSON.parse(receipt).root, parent = fs.readFileSync(gen + "schedule-outline-disabled-pane-anchors-reviewed/review.json");
  assert.equal(sha(parent), "e6642f0178d8052941ba0afaa782b4614434f29ff8a99cc8e2aa516d92cb485e");
  const base = gen + "bim-pane-poll-fence-stage/", fence = fs.readFileSync(base + "review.json");
  assert.equal(sha(fence), "6f955b4dec5d6eeeeee05cea185729bc961476dba36a1199a53902b373c0c495");
  const out = gen + "bim-pane-poll-app-scheduler-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const row of JSON.parse(fence).changes) {
    const b = fs.readFileSync(base + row.after);
    assert.equal(sha(b), row.after);
    fs.writeFileSync(out + row.after, b);
    changes.push(row);
  }
  const prefix = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/", files = [prefix + "\u269B\uFE0Freactor/\uD83D\uDD0C\uFE0Fapp/\uD83E\uDD80\uFE0F.rs", prefix + "\uD83E\uDDF5\uFE0Finstance/\uD83D\uDD0C\uFE0Fplugin-app-impl/\uD83E\uDD80\uFE0F.rs", prefix + "\u269B\uFE0Freactor/\uD83C\uDFC3\uFE0Fruntime/\uD83E\uDDF0\uFE0Fops/\uD83E\uDDFE\uFE0Ftyped-operations/\uD83E\uDD80\uFE0F.rs"];
  for (const target of files) {
    assert(!JSON.parse(parent).changes.some((x) => x.path === target));
    const original = fs.readFileSync(path.join(root, target));
    let s = original.toString();
    const replace = (a, b) => {
      assert.equal(s.split(a).length, 2, a);
      s = s.replace(a, b);
    };
    if (target.includes("reactor/\uD83D\uDD0C\uFE0Fapp/")) {
      replace(`#[dyn_enum(delegate)]
pub trait PluginApp:`, `/// \uD83E\uDE9F\uFE0F A bounded pane fence operation; the scheduler must authenticate its owner and exact target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollAction { CommittedMount, Retired }

/// \uD83E\uDDF1\uFE0F An internal fence is not a terminal settlement receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanePollOutcome { Pending, Fenced, Rejected }

/// \uD83D\uDCEC\uFE0F Borrowed input retained by its caller across pending turns.
pub struct PanePollRequest<'a> {
    pub lifetime: semio_framework::kernel::ActorInstanceLifetime,
    pub transition_sequence: u64,
    pub epoch: u64,
    pub window_id: &'a str,
    pub window_kind: &'a str,
    pub expected_id: &'a str,
    pub expected_kind: &'a str,
    pub action: PanePollAction,
}

#[dyn_enum(delegate)]
pub trait PluginApp:`);
      replace("pub trait PluginApp: Send + 'static {", `pub trait PluginApp: Send + 'static {
    /// \uD83E\uDDF1\uFE0F Advances one authenticated pane fence; unknown apps fail closed.
    fn pane_poll_fence(&mut self, _request: &PanePollRequest<'_>, _cx: &mut StepContext<'_>) -> Result<PanePollOutcome, OriginalTurnFailure> { Ok(PanePollOutcome::Rejected) }
`);
    } else if (target.includes("plugin-app-impl"))
      replace("impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> PluginApp for VcsArtifactApp<A, M> {", `impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> PluginApp for VcsArtifactApp<A, M> {
    fn pane_poll_fence(&mut self, request: &semio_plugin_reactor_app::PanePollRequest<'_>, cx: &mut StepContext<'_>) -> Result<semio_plugin_reactor_app::PanePollOutcome, OriginalTurnFailure> {
        use semio_plugin_reactor_app::{PanePollAction, PanePollOutcome};
        use semio_plugin_window_transient::window_transient::{PanePollFenceAction, PanePollFenceOutcome};
        let action = match request.action { PanePollAction::CommittedMount => PanePollFenceAction::CommittedMount, PanePollAction::Retired => PanePollFenceAction::Retired };
        self.stores.window_transient_store.apply_pane_poll_fence(request.window_kind, request.window_id, request.expected_kind, request.expected_id, request.epoch, action, cx).map(|result| match result { PanePollFenceOutcome::Pending => PanePollOutcome::Pending, PanePollFenceOutcome::Fenced => PanePollOutcome::Fenced, PanePollFenceOutcome::Rejected => PanePollOutcome::Rejected })
    }
`);
    else
      replace("impl PluginExchangeOutput{", `/// \uD83D\uDD12\uFE0F Pane poll ingress remains disabled until host authorization and settlement are proven.
const PANE_POLL_SCHEDULER_ENABLED: bool = false;

/// \uD83E\uDDF1\uFE0F Attempts one pane fence under the same exclusive app lock as typed operations.
/// The caller retains the original request on Pending; Fenced is not a terminal receipt.
pub fn try_pane_poll_fence<PA: PluginApp>(runtime: &PluginRuntime<PA>, request: &semio_plugin_reactor_app::PanePollRequest<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_reactor_app::PanePollOutcome, semio_framework_job::OriginalTurnFailure> {
    use semio_plugin_reactor_app::PanePollOutcome;
    if !PANE_POLL_SCHEDULER_ENABLED || request.transition_sequence == 0 { return Ok(PanePollOutcome::Rejected); }
    if cx.is_cancelled() || cx.should_yield() { return Ok(PanePollOutcome::Pending); }
    let Ok(key) = runtime.live_instance_key(request.lifetime.instance_id) else { return Ok(PanePollOutcome::Pending) };
    if key.lifetime() != request.lifetime { return Ok(PanePollOutcome::Rejected); }
    let cell = runtime_instance_cell(runtime, request.lifetime.instance_id)?;
    let mut active = match cell.instance.try_lock() {
        Ok(active) => active,
        Err(std::sync::TryLockError::WouldBlock) => return Ok(PanePollOutcome::Pending),
        Err(std::sync::TryLockError::Poisoned(_)) => return Err(plugin_internal_fault("pane poll app owner is poisoned").into()),
    };
    let Ok(current) = runtime.live_instance_key(request.lifetime.instance_id) else { return Ok(PanePollOutcome::Pending) };
    if current != key { return Ok(PanePollOutcome::Rejected); }
    active.app.pane_poll_fence(request, cx)
}

impl PluginExchangeOutput{`);
    const after = sha(s);
    fs.writeFileSync(out + after, s);
    changes.push({ path: target, before: sha(original), after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin: "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01" }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
