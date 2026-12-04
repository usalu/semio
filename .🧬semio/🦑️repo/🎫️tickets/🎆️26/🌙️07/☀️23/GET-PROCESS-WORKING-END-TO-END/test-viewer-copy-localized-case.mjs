/** 🌐️ Checks the generated Viewer Copy locale case and its exact clipboard predicate. */
import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const [scenarioFile, expectedFile] = process.argv.slice(2);
const scenario = JSON.parse(readFileSync(scenarioFile, "utf8"));
const expected = readFileSync(expectedFile, "utf8");
const german = scenario.find(step => step.name === "VC size activate localized Viewer Copy");
const verdict = scenario.find(step => step.name === "VC size copies exact large text once in German");
assert.ok(german && verdict, "German Viewer Copy must have a separate invocation and verdict");
assert.ok(scenario.some(step => step.name === "VC size choose German via labelled Settings"));
const oracle = createHash("sha256").update(expected).digest("hex");
const assertions = {
  until: async predicate => { const result = predicate(); assert.ok(result, "no clipboard write"); return result; },
  ok: assert.ok,
  json: JSON.stringify,
};
const clicked = [];
const window = { __sizeCopyWrites: ["previous language"], __h: { ...assertions, click: async label => clicked.push(label) } };
await runInNewContext(german.js, { window });
assert.deepEqual(clicked, ["Kopieren"]);
assert.equal(window.__sizeCopyWrites.length, 0);
const check = writes => runInNewContext(verdict.js, { window: { __sizeCopyWrites: writes, __h: assertions }, TextEncoder, crypto: webcrypto });
assert.deepEqual(JSON.parse(await check([expected])), { expectedSteps: 200, bytes: Buffer.byteLength(expected), sha: oracle });
await assert.rejects(() => check([]), /no clipboard write/);
await assert.rejects(() => check([expected, expected]), /exactly one clipboard write/);
await assert.rejects(() => check([expected.replace("s0000", "z0000")]), /differs from the native oracle/);

for (const [actionsLabel, commandLabel] of [["Actions", "Command"], ["Aktionen", "Befehl"]]) {
  let paneOpen = false;
  let commandOpen = false;
  const toggle = { innerText: actionsLabel, click: () => { paneOpen = true; }, id: "toggle", getAttribute: name => ({ "aria-controls": "pane", "aria-expanded": String(paneOpen) }[name]) };
  const tab = { click: () => { commandOpen = true; }, getAttribute: name => name === "aria-pressed" ? String(commandOpen) : null };
  const document = {
    getElementById: id => id === "toggle" ? toggle : null,
    querySelectorAll: selector => selector.includes("window-pane-chrome-toggle") ? [toggle] : commandOpen ? [{}] : [],
    querySelector: selector => selector.includes("window-action-pane") ? (paneOpen ? {} : null) : selector.includes(`aria-label="${commandLabel}"`) ? tab : null,
  };
  const scope = { window: { addEventListener() {} }, URL: { createObjectURL() {} }, HTMLInputElement: class {}, HTMLAnchorElement: class {}, document };
  const source = readFileSync(new URL("./actions-preload.js", import.meta.url), "utf8");
  runInNewContext(`(${source})()`, scope);
  scope.window.__h.until = assertions.until;
  await scope.window.__h.surfaces();
  assert.ok(paneOpen && commandOpen, `could not open ${actionsLabel}/${commandLabel}`);
}
console.log("English and German Actions opened; exact localized Copy passed and missing, duplicate and changed writes were rejected");
