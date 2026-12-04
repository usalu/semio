/** 🧪 Validate the staged browser clipboard boundary against the real shell routing. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { captureSystemPaste, pasteActionWithRetainedFragment } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";

const scenario = JSON.parse(readFileSync(new URL("./process-actions-history.json", import.meta.url), "utf8"));
const arm = scenario.find(step => step.name.startsWith("BK4 "));
assert.deepEqual(arm.keys, ["Mod+v"]);
const payload = JSON.stringify([{ id: "dowel-drill", label: "Drill Dowel Hole" }]);
const handlers = [];
const document = {
  addEventListener(type, handler, options) { handlers.push({ type, handler, capture: options === true, once: options?.once }); },
  removeEventListener(type, handler) {
    const index = handlers.findIndex(entry => entry.type === type && entry.handler === handler);
    if (index >= 0) handlers.splice(index, 1);
  },
  dispatchEvent(event) {
    const route = handlers.filter(entry => entry.type === event.type).sort((a, b) => Number(b.capture) - Number(a.capture));
    for (const entry of route) {
      if (event.stopped) break;
      if (entry.once) this.removeEventListener(entry.type, entry.handler);
      entry.handler(event);
    }
  },
};
class DataTransfer {
  data = new Map();
  setData(type, value) { this.data.set(type, value); }
  getData(type) { return this.data.get(type) ?? ""; }
}
class ClipboardEvent {
  constructor(type, options) { this.type = type; this.clipboardData = options.clipboardData; this.isTrusted = false; }
  preventDefault() { this.defaultPrevented = true; }
  stopImmediatePropagation() { this.stopped = true; }
}
const window = { __editorShortcutWrites: ["previous Copy", payload], __h: { ok: assert.ok } };
await runInNewContext(arm.js, { window, document, DataTransfer, ClipboardEvent, setTimeout, clearTimeout });
const key = (trusted) => ({ type: "keydown", isTrusted: trusted, key: "v", metaKey: false, ctrlKey: true });
try {
  document.dispatchEvent(key(false));
  assert.equal(window.__editorPasteWitness.injected, false);
  let read;
  document.addEventListener("keydown", () => { read = captureSystemPaste(document); }, { once: true });
  document.dispatchEvent(key(true));
  const other = new DataTransfer();
  other.setData("text/plain", "unrelated system clipboard value");
  const event = new ClipboardEvent("paste", { cancelable: true, clipboardData: other });
  event.isTrusted = true;
  document.dispatchEvent(event);
  assert.equal(event.defaultPrevented, true);
  assert.equal(await read(), payload);
  const fragment = { schema: "process-steps", mediaType: { class: "text", form: "document" }, dslText: payload, sourceApp: "process3d" };
  assert.deepEqual(pasteActionWithRetainedFragment({ action: "paste" }, fragment, payload).args.fragment, fragment);
  assert.equal(window.__editorPasteWitness.trusted && window.__editorPasteWitness.injected, true);
} finally {
  window.__editorPasteWitness.clear();
}
console.log("The real shell paste handler received only the staged Cut payload");
