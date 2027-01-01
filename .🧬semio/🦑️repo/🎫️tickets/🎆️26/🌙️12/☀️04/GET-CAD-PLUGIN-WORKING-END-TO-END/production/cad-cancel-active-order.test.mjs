import assert from "node:assert/strict";
import test from "node:test";
import { JSDOM } from "jsdom";
import { assertActiveCancelOrder, installActiveCancelReadProbe } from "./cad-cancel-active-order.mjs";

test("proves abort and detachment while a subsequent read is held", () => {
  const events = new EventTarget();
  const controller = new AbortController();
  const trace = [];
  for (const name of ["held", "trusted-cancel", "detached"]) events.addEventListener(name, () => trace.push(name));
  controller.signal.addEventListener("abort", () => trace.push("reader-abort"), { once: true });
  events.addEventListener("trusted-cancel", () => controller.abort());
  events.dispatchEvent(new Event("held"));
  events.dispatchEvent(new Event("trusted-cancel"));
  events.dispatchEvent(new Event("detached"));
  assert.doesNotThrow(() => assertActiveCancelOrder(trace));
});

test("rejects completion without interrupting the held read", () => {
  assert.throws(() => assertActiveCancelOrder(["held", "trusted-cancel", "detached"]), /reader-abort/u);
});

test("rejects abort before the trusted input, after detach, or after read release", () => {
  for (const trace of [
    ["held", "reader-abort", "trusted-cancel", "detached"],
    ["held", "trusted-cancel", "detached", "reader-abort"],
    ["held", "trusted-cancel", "read-released", "reader-abort", "detached"],
  ]) assert.throws(() => assertActiveCancelOrder(trace), /reader-abort|held read/u);
});

test("browser probe holds only the exact fixture's second slice", async () => {
  const { window } = new JSDOM("<ul><li></li></ul>", { runScripts: "outside-only" });
  try {
    const bytes = 422252;
    window.eval("(" + installActiveCancelReadProbe + ")({ name: 'copy.json', bytes: " + bytes + " })");
    const file = new window.File([new Uint8Array(bytes)], "copy.json");
    const trace = window.__cadActiveCancel.trace;
    window.__cadActiveCancel.watchTask(window.document.querySelector("li"));
    const first = new window.FileReader();
    first.readAsArrayBuffer(file.slice(0, 256 * 1024));
    assert.deepEqual([...trace], []);
    const second = new window.FileReader();
    second.readAsArrayBuffer(file.slice(256 * 1024, bytes));
    assert.deepEqual([...trace], ["held"]);
    assert.equal(second.readyState, window.FileReader.EMPTY);
    second.abort();
    assert.deepEqual([...trace], ["held", "reader-abort"]);
  } finally { window.close(); }
});
