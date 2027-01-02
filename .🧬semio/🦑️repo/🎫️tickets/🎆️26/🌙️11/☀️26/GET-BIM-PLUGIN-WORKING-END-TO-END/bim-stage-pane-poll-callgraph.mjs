(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), custody = gen + "bim-pane-poll-custody-stage/", bridge = gen + "bim-pane-poll-live-key-probe/", c = fs.readFileSync(custody + "review.json"), b = fs.readFileSync(bridge + "review.json");
  assert.equal(sha(c), "65bee8fbe791fb8073533a0f593492f509d2536024c4689e4f9ef015e3a78934");
  assert.equal(sha(b), "202b85558fa2c2f79e93b5680911b441f4c41f5888931ce3972f936c8bc444ab");
  const receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json"), nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
  assert.equal(sha(receipt), nativePin);
  const root = JSON.parse(receipt).root, crows = JSON.parse(c).changes, brows = JSON.parse(b).changes, op = crows.find((x) => x.path.includes("\uD83E\uDDFE\uFE0Ftyped-operations/\uD83E\uDD80\uFE0F.rs")), wire = brows.find((x) => x.path.includes("\uD83E\uDEA2\uFE0Fbridge/\uD83E\uDD80\uFE0F.rs")), turnPath = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\u269B\uFE0Freactor/\uD83D\uDD04\uFE0Fturn/\uD83E\uDD80\uFE0F.rs", turn = fs.readFileSync(path.join(root, turnPath)), out = gen + "bim-pane-poll-callgraph-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  const replace = (s, a, v) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, v);
  };
  let ops = fs.readFileSync(custody + op.after, "utf8");
  assert.equal(sha(ops), op.after);
  ops = replace(ops, "mod pane_poll_custody;", "pub mod pane_poll_custody;");
  ops = replace(ops, "impl PluginExchangeOutput{", `/// \uD83E\uDE9F\uFE0F Expected pane identity supplied by a future authenticated roster owner.
pub struct PanePollScope<'a> { pub window_id: &'a str, pub window_kind: &'a str }

/// \uD83E\uDDF7\uFE0F Advances retained custody through the exclusive app scheduler without issuing a terminal receipt.
pub fn try_pane_poll_entry<PA: PluginApp>(runtime: &PluginRuntime<PA>, custody: Option<&mut pane_poll_custody::PanePollCustody>, scope: Option<PanePollScope<'_>>, fact: pane_poll_custody::PanePollFact, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_reactor_app::PanePollOutcome, semio_framework_job::OriginalTurnFailure> {
    use pane_poll_custody::{PanePollAdmission, PanePollKind, PanePollState};
    use semio_plugin_reactor_app::{PanePollAction, PanePollOutcome, PanePollRequest};
    if !PANE_POLL_SCHEDULER_ENABLED { return Ok(PanePollOutcome::Rejected); }
    let (Some(custody), Some(scope)) = (custody, scope) else { return Ok(PanePollOutcome::Rejected) };
    if cx.is_cancelled() || cx.should_yield() { return Ok(PanePollOutcome::Pending); }
    let Ok(key) = runtime.live_instance_key(fact.owner.instance) else { return Ok(PanePollOutcome::Pending) };
    let lifetime = key.lifetime();
    let live = pane_poll_custody::PanePollOwner { activation: lifetime.activation_generation, instance: lifetime.instance_id, guest: lifetime.guest_lifetime };
    let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<pane_poll_custody::PanePollFact>(), ..Default::default() };
    if cx.fuel_remaining() < 1 || !progress.fits(cx.retained_grant()) { return Ok(PanePollOutcome::Pending); }
    cx.consume_retained(progress)?; cx.consume_fuel(1);
    match custody.offer(live, fact) {
        PanePollAdmission::Enqueued | PanePollAdmission::Retry(PanePollState::Pending) => {},
        PanePollAdmission::Retry(PanePollState::Fenced) => return Ok(PanePollOutcome::Fenced),
        PanePollAdmission::Busy => return Ok(PanePollOutcome::Pending),
        _ => return Ok(PanePollOutcome::Rejected),
    }
    let (Some(window_id), Some(window_kind)) = (fact.window.as_str(), fact.kind_id.as_str()) else { return Ok(PanePollOutcome::Rejected) };
    let action = match fact.kind { PanePollKind::CommittedMount => PanePollAction::CommittedMount, PanePollKind::Retired => PanePollAction::Retired };
    let request = PanePollRequest { lifetime, transition_sequence: fact.sequence, epoch: fact.epoch, window_id, window_kind, expected_id: scope.window_id, expected_kind: scope.window_kind, action };
    let outcome = try_pane_poll_fence(runtime, &request, cx)?;
    match outcome { PanePollOutcome::Fenced => { custody.record(live, &fact, PanePollState::Fenced); }, PanePollOutcome::Rejected => { custody.record(live, &fact, PanePollState::Rejected); }, PanePollOutcome::Pending => {} }
    Ok(outcome)
}

impl PluginExchangeOutput{`);
  let turnSource = turn.toString();
  turnSource = replace(turnSource, "pub use semio_plugin_reactor_extension_ingress::*;", `pub use semio_plugin_reactor_extension_ingress::*;
pub use semio_plugin_runtime_ops::ops_typed_operations::{try_pane_poll_entry, PanePollScope};
pub use semio_plugin_runtime_ops::ops_typed_operations::pane_poll_custody;`);
  let bs = fs.readFileSync(bridge + wire.after, "utf8");
  assert.equal(sha(bs), wire.after);
  const anchor = '        if !pane_poll_enabled(input) || !pane_poll_matches_live(runtime, input) { return Err(staging_fault("pane lifecycle poll ingress disabled or foreign").into()); }', replacement = anchor + `
        let owner = turn::pane_poll_custody::PanePollOwner { activation: input.lifetime.activation_generation, instance: input.lifetime.instance_id, guest: input.lifetime.guest_lifetime };
        let window = turn::pane_poll_custody::PanePollText::capture(&input.window_id).ok_or_else(|| staging_fault("invalid pane window"))?;
        let kind_id = turn::pane_poll_custody::PanePollText::capture(&input.window_kind_id).ok_or_else(|| staging_fault("invalid pane kind"))?;
        let kind = match &input.kind { wit_pane_poll::PanePollKind::CommittedMount => turn::pane_poll_custody::PanePollKind::CommittedMount, wit_pane_poll::PanePollKind::Retired => turn::pane_poll_custody::PanePollKind::Retired };
        let fact = turn::pane_poll_custody::PanePollFact { owner, sequence: input.transition_sequence, epoch: input.pane_epoch, window, kind_id, kind };
        let _ = turn::try_pane_poll_entry(runtime, None, None, fact, cx)?;
        return Err(staging_fault("pane lifecycle custody and roster unavailable").into());`;
  bs = replace(bs, anchor, replacement);
  for (const [target, before, value] of [[op.path, op.after, ops], [turnPath, sha(turn), turnSource], [wire.path, wire.after, bs]]) {
    const after = sha(value);
    fs.writeFileSync(out + after, value);
    changes.push({ path: target, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
