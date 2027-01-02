(async function main() {
  const fs = require("fs"), path = require("path"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", sha = (x) => Bun.SHA256.hash(x, "hex"), receipt = fs.readFileSync(gen + "bim-candidate-source-1625.json");
  assert.equal(sha(receipt), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
  const root = JSON.parse(receipt).root, parent = fs.readFileSync(gen + "schedule-outline-disabled-stable-presented-paint/review.json");
  assert.equal(sha(parent), "127468bf6336eb2c16242a7cf6c46276cb1c67c39fd450c2730d503fd64e0d1f");
  const layer = fs.readFileSync(gen + "bim-pane-poll-lifecycle-stage/review.json");
  assert.equal(sha(layer), "0f7917ed7de94a687ed649ce45fc966af820b97dda96459455f9711ba4dc0486");
  const base = "\uD83E\uDDF0\uFE0Fframework/\uD83D\uDECD\uFE0Fproducts/\uD83D\uDCBB\uFE0Fos/\uD83D\uDD28\uFE0Fmodules/\uD83D\uDD0C\uFE0Fplugin/", paths = [base + "\uD83E\uDDEC\uFE0Fschema/\uD83D\uDCDC\uFE0Fevents.wit", base + "\u269B\uFE0Freactor/\uD83E\uDDEC\uFE0Fwit-bridge/\uD83E\uDEA2\uFE0Fbridge/\uD83E\uDD80\uFE0F.rs", base + "\u269B\uFE0Freactor/\uD83C\uDF9F\uFE0Fcontext/\uD83C\uDF09\uFE0Fcall/\uD83C\uDFAD\uFE0Fexports/\uD83E\uDD80\uFE0F.rs"], out = gen + "bim-pane-poll-rejection-probe/";
  fs.mkdirSync(out, { recursive: !0 });
  let changes = [];
  for (const row of JSON.parse(layer).changes) {
    const b = fs.readFileSync(gen + "bim-pane-poll-lifecycle-stage/" + row.after);
    assert.equal(sha(b), row.after);
    fs.writeFileSync(out + row.after, b);
    changes.push(row);
  }
  const replace = (s, a, b) => {
    assert.equal(s.split(a).length, 2, a);
    return s.replace(a, b);
  };
  for (const target of paths) {
    assert(!JSON.parse(parent).changes.some((x) => x.path === target));
    const original = fs.readFileSync(path.join(root, target));
    let source = original.toString();
    if (target.endsWith("\uD83D\uDCDC\uFE0Fevents.wit")) {
      source = replace(source, "  use instance-lifetime.{close-request, receipt, ui-patch-receipt};", `  use instance-lifetime.{close-request, receipt, ui-patch-receipt};
  use pane-poll-lifecycle.{pane-poll-input};`);
      source = replace(source, "    window-selection-control(window-selection-control-event),", `    window-selection-control(window-selection-control-event),
    pane-poll-lifecycle(pane-poll-input),`);
    } else if (target.includes("\uD83E\uDEA2\uFE0Fbridge")) {
      source = replace(source, "use semio_plugin_abi::wasip2::semio::framework::events as wit_events;", `use semio_plugin_abi::wasip2::semio::framework::events as wit_events;
use semio_plugin_abi::wasip2::semio::framework::pane_poll_lifecycle as wit_pane_poll;`);
      source = replace(source, "pub async fn poll<PA:", `/// \uD83D\uDD12\uFE0F No typed pane lifecycle authority is enabled at this poll boundary.
fn pane_poll_enabled(_: &wit_pane_poll::PanePollInput) -> bool { false }

pub async fn poll<PA:`);
      source = replace(source, "    turn::note_turn_events(events.len(), wit_events_payload_bytes(&events));", `    if let Some(semio_plugin_abi::wasip2::exports::semio::framework::reactor::Event::PanePollLifecycle(input)) = events.first() {
        if !pane_poll_enabled(input) { return Err(staging_fault("pane lifecycle poll ingress disabled").into()); }
    }
    turn::note_turn_events(events.len(), wit_events_payload_bytes(&events));`);
      source = replace(source, "            wit::Event::WindowSelectionControl(event) => event.phase.len(),", `            wit::Event::WindowSelectionControl(event) => event.phase.len(),
            wit::Event::PanePollLifecycle(event) => event.window_id.len() + event.window_kind_id.len(),`);
      source = replace(source, "        W::WindowSelectionControl(event) => Event::WindowSelectionControl", `        W::PanePollLifecycle(_) => unreachable!("disabled pane lifecycle cannot enter the kernel"),
        W::WindowSelectionControl(event) => Event::WindowSelectionControl`);
    } else
      source = replace(source, 'Event::WindowSelectionControl(_)=>"window-selection-control",', 'Event::WindowSelectionControl(_)=>"window-selection-control",Event::PanePollLifecycle(_)=>"pane-poll-lifecycle",');
    const after = sha(source);
    fs.writeFileSync(out + after, source);
    changes.push({ path: target, before: sha(original), after, source: "object", stage: "host" });
  }
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin: "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01" }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes }));
})();
