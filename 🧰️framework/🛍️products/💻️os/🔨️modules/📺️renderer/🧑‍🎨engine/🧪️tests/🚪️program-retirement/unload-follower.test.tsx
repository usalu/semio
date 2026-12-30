import * as React from "react";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { act, cleanup, renderHook } from "@testing-library/react";
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it, vi } from "vitest";
import { documentsForShellV1 } from "../../🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { useShellProgramUnloadGuardV1 } from "../../🧱️elements/🏛️ShellHost/🚪️program-retirement/🧹️unload/🟦️.tsx";
import cases from "./unload-follower.json";
afterEach(() => { cleanup(); vi.useRealTimers(); });
it.each(cases)("ignores idle follower failures when writer is $writer", async ({ writer, followerPending, blocked, failure }) => {
  vi.useFakeTimers();
  const scope = createShellScope({ shellId: "follower-unload", storage: createMemoryStoragePort(), initialLocale: "en" });
  const statuses: Record<string, unknown> = {
    follower: { persisted: true, pendingMutations: followerPending, writeFailure: { code: "browser-follower" } },
    writer: writer === "saved" ? { persisted: true, pendingMutations: 0 } : writer === "pending" ? { persisted: false, pendingMutations: 1 } : { persisted: false, pendingMutations: 1, writeFailure: { code: "write-not-confirmed" } },
  };
  const options = { loaded: [], session: null, attachments: new Map([["follower", {}], ["writer", {}]]), statuses };
  const view = renderHook(() => useShellProgramUnloadGuardV1(options as never), { wrapper: ({ children }) => <ShellScopeProvider scope={scope}>{children}</ShellScopeProvider> });
  const snapshot = documentsForShellV1(scope.rootRef).documentLibraryViewV1.snapshot();
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select (? <> 'saved' or ? > 0) as blocked, case when ? > 0 then 'browser-follower' when ? = 'failed' then 'write-not-confirmed' else null end as failure").get(writer, followerPending, followerPending, writer) as { blocked:number;failure:string|null };
  expect([Boolean(oracle.blocked), oracle.failure]).toEqual([blocked, failure]);
  expect(view.result.current).toBe(blocked);
  expect(snapshot.failure?.code ?? null).toBe(failure);
  const pending: Promise<unknown>[] = [];
  window.dispatchEvent(new CustomEvent("semio:before-update", { detail: { waitUntil: (promise: Promise<unknown>) => pending.push(promise) } }));
  const outcome = Promise.all(pending).then(() => "resolved", () => "rejected");
  if (writer === "pending") { statuses.writer = { persisted: true, pendingMutations: 0 }; view.rerender(); await act(async () => { await vi.advanceTimersByTimeAsync(100); }); }
  expect(await outcome).toBe(failure === null ? "resolved" : "rejected");
});
