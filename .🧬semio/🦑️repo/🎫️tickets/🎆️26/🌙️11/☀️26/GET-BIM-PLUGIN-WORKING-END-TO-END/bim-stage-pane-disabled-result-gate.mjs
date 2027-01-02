import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const out = path.join(gen, "bim-pane-disabled-result-gate-stage");
const layers = {
  worker: ["schedule-outline-disabled-pane-lifecycle", "3fa552feb103b461d9f9c27e28a212f4bcaab9c8c3637bd81e1b8c6aee39dd69"],
  unicode: ["bim-pane-wire-unicode-stage", "93c497f819a61ed7e8d2ddbcc55c7d5076536b133cbb33c135619962e9461fb1"],
  wit: ["bim-pane-lifecycle-wit-stage", "f8fd3d920f69a5a4d97ff836441ac2b98190ccf2a09fb4e72116915804df9497"],
  wasmtime: ["bim-pane-native-refresh-reviewed-candidate", "b8f75322e32d7563a38d73510646a73639ee8347620d7c866fc55e84be8c2dae"],
};
const sha = bytes => Bun.SHA256.hash(bytes, "hex");

function object(layer, suffix) {
    const [name, pin] = layer;
    const dir = path.join(gen, name);
    const bytes = fs.readFileSync(path.join(dir, "review.json"));
    assert.equal(sha(bytes), pin, name);
    const row = JSON.parse(bytes.toString()).changes.find(row => row.path.endsWith(suffix));
    assert(row, suffix);
    const source = fs.readFileSync(path.join(dir, row.after));
    assert.equal(sha(source), row.after, row.path);
    return { row, source: source.toString() };
}

function edit(s, before, after) {
    assert.equal(s.split(before).length, 2, before);
    return s.replace(before, () => after);
}
function change(layer, suffix, transform) {
    const { row, source } = object(layer, suffix);
    const result = transform(source);
    const after = sha(result);
    fs.writeFileSync(path.join(out, after), result);
    return { stage: "host", path: row.path, before: row.after, after, source: "object" };
}

fs.mkdirSync(out, { recursive: true });
assert(object(layers.wit, "/📜️reactor.wit").source.includes("pane-lifecycle-outcome: option<pane-lifecycle-outcome>"));
const changes = [
    change(layers.unicode, "/pane-lifecycle.ts", s => edit(s, "const PANE_LIFECYCLE_POLL_ENABLED = false;", [
        "const PANE_LIFECYCLE_POLL_ENABLED = false;",
        "",
        "/** 🧱 Rejects a lifecycle result while production pane poll is disabled. */",
        "export function assertPaneLifecycleResultAllowed(outcome: unknown): void {",
        '  if (!PANE_LIFECYCLE_POLL_ENABLED && outcome !== undefined && outcome !== null) throw Error("pane-lifecycle-result-disabled");',
        "}",
    ].join("\n"))),
    change(layers.worker, "/🛤️poll-lanes/🟦️.ts", s => {
        s = edit(s, "import { assertPaneLifecyclePollAllowed }", "import { assertPaneLifecyclePollAllowed, assertPaneLifecycleResultAllowed }");
        return edit(s, "      this.session.naturalSourceReceipts?.keep(naturalSourceReceiptV1(browserActorTurnResult(value).commandIngress, false).ingress);", [
            "      const result = browserActorTurnResult(value);",
            "      assertPaneLifecycleResultAllowed(result.paneLifecycleOutcome);",
            "      this.session.naturalSourceReceipts?.keep(naturalSourceReceiptV1(result.commandIngress, false).ingress);",
        ].join("\n"));
    }),
    change(layers.wasmtime, "/🗂️wasmtime-guest-runtime-and-codec-dispatch/🦀️.rs", s => {
        const before = "        let emitted_patches: Vec<wit_ui::UiPatch> = std::mem::take(&mut store.data_mut().emit_patch_sink);";
        return edit(s, before, [
            before,
            "        if wit_turn_result.pane_lifecycle_outcome.is_some() {",
            '            return Err(TurnFault::Trapped("pane lifecycle result disabled".into()));',
            "        }",
        ].join("\n"));
    }),
];
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
