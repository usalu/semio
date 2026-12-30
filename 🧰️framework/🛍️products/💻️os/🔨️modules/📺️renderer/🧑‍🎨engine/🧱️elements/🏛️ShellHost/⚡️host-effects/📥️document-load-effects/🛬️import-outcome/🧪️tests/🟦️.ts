import { describe, expect, test } from "bun:test";
import { applyLoadDocumentEffect, applyRequestFileOpenEffect } from "../../🟦️.ts";
import { identicalImportTextV1, noteImportEffectV1 } from "../../🛬️import-outcome/🟦️.ts";
import { SelectedFileRegistryV1 } from "../../../🎟️selected-file-operations/🟦️.ts";
import { preselectedEffectV1 } from "../../../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";
import { createSessionWorkLedgerV1 } from "../../../../🔀️surface-switch/🟦️.ts";
import { createProgramHistoryStoreV1, programHistoryKeyV1 } from "../../../../🪟️spawned-program/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const archive = (text: string) => ({ parent_pack: [...new TextEncoder().encode(text)], parent_spr: [], members: [] });

async function chosen(row: (typeof fixture.chain)[number]) {
  const messages: string[] = [];
  let document = archive("old");
  const history = createProgramHistoryStoreV1<unknown>();
  const app = { id: "editor", controllerId: "block", label: "Block 3D", actions: [], windowKinds: [], modes: [] };
  const session = { pluginId: "block", instanceId: 7, app, viewState: {} };
  const effectOwner = { inputSeq: 1, session } as Record<string, unknown>;
  const handle = {
    pluginId: "block",
    subscribeOperationCompletions: () => () => {},
    subscribeOperationTerminals: () => () => {},
    readAppDocumentArchive: async (id: number) => (id === 7 ? document : archive("empty")),
    createApp: async () => 8,
    destroyApp: async () => {},
    loadAppDocumentArchive: async () => {},
    handleAction: async () => {
      if (row.delivery === "with-reply") await answer();
      else if (row.delivery === "after-settle") setTimeout(() => void answer(), 20);
      return { output: { operationId: "42", generation: "7" }, requestedEffects: [] };
    },
  };
  effectOwner.plugin = handle;
  const core = {
    sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, operationRevealDelay: 1_000, onActionRef: { current: async () => ({ kind: "applied" }) },
    awaitOperationSettle: async () => ({ instanceId: 7, operation: 42n, requestedEffects: [] }),
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress() {}, finish() {} }), notifyDocumentTransfer: (notice: string) => { if (notice !== "importing") messages.push(notice); } } },
    documentLoadGateRef: { current: { markCancelling() {}, cancelling: () => false } }, documents: { documentSwitchesV1: { current: () => null } }, sessionRef: { current: null },
    focusedExampleProgramRef: { current: null }, exampleBeforePickByProgramRef: { current: new Map() }, committedExamplesByProgramRef: { current: new Map() }, dispatch() {}, refreshUi: async () => {},
    historyStore: history, uiLocaleRef: { current: "en" }, captureProgramEffectOwner: () => effectOwner, isCurrentEffectOwner: () => true,
    holdTransientNotice: (message: string) => { messages.push(message); return () => {}; },
  };
  const answer = async () => {
    if (row.answer === "refusal") {
      messages.push(fixture.refusal);
      noteImportEffectV1(handle, 7, { notify: { message: fixture.refusal } });
    } else if (row.answer === "identical") {
      noteImportEffectV1(handle, 7, { publishEvent: { topic: fixture.topic } });
    } else if (row.answer === "document") {
      await applyLoadDocumentEffect({
        loadedPlugins: [{ handle }], uiTerminologyRef: { current: "native" }, uiLocaleRef: core.uiLocaleRef, historyStore: history, isCurrentEffectOwner: () => true, baseSession: session, core, effectOwner, selectedFileOperations: new SelectedFileRegistryV1(),
        effect: { loadDocument: { pack: [1], spr: [2] } },
        loadDocumentPair: async () => { await new Promise((resolve) => setTimeout(resolve, 20)); document = archive(row.file); return true; },
        refreshHistorySnapshot: async () => { history.update((all) => ({ ...all, [programHistoryKeyV1(session)]: { canUndo: true, entries: { a: { seq: 1, editId: "import", applied: true } } } })); },
      } as never);
    }
  };
  const effect = preselectedEffectV1({ requestFileOpen: { accept: ".zip,.json,.txt", readAs: "dataUrl", importAction: "importSnapshot", multiple: false, maxFileBytes: 1_024 } }, [new File([row.file], row.file)]);
  await applyRequestFileOpenEffect({
    loadedPlugins: [{ handle, manifest: { examples: [] } }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect, baseSession: session, core, effectOwner,
    applyDeferredResponse: async () => {}, selectedFileOperations: new SelectedFileRegistryV1(), uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: (message: string) => messages.push(message) }, originWindow: null,
  } as never);
  await new Promise((resolve) => setTimeout(resolve, row.wait));
  return messages;
}

describe("from the chosen file to the one message", () => {
  for (const row of fixture.chain) test(`${row.file}, ${row.answer} ${row.delivery}`, async () => {
    expect(await chosen(row)).toEqual(row.messages);
  }, row.wait + 5_000);
  test("says in German that the file equals the document", () => {
    for (const row of fixture.identical) expect(identicalImportTextV1(row.file, row.document, row.locale)).toBe(row.message);
  });
});
