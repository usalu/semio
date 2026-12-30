import { test } from "node:test";
import assert from "node:assert/strict";
import { installHeaderObserver } from "./ifc-firefox-header-probe.mjs";

test("observer records only detection and cancels once only while enabled", () => {
  let callback, disconnected = false, clicks = 0;
  const status = { textContent: "" }, cancel = { disabled: false, getClientRects: () => [1], click: () => clicks++ };
  globalThis.document = { querySelector: key => key === "#status" ? status : cancel };
  globalThis.window = {};
  globalThis.MutationObserver = class { constructor(cb) { callback = cb; } observe() {} disconnect() { disconnected = true; } };
  installHeaderObserver(true);
  status.textContent = "Reading IFC header 2 / 10"; callback();
  status.textContent = "Checking IFC header 5 / 10"; callback();
  status.textContent = "Parsing IFC"; callback();
  assert.equal(clicks, 1);
  assert.deepEqual(window.__ifcHeaderProbe.evidence, { progress: ["Reading IFC header 2 / 10", "Checking IFC header 5 / 10"], cancel: { phase: "Reading IFC header 2 / 10", enabled: true } });
  window.__ifcHeaderProbe.stop(); assert.equal(disconnected, true);
  cancel.disabled = true; installHeaderObserver(true);
  status.textContent = "Reading IFC header 1 / 2"; callback();
  assert.equal(window.__ifcHeaderProbe.evidence.cancel, null);
  assert.equal(clicks, 1);
  installHeaderObserver(false); callback(); assert.equal(window.__ifcHeaderProbe.evidence.cancel, null);
});
