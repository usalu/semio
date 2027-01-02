import { expect, test, vi } from "vitest";
import { NATURAL_FILE_PORT_ID, OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID } from "@semio-tech/framework";
import { encodePackValue } from "@semio-tech/framework/packs";
import { buildScopeState } from "../📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
import fixture from "./natural-save-task.json";

function harness(app = { id: "example", windowKinds: [] as { id: string; bodyKey: string }[] }, handle: { pluginId: string } = { pluginId: fixture.owner }) {
  const target = { pluginId: fixture.owner, instanceId: 1, app, viewState: {} };
  const loaded = [{ handle }];
  const transfers = { current: new Map<string, { abort: AbortController }>() };
  const tasks = { current: [] as { lane: string; owner: string }[] };
  const seen: { lane: string; owner: string }[] = [];
  const release = vi.fn();
  const core = {
    persistProgramDocumentRef: { current: null }, openKeptDocumentRef: { current: null },
    localCatalogRef: { current: { documents: [] } }, openDocumentSessionsRef: { current: new Map() },
    loadedPlugins: loaded, loadedPluginsRef: { current: loaded }, resolveSyncTargetSession: () => target,
    sessionRef: { current: target }, hostAppId: "host", landingAppId: "landing", documentTransferFlightRef: { current: false },
    documentTransfersRef: transfers, documentTransferTasksRef: tasks,
    taskManagerListenersRef: { current: new Set([() => seen.push(...tasks.current)]) },
    sealedInstancesRef: { current: { sealed: () => false } }, pluginOpInFlightRef: { current: new Set() },
    historyStore: { get: () => ({}) }, showTransientNoticeRef: { current: vi.fn() },
    uiLocaleRef: { current: "en" }, scope: { ownsPage: false, rootRef: { current: null } },
    documentAttachmentLane: () => ({ drain: () => Promise.resolve() }),
    extraWindowInstancesRef: { current: [{ id: "another-drawing" }] },
    treeWindowSchedulerRef: { current: { deferResourceContinuations: vi.fn((_bodies: string[]) => release) } },
  };
  return { core, transfers, tasks, seen, release, save: buildScopeState({ core: core as never, currentOwner: () => true }).saveNaturalFile };
}

const exportTask = { lane: fixture.lane, owner: fixture.owner };
const exportedFile = {
  descriptor: encodePackValue({
    portId: NATURAL_FILE_PORT_ID,
    kindId: fixture.format.formatKind,
    wire: { kind: "binary", format_kind: fixture.format.formatKind },
  }),
  data: Uint8Array.of(2),
};

test("natural save publishes an export task and clears it after refusal", async () => {
  const { core, transfers, tasks, seen, save } = harness();
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    await save();
    expect(seen).toContainEqual(expect.objectContaining(exportTask));
    expect(transfers.current.size).toBe(0);
    expect(tasks.current).toEqual([]);
    expect(core.documentTransferFlightRef.current).toBe(false);
  } finally { log.mockRestore(); }
});

for (const interruption of fixture.interruptions) test(`natural save releases deferred resources after ${interruption}`, async () => {
  const exportStarted = Promise.withResolvers<void>();
  const exported = Promise.withResolvers<{ descriptor: Uint8Array; data: Uint8Array }>();
  const args = Object.entries(fixture.format).map(([id, value]) => ({ id, default: value }));
  const app = {
    id: "example", windowKinds: [{ id: "drawing", bodyKey: "drawing-editor" }],
    actions: [OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID].map(id => ({ id, args })),
    io: { importFormats: [fixture.format.formatKind], exportFormats: [fixture.format.formatKind] },
  };
  const handle = {
    pluginId: fixture.owner,
    readAppDocumentIdentity: async (id: number) => ({ app_instance_id: id, parent_document_id: "drawing" }),
    readAppDocumentArchive: async () => ({ parent_pack: Uint8Array.of(7), parent_spr: Uint8Array.of(7, 7), members: [] }),
    exportAppMedia: vi.fn(() => {
      exportStarted.resolve();
      return exported.promise;
    }),
  };
  const { core, transfers, tasks, seen, release, save } = harness(app, handle);
  core.openDocumentSessionsRef.current.set("other", { plugin: handle, session: { instanceId: 2, app }, documentId: "drawing" });
  const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
  const saving = save();
  try {
    await Promise.race([exportStarted.promise, saving.then(() => { throw Error("The save closed before media export"); })]);
    expect(seen).toContainEqual(expect.objectContaining(exportTask));
    expect(core.treeWindowSchedulerRef.current.deferResourceContinuations).toHaveBeenCalledExactlyOnceWith(["window:drawing", "window:another-drawing"]);
    expect(release).not.toHaveBeenCalled();
    expect(core.documentTransferFlightRef.current).toBe(true);
    if (interruption === "cancel") transfers.current.values().next().value!.abort.abort();
    else core.loadedPluginsRef.current = [];
    exported.resolve(exportedFile);
    await saving;
    expect(click).not.toHaveBeenCalled();
    expect(release).toHaveBeenCalledOnce();
    expect(transfers.current.size).toBe(0);
    expect(tasks.current).toEqual([]);
    expect(core.documentTransferFlightRef.current).toBe(false);
  } finally {
    exported.resolve(exportedFile);
    await saving;
    click.mockRestore();
  }
});
