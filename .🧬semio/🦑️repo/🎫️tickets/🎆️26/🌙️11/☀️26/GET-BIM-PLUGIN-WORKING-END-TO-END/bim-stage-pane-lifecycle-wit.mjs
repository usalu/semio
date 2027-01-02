import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const out = path.join(gen, "bim-pane-lifecycle-wit-stage");
const source = path.join(gen, "bim-pane-native-refresh-reviewed-candidate");
const probe = path.join(gen, "bim-pane-poll-live-key-probe");
const sourcePin = "b8f75322e32d7563a38d73510646a73639ee8347620d7c866fc55e84be8c2dae";
const probePin = "202b85558fa2c2f79e93b5680911b441f4c41f5888931ce3972f936c8bc444ab";
const sha = bytes => Bun.SHA256.hash(bytes, "hex");

function readReview(dir, expected) {
    const bytes = fs.readFileSync(path.join(dir, "review.json"));
    assert.equal(sha(bytes), expected);
    return JSON.parse(bytes.toString()).changes;
}
function readObject(dir, row) {
    const bytes = fs.readFileSync(path.join(dir, row.after));
    assert.equal(sha(bytes), row.after);
    return bytes.toString();
}
function edit(s, anchor, next) {
    assert.equal(s.split(anchor).length, 2, anchor);
    return s.replace(anchor, next);
}

const nativeRows = readReview(source, sourcePin);
const probeRows = readReview(probe, probePin);
const events = nativeRows.find(row => row.path.endsWith("📜️events.wit"));
const reactor = nativeRows.find(row => row.path.endsWith("📜️reactor.wit"));
const bridge = nativeRows.find(row => row.path.includes("🪢️bridge/🦀️.rs"));
const leaf = probeRows.find(row => row.path.endsWith("📜️pane-poll-lifecycle.wit"));
const recordedLeaf = readObject(probe, leaf);
const wit = edit(recordedLeaf, "/// 🪟️ Dedicated platform poll facts; this interface is not exported or referenced yet.",
    "/// 🪟️ Dedicated platform poll facts and exact owner-bound settlement.");
const contract = edit(wit, "  }\n}", `  }
  variant pane-lifecycle-outcome {
    applied(pane-poll-input),
    rejected(pane-poll-input),
    pending(pane-poll-input),
  }
}`);
let eventSchema = edit(readObject(source, events), "  use pane-render-proof.{pane-refresh-request};",
    "  use pane-render-proof.{pane-refresh-request};\n  use pane-poll-lifecycle.{pane-poll-input};");
eventSchema = edit(eventSchema, "    pane-refresh(pane-refresh-event),",
    "    pane-refresh(pane-refresh-event),\n    pane-poll-lifecycle(pane-poll-input),");
let reactorSchema = edit(readObject(source, reactor), "  use pane-render-proof.{pane-render-outcome};",
    "  use pane-render-proof.{pane-render-outcome};\n  use pane-poll-lifecycle.{pane-lifecycle-outcome};");
reactorSchema = edit(reactorSchema, "    pane-render-outcome: option<pane-render-outcome>,",
    "    pane-render-outcome: option<pane-render-outcome>,\n    pane-lifecycle-outcome: option<pane-lifecycle-outcome>,");
const bounded = '    if events.len() > 1 { return Err(staging_fault("a reactor turn admits at most one event").into()); }';
let adapter = edit(readObject(source, bridge), bounded, bounded + `
    if matches!(events.first(), Some(semio_plugin_abi::wasip2::exports::semio::framework::reactor::Event::PanePollLifecycle(_))) {
        return Err(staging_fault("pane lifecycle poll ingress disabled").into());
    }`);
const accounting = "            wit::Event::PaneRefresh(event) => event.window.view_state.len()";
adapter = edit(adapter, accounting,
    "            wit::Event::PanePollLifecycle(event) => event.window_id.len().saturating_add(event.window_kind_id.len()),\n" + accounting);
const lift = "        W::PaneRefresh(payload) => {";
adapter = edit(adapter, lift,
    '        W::PanePollLifecycle(_) => unreachable!("pane lifecycle rejected before lifting"),\n' + lift);
const response = "        pane_render_outcome: result.pane_render_outcome.as_ref().map(kernel_pane_render_to_wit),";
adapter = edit(adapter, response, response + "\n        pane_lifecycle_outcome: None,");

fs.mkdirSync(out, { recursive: true });
const changes = [
    [leaf.path, null, contract],
    [events.path, events.after, eventSchema],
    [reactor.path, reactor.after, reactorSchema],
    [bridge.path, bridge.after, adapter],
].map(([target, before, content]) => {
    const after = sha(content);
    fs.writeFileSync(path.join(out, after), content);
    return { path: target, before, after, source: "object", stage: "host" };
});
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, sourcePin, probePin }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
