import { strict as assert } from "node:assert";
import { applyDownloadMediaExportEffect } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts";
import { admitProgramRetirementV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import { shellDialogOriginV1, shellEffectOwnerIsCurrentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🟦️.ts";

let clicks = 0;
globalThis.document = { createElement: () => ({ style: {}, click() { clicks++; }, remove() {} }), body: { appendChild() {} } };
globalThis.window = { setTimeout: (callback) => { callback(); return 1; } };
const instance = { pluginId: "pdf", instanceId: 7, app: { id: "pdf-editor", controllerId: "pdf-controller" }, viewState: {} };
const origin = shellDialogOriginV1(instance, []);
let sealed = false, releaseRead, markRead, finish;
const entered = new Promise(resolve => { markRead = resolve; });
const gate = new Promise(resolve => { releaseRead = resolve; });
const settled = new Promise(resolve => { finish = resolve; });
const events = [], plugin = { pluginId: "pdf" };
const actor = { current: () => true, mountedDownloadStep: async input => {
  events.push(input.action);
  if (input.action === "read") { markRead(); await gate; }
  return { operationId: input.operationId, generation: input.generation,
    acknowledged: input.action === "acknowledge", sourceClosed: input.action === "close" || input.action === "cancel",
    chunk: input.action === "read" ? { offset: "0", bytes: [42], outputClosed: true } : null };
} };
const owner = { plugin, session: instance, source: origin, presentation: origin, browserActor: actor };
const current = () => actor.current() && shellEffectOwnerIsCurrentV1(owner, { presentation: origin, mounted: origin, primary: instance, spawned: [] });
const task = { signal: new AbortController().signal, progress() {}, finish };
await applyDownloadMediaExportEffect({
  segmentedDownloadAbortRef: { current: new AbortController() },
  documentTransferRef: { current: { trackDocumentTransfer: () => task } },
  uiLocaleRef: { current: "en" }, isCurrentEffectOwner: current,
  showTransientNoticeRef: { current() {} },
  effect: { downloadMediaExport: { filename: "neutral.bin", mimeType: "application/octet-stream", data: "91", encoding: "semio-claimed-handle-v1:4:1" } },
  baseSession: instance, effectOwner: owner,
});
await entered;
let persistedWhileSealed = false;
const admission = await admitProgramRetirementV1({
  owners: [instance], signal: new AbortController().signal, current: () => true,
  quiesce: async () => true,
  seal: () => { sealed = true; return () => { sealed = false; }; },
  persist: async () => { persistedWhileSealed = sealed; },
  confirmDiscard: async () => false,
});
assert(admission && sealed && persistedWhileSealed);
assert(current(), "the actual source-owner comparator alone has no sealed argument");
releaseRead();
await settled;
assert.deepEqual(events, ["read", "acknowledge", "close"]);
assert.equal(clicks, 1, "baseline: the current consumer publishes while the fake owner is sealed but not destroyed");
admission.release();
assert(!sealed);
console.log("Actual claimed-download consumer and retirement admission: sealed-before-destroy fixture still publishes; persistence runs during the seal. Stubbed owner and actor; not a PDF inline or live host proof.");
