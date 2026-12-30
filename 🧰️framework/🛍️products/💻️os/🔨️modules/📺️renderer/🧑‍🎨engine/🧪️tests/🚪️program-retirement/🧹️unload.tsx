/** 🧹️ Native artifact drafts participate in the actual browser unload guard. */
import * as React from "react";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import Ajv from "ajv";
import fixture from "./🧹️unload.json";
import updateHolds from "./update-hold.json";
import { useShellProgramUnloadGuardV1 } from "../../🧱️elements/🏛️ShellHost/🚪️program-retirement/🧹️unload/🟦️.tsx";
import { panelJsonFromState } from "../../🧱️elements/🛠️ShellHelpers/📌️panel/🟦️.ts";
function mountGuard(read: () => boolean) {
  const scope = createShellScope({ shellId: "unload", storage: createMemoryStoragePort(), initialLocale: "en" });
  return renderHook(read, { wrapper: ({ children }) => <ShellScopeProvider scope={scope}>{children}</ShellScopeProvider> });
}
afterEach(cleanup);
it("validates neutral unload scenarios", () => expect(new Ajv().validate(fixture.schema, fixture.cases)).toBe(true));
for (const row of fixture.cases) it(row.id, () => {
  const app = { id: "txt", io: { artifactSchema: row.artifact ? "stdio.txt" : "" } }, handle = { pluginId: "stdio" };
  const session = { pluginId: "stdio", instanceId: 7, app, viewState: {} };
  const statuses = row.status === "missing" ? {} : { document: { persisted: row.status === "saved", pendingMutations: row.status === "pending" ? 1 : 0, ...(row.status === "failed" ? { writeFailure: { code: "folder-write-failed" } } : {}) } };
  const attachedSession = { ...session, ...(row.attachmentMismatch === "app" ? { app: { id: "other" } } : {}), ...(row.attachmentMismatch === "instance" ? { instanceId: 8 } : {}) };
  const options = { loaded: [{ handle, manifest: { apps: [app] } }], session, attachments: new Map(row.attached ? [["document", { plugin: handle, session: attachedSession }]] : []), statuses };
  mountGuard(() => useShellProgramUnloadGuardV1(options as unknown as Parameters<typeof useShellProgramUnloadGuardV1>[0]));
  const event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event);
  expect(event.defaultPrevented).toBe(row.blocked);
  const oracle = row.artifact && (!row.attached || row.attachmentMismatch !== "none") || row.attached && row.status !== "saved";
  expect(new Ajv().validate({ const: oracle }, row.blocked)).toBe(true);
});
it("protects an unbound background editor and removes its listener after it is saved", () => {
  const hostApp = { id: "home" }, app = { id: "txt", io: { artifactSchema: "stdio.txt" } }, hostHandle = { pluginId: "host" }, handle = { pluginId: "stdio" };
  const host = { pluginId: "host", instanceId: 1, app: hostApp, viewState: { panelJson: panelJsonFromState({ activePanelTab: "main", spawnedApps: [{ id: "guest", pluginId: "stdio", appId: "txt", instanceId: 7, label: "Draft", breadcrumb: [] }] }) } };
  const target = { pluginId: "stdio", instanceId: 7, app, viewState: {} };
  const options = { loaded: [{ handle: hostHandle, manifest: { apps: [hostApp] } }, { handle, manifest: { apps: [app] } }], session: host, attachments: new Map(), statuses: {} as Record<string, unknown> };
  const view = mountGuard(() => useShellProgramUnloadGuardV1(options as unknown as Parameters<typeof useShellProgramUnloadGuardV1>[0]));
  let event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event); expect(event.defaultPrevented).toBe(true);
  options.attachments.set("document", { plugin: handle, session: target }); options.statuses.document = { persisted: true, pendingMutations: 0 }; view.rerender();
  event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event); expect(event.defaultPrevented).toBe(false);
});
it("does not mistake the same numeric instance on another handle for an attachment", () => {
  const app = { id: "txt", io: { artifactSchema: "stdio.txt" } }, handle = { pluginId: "stdio" }, other = { pluginId: "stdio" }, session = { pluginId: "stdio", instanceId: 7, app, viewState: {} };
  mountGuard(() => useShellProgramUnloadGuardV1({ loaded: [{ handle, manifest: { apps: [app] } }], session, attachments: new Map([["document", { plugin: other, session }]]), statuses: { document: { persisted: true, pendingMutations: 0 } } } as unknown as Parameters<typeof useShellProgramUnloadGuardV1>[0]));
  const event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event); expect(event.defaultPrevented).toBe(true);
});

it("validates neutral update hold scenarios", () => expect(new Ajv().validate({ type: "array", items: { type: "object", required: ["id", "next", "result"], properties: { id: { type: "string" }, next: { enum: ["failed", "saved", "unmounted"] }, result: { enum: ["rejected", "resolved"] } }, additionalProperties: false } }, updateHolds)).toBe(true));
for (const row of updateHolds) it(`holds update when ${row.id}`, async () => {
  const app = { id: "txt", io: { artifactSchema: "stdio.txt" } }, handle = { pluginId: "stdio" }, session = { pluginId: "stdio", instanceId: 7, app, viewState: {} };
  const statuses: Record<string, unknown> = { document: { persisted: false, pendingMutations: 1 } };
  const options = { loaded: [{ handle, manifest: { apps: [app] } }], session, attachments: new Map([["document", { plugin: handle, session }]]), statuses };
  const view = mountGuard(() => useShellProgramUnloadGuardV1(options as unknown as Parameters<typeof useShellProgramUnloadGuardV1>[0]));
  const prepare = () => {
    const pending: Promise<unknown>[] = [];
    window.dispatchEvent(new CustomEvent("semio:before-update", { detail: { waitUntil: (promise: Promise<unknown>) => pending.push(promise) } }));
    expect(pending).toHaveLength(1);
    return Promise.all(pending);
  };
  vi.useFakeTimers();
  try {
    const first = prepare();
    const outcome = first.then(() => "resolved", () => "rejected");
    if (row.next === "unmounted") view.unmount();
    else {
      statuses.document = row.next === "failed" ? { persisted: false, pendingMutations: 1, writeFailure: { code: "write-not-confirmed" } } : { persisted: true, pendingMutations: 0 };
      view.rerender();
    }
    await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(await Promise.race([outcome, Promise.resolve("pending")])).toBe(row.result);
    if (row.next === "failed") {
      statuses.document = { persisted: false, pendingMutations: 1 };
      view.rerender();
      const retried = prepare();
      const retryOutcome = retried.then(() => "resolved", () => "rejected");
      await act(async () => { await vi.advanceTimersByTimeAsync(100); });
      expect(await Promise.race([retryOutcome, Promise.resolve("pending")])).toBe("pending");
      statuses.document = { persisted: true, pendingMutations: 0 };
      view.rerender();
      await act(async () => { await vi.advanceTimersByTimeAsync(100); });
      await expect(retried).resolves.toEqual([undefined]);
    }
  } finally { vi.useRealTimers(); }
});
