(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-pane-publication-epoch-stage/", out = gen + "bim-pane-lifecycle-custody-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json");
  assert.equal(sha(receipt), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
  const root = JSON.parse(receipt).root, bytes = fs.readFileSync(base + "review.json");
  assert.equal(sha(bytes), "5010f765661b6a71101c4a7bea719088737fbffe7ee8cf829840cfaf5edce922");
  const review = JSON.parse(bytes), host = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/\uD83E\uDDF5\uFE0Finstance/\uD83D\uDCE8\uFE0Fdispatch/\uD83D\uDCE5\uFE0Fstaging/\uD83D\uDCE3\uFE0Fhost-events/\uD83E\uDD80\uFE0F.rs", sibling = host.replace("\uD83E\uDD80\uFE0F.rs", "pane-lifecycle.rs"), custody = gen + "schedule-outline-disabled-mount-custody/", custodyReview = fs.readFileSync(custody + "review.json"), custodyRow = JSON.parse(custodyReview).changes.find((row) => row.path === host), original = fs.readFileSync(custody + custodyRow.after);
  assert.equal(sha(custodyReview), "6028fe97a13688cbf5edb1a961d01d1d4f5129d09a0577272aa79890f98f47c9");
  assert.equal(custodyRow.after, "62fd29476d9e3d5f8016cd3bd08a9f2e14cae88789e87738fc5c215a50c1ffe5");
  assert.equal(sha(original), custodyRow.after);
  let source = original.toString();
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  source = replace(source, "use semio_plugin_decl_emission::{ActionMeta, Emit, HostEvent};", `#[path="pane-lifecycle.rs"]
mod pane_lifecycle;
use pane_lifecycle::{PaneLifecycle, PaneLifecycleKind};
use semio_plugin_decl_emission::{ActionMeta, Emit, HostEvent};`);
  source = replace(source, "fn queue_host_event_action(&mut self, args: Option<&DslValue>) -> Result<(), Fault> {", "fn queue_host_event_action(&mut self, args: Option<&DslValue>, meta: &ActionMeta) -> Result<(), Fault> {");
  source = replace(source, "        let event = text(semio_framework::HOST_EVENT_ARG_WINDOW_ID)", `        if matches!(text(semio_framework::HOST_EVENT_ARG_KIND), Some("committedMount" | "retired")) {
            let invalid = || Fault::new(FaultOrigin::Framework, FaultCode::new("hostEvent.pane-lifecycle"), "pane lifecycle requires an exact scoped window, kind and epoch");
            if !pane_lifecycle::authenticated_worker_ingress() { return Err(invalid()); }
            let view = meta.view_state.as_deref().ok_or_else(invalid)?;
            let fact = PaneLifecycle::parse(
                text(semio_framework::HOST_EVENT_ARG_KIND).ok_or_else(invalid)?,
                text(semio_framework::HOST_EVENT_ARG_WINDOW_ID).ok_or_else(invalid)?,
                text("windowKindId").ok_or_else(invalid)?,
                text("paneEpoch").ok_or_else(invalid)?,
                view.window_id.as_deref(),
                view.window_instances.iter().map(|window| (window.id.as_str(), window.window_kind_id.as_str())),
            ).ok_or_else(invalid)?;
            let accepted = match fact.kind {
                PaneLifecycleKind::CommittedMount => self.stores.window_transient_store.mount_pane(fact.window_kind, fact.window_id, fact.epoch),
                PaneLifecycleKind::Retired => self.stores.window_transient_store.retire_pane(fact.window_kind, fact.window_id, fact.epoch),
            };
            if !accepted { return Err(invalid()); }
            self.host_events.reply = true;
            return Ok(());
        }
        let event = text(semio_framework::HOST_EVENT_ARG_WINDOW_ID)`);
  source = replace(source, "self.queue_host_event_action(args)?;", "self.queue_host_event_action(args, meta)?;");
  fs.mkdirSync(out, { recursive: !0 });
  const changes = [];
  for (const row of review.changes) {
    let b = fs.readFileSync(base + row.after);
    assert.equal(sha(b), row.after);
    if (row.path.endsWith("transient/\uD83E\uDD80\uFE0F.rs"))
      b = Buffer.from(replace(b.toString(), "self.partitions.get_mut(window_id).is_some_and(|partition| partition.pane_epoch.mount(epoch))", "self.partition(window_id).pane_epoch.mount(epoch)"));
    const after = sha(b);
    fs.writeFileSync(out + after, b);
    changes.push({ ...row, after });
  }
  assert(!fs.existsSync(path.join(root, sibling)));
  for (const [file, before, b] of [[host, sha(original), Buffer.from(source)], [sibling, null, fs.readFileSync(".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "bim-pane-lifecycle-ingress.rs")]]) {
    const after = sha(b);
    fs.writeFileSync(out + after, b);
    changes.push({ path: file, before, after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin: "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01" }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), paths: changes.length }));
})();
