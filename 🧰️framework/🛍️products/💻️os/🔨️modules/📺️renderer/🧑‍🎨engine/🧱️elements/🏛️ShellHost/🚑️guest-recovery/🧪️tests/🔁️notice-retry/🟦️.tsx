/** 🔁️ "Try again" on a transfer notice after a guest restart: it acts on the successor instance, and the notice is withdrawn while there is none (successor chains checked with SQLite's recursive query as the independent oracle).
 * @see ../../🟦️.ts */
import { DatabaseSync } from "node:sqlite";
import Ajv from "ajv";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { EXPORT_MEDIA_FILE_ACTION_ID } from "@semio-tech/framework";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { buildScopeState } from "../../../📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
import { TransientNotice, type TransientNoticeViewV1 } from "../../../🍞️transient-notice/🟦️.tsx";
import { GuestSuccessorsV1, guestSuccessorsV1 } from "../../🟦️.ts";
import schema from "../../🧬️schema/🪦️successor-chains/🔣️.json";
import fixture from "../../🧫️fixtures/🪦️successor-chains/🔣️.json";

const picked = vi.hoisted(() => ({ files: [] as File[] }));
vi.mock("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async (original) => ({ ...(await original<object>()), requestFileSelectionV1: async () => picked.files, downloadMediaExportBytes: () => {} }));
afterEach(() => vi.restoreAllMocks());

function shell() {
  const media = { outputPort: "artifact:native", filename: "document.pdf", mediaType: "application/pdf", formatKind: "s.stdio.pdf@1.7" };
  const app = {
    id: "editor",
    io: { artifactSchema: "stdio.txt", ports: [{ id: media.outputPort, direction: "out", kindId: media.formatKind, mediaType: { class: "data", form: "document" } }], exportFormats: [media.formatKind], importFormats: [] },
    actions: [], commands: [{ id: EXPORT_MEDIA_FILE_ACTION_ID, args: Object.entries(media).map(([id, value]) => ({ id, default: value })) }], windowKinds: [], modes: [], breadcrumb: [],
  };
  const archive = { parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] };
  const handle = {
    pluginId: "bim",
    createApp: vi.fn(async () => 9),
    destroyApp: vi.fn(async () => {}),
    readAppDocumentArchive: vi.fn(async (_instanceId: number) => archive),
    loadAppDocumentArchive: vi.fn(async (_instanceId: number) => {}),
    readAppDocumentIdentity: vi.fn(async (instanceId: number): Promise<never> => { throw new Error(`no actor for instance ${instanceId}`); }),
  };
  const session = { pluginId: "bim", app, instanceId: 7, viewState: {} };
  const sessionRef = { current: session };
  const notices: { code: string; action: TransientNoticeViewV1["action"] }[] = [];
  const core = {
    hostMode: false, hostAppId: "host", landingAppId: "landing", resolveSyncTargetSession: () => session,
    session, sessionRef, uiLocaleRef: { current: "en" }, loadedPlugins: [{ handle }], loadedPluginsRef: { current: [{ handle }] }, pluginOpInFlightRef: { current: new Set<string>() },
    spacePrograms: [], historyStore: { get: () => ({}) }, dispatch: () => {}, directBrowserActorForSession: () => null,
    adoptPreparedPrimarySession: vi.fn(async (_appId: string, prepared: { instanceId: number; onPublished: () => void }) => {
      sessionRef.current = { ...session, instanceId: prepared.instanceId };
      prepared.onPublished();
    }),
    persistProgramDocumentRef: { current: async () => {} }, openDocumentSessionsRef: { current: new Map() },
    documentTransferFlightRef: { current: false }, documentTransfersRef: { current: new Map() }, documentTransferTasksRef: { current: [] }, taskManagerListenersRef: { current: new Set() },
    showTransientNoticeRef: { current: (_text: string, _kind: string, code: string, action: TransientNoticeViewV1["action"]) => void notices.push({ code, action }) },
  };
  const restart = () => {
    guestSuccessorsV1.lost(handle, 7);
    guestSuccessorsV1.adopted(handle, 7, 8);
    sessionRef.current = { ...session, instanceId: 8 };
  };
  return { handle, session, sessionRef, notices, restart, state: buildScopeState({ core } as unknown as Parameters<typeof buildScopeState>[0]) };
}

