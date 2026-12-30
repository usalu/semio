import { afterEach, expect, test, vi } from "vitest";
import { renderHook, waitFor, cleanup, act } from "@testing-library/react";
import { useOperationCompletionSubscriptions } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts";

afterEach(cleanup);
test("terminal waiters settle before completion effects finish and receive no effect acknowledgement", async () => {
  const order: string[] = []; let receive!: (value: any) => void; let finish!: () => void;
  const effects = new Promise<void>(resolve => { finish = resolve; });
  const plugin = { pluginId: "p", subscribeOperationCompletions: (_id: number, callback: typeof receive) => { receive = callback; return () => {}; }, subscribeOperationDiagnostics: () => () => {}, subscribeOperationFaults: () => () => {} };
  const app = { id: "a", modes: [], defaultModeId: "main" };
  const session = { pluginId: "p", instanceId: 1, app, viewState: {} };
  const applyHostEffects = vi.fn(async () => { order.push("effect-start"); await effects; order.push("effect-finish"); });
  const core = { session, loadedPluginsRef: { current: [{ handle: plugin, manifest: { apps: [app] } }] }, settleOperation: () => order.push("terminal"), applyHistoryPatch: () => {}, captureProgramEffectOwner: () => ({ inputSeq: null }), applyLeftoverInteractionView: () => {}, dropForRetiredInstance: () => {}, isCurrentEffectOwner: () => true, hostMode: true, spawnedAppsRef: { current: [] }, spawnedRosterKey: "", spawnedWorkspacesRef: { current: { read: () => null } }, showTransientNoticeRef: { current: () => {} }, uiTerminologyRef: { current: "native" }, contributorInstancesRef: { current: new Map() }, contributorRosterKey: "", applyHostEffects };
  renderHook(() => useOperationCompletionSubscriptions(core as never));
  await waitFor(() => expect(receive).toBeTypeOf("function"));
  act(() => receive({ instanceId: 1, operation: 9n, revision: 1n, uiScope: { kind: "full" }, requestedEffects: [] }));
  expect(order).toEqual(["terminal", "effect-start"]);
  expect(applyHostEffects.mock.calls[0]).toHaveLength(4);
  finish();
  await waitFor(() => expect(order).toEqual(["terminal", "effect-start", "effect-finish"]));
});
