import { strict as assert } from "node:assert";
import { applyDownloadMediaExportEffect } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts";
import { admitProgramRetirementV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import { createSealedInstanceLedgerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
import { shellDialogOriginV1, shellEffectOwnerIsCurrentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🟦️.ts";

let clicks = 0;
globalThis.document = { createElement: () => ({ style: {}, click() { clicks++; }, remove() {} }), body: { appendChild() {} } };
globalThis.window = { setTimeout: (callback) => { callback(); return 1; } };
async function run(mode) {
  const instance = { pluginId: "pdf", instanceId: 7, app: { id: "pdf-editor", controllerId: "pdf-controller" }, viewState: {} };
  const origin = shellDialogOriginV1(instance, []), ledger = createSealedInstanceLedgerV1(), plugin = { pluginId: "pdf" };
  let releaseRead, markRead, finish, currentActor = true, persistedWhileSealed = false;
  const entered = new Promise(resolve => { markRead = resolve; });
  const gate = new Promise(resolve => { releaseRead = resolve; });
  const settled = new Promise(resolve => { finish = resolve; });
  const events = [], startClicks = clicks;
  const actor = { current: () => currentActor, mountedDownloadStep: async input => {
    events.push(input.action);
    if (input.action === "read") { markRead(); await gate; }
    return { operationId: input.operationId, generation: input.generation,
      acknowledged: input.action === "acknowledge", sourceClosed: input.action === "close" || input.action === "cancel",
      chunk: input.action === "read" ? { offset: "0", bytes: [42], outputClosed: true } : null };
  } };
  const owner = { plugin, session: instance, source: origin, presentation: origin, browserActor: actor };
  const current = () => actor.current() && shellEffectOwnerIsCurrentV1(owner, { presentation: origin, mounted: origin, primary: instance, spawned: [] });
  const args = {
    segmentedDownloadAbortRef: { current: new AbortController() }, sealedInstancesRef: { current: ledger },
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress() {}, finish }) } },
    uiLocaleRef: { current: "en" }, isCurrentEffectOwner: current, showTransientNoticeRef: { current() {} },
    effect: { downloadMediaExport: { filename: "neutral.bin", mimeType: "application/octet-stream", data: "91", encoding: "semio-claimed-handle-v1:4:1" } },
    baseSession: instance, effectOwner: owner,
  };
  if (mode === "stale") {
    currentActor = false;
    await assert.rejects(applyDownloadMediaExportEffect(args), /claimed-download-owner-retired/);
    assert.deepEqual(events, []); assert.equal(clicks, startClicks); return;
  }
  await applyDownloadMediaExportEffect(args);
  await entered;
  let admission;
  if (mode === "sealed") {
    admission = await admitProgramRetirementV1({
      owners: [instance], signal: new AbortController().signal, current: () => true,
      quiesce: async () => true,
      seal: () => { ledger.seal(plugin, instance.pluginId, instance.instanceId); return () => ledger.unseal(plugin, instance.pluginId, instance.instanceId); },
      persist: async () => { persistedWhileSealed = ledger.sealed(plugin, instance.pluginId, instance.instanceId); },
      confirmDiscard: async () => false,
    });
    assert(admission && persistedWhileSealed);
  }
  if (mode === "other") ledger.seal({}, instance.pluginId, instance.instanceId);
  releaseRead();
  await settled;
  await Promise.resolve();
  if (mode === "sealed") { assert.deepEqual(events, ["read", "cancel"]); assert.equal(clicks, startClicks); }
  else { assert.deepEqual(events, ["read", "acknowledge", "close"]); assert.equal(clicks, startClicks + 1); }
  admission?.release();
}
const oldError = console.error;
console.error = () => {};
try {
  for (const mode of ["live", "sealed", "stale", "other"]) await run(mode);
  const instance = { pluginId: "pdf", instanceId: 7 }, ledger = createSealedInstanceLedgerV1(), plugin = {};
  ledger.seal(plugin, "pdf", 7);
  const before = clicks;
  await applyDownloadMediaExportEffect({
    segmentedDownloadAbortRef: { current: new AbortController() }, sealedInstancesRef: { current: ledger },
    documentTransferRef: { current: {} }, uiLocaleRef: { current: "en" }, isCurrentEffectOwner: () => true,
    showTransientNoticeRef: { current() {} }, baseSession: instance, effectOwner: { plugin, session: instance },
    effect: { downloadMediaExport: { filename: "inline.txt", mimeType: "text/plain", data: "hello" } },
  });
  assert.equal(clicks, before + 1, "inline consumer branch remains unchanged");
} finally { console.error = oldError; }
console.log("Claimed consumer: live and unrelated seal publish, exact seal cancels, stale owner refuses, inline remains unchanged; persistence ran during the seal.");