const shown = (action: TransientNoticeViewV1["action"]) => renderToStaticMarkup(<TransientNotice notice={{ id: 1, message: "failed", kind: "error", action }} closeLabel="Close" onClose={() => {}} />);

describe("retrying a document transfer after a guest restart", () => {
  it("follows the shared successor chains, and SQLite finds the same current instance", () => {
    expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(schema)(fixture)).toBe(true);
    const database = new DatabaseSync(":memory:");
    database.exec("CREATE TABLE link(instance INTEGER PRIMARY KEY, successor INTEGER)");
    for (const chain of fixture.cases) {
      const owner = {}, successors = new GuestSuccessorsV1();
      database.exec("DELETE FROM link");
      for (const event of chain.events) {
        if (event.successor === null) successors.lost(owner, event.instance);
        else successors.adopted(owner, event.instance, event.successor);
        database.prepare("INSERT OR REPLACE INTO link VALUES (?, ?)").run(event.instance, event.successor);
      }
      const last = database.prepare("WITH RECURSIVE walk(instance, step) AS (SELECT ?, 0 UNION ALL SELECT link.successor, step + 1 FROM walk JOIN link ON link.instance = walk.instance) SELECT instance FROM walk ORDER BY step DESC LIMIT 1").get(chain.asked) as { instance: number | null };
      expect(successors.current(owner, chain.asked), chain.name).toBe(chain.current);
      expect(last.instance, chain.name).toBe(chain.current);
    }
    database.close();
  });

  it("exports the document of the successor", async () => {
    const view = shell();
    vi.spyOn(console, "error").mockImplementation(() => {});
    view.handle.readAppDocumentArchive.mockRejectedValueOnce(new Error("no actor for instance 7"));
    await view.state.exportDocumentArchive();
    view.restart();
    view.notices[0]!.action!.run();
    await vi.waitFor(() => expect(view.notices.map((notice) => notice.code)).toEqual(["shell.documentTransfer.export-failed", "shell.documentTransfer.exported"]));
    expect(view.handle.readAppDocumentArchive.mock.calls.map(([instanceId]) => instanceId)).toEqual([7, 8]);
  });

  it("streams the media file of the successor", async () => {
    const view = shell();
    vi.spyOn(console, "error").mockImplementation(() => {});
    await view.state.exportMediaFile(view.session as never, () => view.sessionRef.current.instanceId === 7, EXPORT_MEDIA_FILE_ACTION_ID);
    view.restart();
    view.notices[0]!.action!.run();
    await vi.waitFor(() => expect(view.notices).toHaveLength(2));
    expect(view.handle.readAppDocumentIdentity.mock.calls.map(([instanceId]) => instanceId)).toEqual([7, 8]);
  });

  it("imports the picked file beside the successor", async () => {
    const view = shell();
    vi.spyOn(console, "warn").mockImplementation(() => {});
    picked.files = [new File([encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] }).slice().buffer], "house.semio-archive")];
    view.handle.loadAppDocumentArchive.mockRejectedValueOnce(new Error("no actor for instance 7"));
    await view.state.importDocumentArchive();
    view.restart();
    view.notices[0]!.action!.run();
    await vi.waitFor(() => expect(view.notices.map((notice) => notice.code)).toEqual(["shell.documentTransfer.import-failed", "shell.documentTransfer.imported"]));
    expect(view.sessionRef.current.instanceId).toBe(9);
  });

  it("withdraws the notice while the failed instance has no successor", async () => {
    const view = shell();
    vi.spyOn(console, "error").mockImplementation(() => {});
    view.handle.readAppDocumentArchive.mockRejectedValueOnce(new Error("no actor for instance 7"));
    await view.state.exportDocumentArchive();
    const { action } = view.notices[0]!;
    expect(shown(action)).toContain("failed");
    guestSuccessorsV1.lost(view.handle, 7);
    expect(shown(action)).toBe("");
    action!.run();
    expect(view.handle.readAppDocumentArchive).toHaveBeenCalledTimes(1);
    guestSuccessorsV1.adopted(view.handle, 7, 8);
    expect(shown(action)).toContain("failed");
  });
});
