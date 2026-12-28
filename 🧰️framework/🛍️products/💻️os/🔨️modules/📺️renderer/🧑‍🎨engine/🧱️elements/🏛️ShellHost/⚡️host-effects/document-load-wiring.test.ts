import { expect, test } from "bun:test";
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { useApplyHostEffects } from "./🟦️.ts";
import { createDocumentSwitchesV1 } from "../🔀️document-switch/🟦️.ts";

test("an owned example load reaches the archive loader without a picker claim", async () => {
  const events: string[] = [];
  const plugin = { pluginId: "process", loadAppDocumentArchive() {} };
  const session = { pluginId: "process", instanceId: 1, app: { id: "process", label: "Process", windowKinds: [] }, viewState: {} };
  const owner = { plugin, session, browserActor: { refresh() {} } };
  const controller = new AbortController();
  const core: any = {
    documents: { documentSwitchesV1: createDocumentSwitchesV1() },
    loadedPlugins: [{ handle: plugin }], uiTerminologyRef: { current: {} }, uiLocaleRef: { current: "en" },
    historyStore: { update() {} }, loadDocumentPair: async () => { events.push("load"); return true; },
    isCurrentEffectOwner: () => true, refreshHistorySnapshot: async () => { events.push("history"); },
    captureEffectOwner: () => owner, dropForSealedInstance: () => false, sealedInstancesRef: { current: { sealed: () => false } },
    openDocumentSessionsRef: { current: new Map() }, contributorInstancesRef: { current: new Map() },
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: controller.signal, progress() {}, finish() {} }), notifyDocumentTransfer() {} } },
    documentLoadGateRef: { current: { markCancelling() {}, cancelling: () => false } },
    operationDocumentLoads: { begin: () => ({ signal: controller.signal, progress() {}, markCancelling() {}, finish: (ok: boolean) => { if (ok) events.push("finish"); } }) },
    focusedExampleProgramRef: { current: null }, exampleBeforePickByProgramRef: { current: new Map() }, committedExamplesByProgramRef: { current: new Map() },
    applyHostEffectsRef: { current: null }, spawnedAppsRef: { current: [] }, sessionRef: { current: session }, dispatch() {},
  };
  function Harness() { useApplyHostEffects(core); return null; }
  renderToString(createElement(Harness));
  await core.applyHostEffects([{ loadDocument: { pack: [1], spr: [2] }, operationOrigin: { receiver: 1, operation: 4n, generation: 1n } }], session, { kind: "none" }, owner);
  expect(events).toEqual(["load", "finish", "history"]);
});
