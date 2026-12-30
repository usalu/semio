import * as React from "react";
import { createRoot } from "react-dom/client";
import { afterEach, expect, test, vi } from "vitest";
import { supersedeGateV1 } from "../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { buildScopeState } from "../📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
import fixture from "./archive-picker-owner.json";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
afterEach(() => vi.restoreAllMocks());

for (const row of fixture) test(row.name, async () => {
  const a = { pluginId: "editor-a", instanceId: 1, app: { id: "a" } };
  const b = { pluginId: "editor-b", instanceId: 2, app: { id: "b" } };
  const a2 = { ...a, instanceId: 4 };
  const host = { pluginId: "host", instanceId: 3, app: { id: "host" } };
  const handles = [{ handle: { pluginId: "editor-a" } }, { handle: { pluginId: "editor-b" } }];
  let focused = a, input!: HTMLInputElement, work!: Promise<void>;
  vi.spyOn(HTMLInputElement.prototype, "click").mockImplementation(function(this: HTMLInputElement) { input = this; });
  const transfers = { current: new Map() }, seen: string[] = [];
  const sessionRef = { current: host };
  const core = { persistProgramDocumentRef: { current: null }, openKeptDocumentRef: { current: null }, localCatalogRef: { current: { documents: [] } }, session: host, sessionRef, loadedPlugins: handles, loadedPluginsRef: { current: handles }, resolveSyncTargetSession: () => focused, hostAppId: "host", landingAppId: "landing", documentTransferFlightRef: { current: false }, documentTransfersRef: transfers, documentTransferTasksRef: { current: [] }, taskManagerListenersRef: { current: new Set([() => { for (const entry of transfers.current.values()) seen.push((entry as { transfer: { pluginId: string } }).transfer.pluginId); }]) }, pluginOpInFlightRef: { current: new Set() }, showTransientNoticeRef: { current: vi.fn() }, uiLocaleRef: { current: "en" }, scope: { ownsPage: false } };
  let releaseGate!: () => void;
  const heldGate = new Promise<void>(resolve => { releaseGate = resolve; });
  const gate = supersedeGateV1(sessionRef as never);
  const state = buildScopeState({ core: core as never, currentOwner: () => true });
  let captured = false; gate.connect({ capture: async () => { captured = true; if (row.change === "gate") await heldGate; return null; } });
  const node = document.createElement("div"); document.body.append(node); const root = createRoot(node);
  try {
    await React.act(async () => { root.render(<button onClick={() => { work = state.importDocumentArchive(); }}>Import</button>); });
    await React.act(async () => { node.querySelector("button")!.click(); });
    expect(input).toBeDefined();
    if (row.change === "other") focused = b;
    if (row.change === "instance") focused = a2;
    if (row.change === "host") sessionRef.current = { ...host, instanceId: 9 };
    Object.defineProperty(input, "files", { value: [new File(["broken"], "sample.semio-archive")], configurable: true });
    await React.act(async () => { input.dispatchEvent(new Event("change")); await Promise.resolve(); });
    if (row.change === "gate") { expect(captured).toBe(true); focused = b; }
    releaseGate();
    await React.act(async () => { await work; });
    expect([...new Set(seen)]).toEqual(row.transfers);
    if (row.change !== "none") expect(core.showTransientNoticeRef.current.mock.calls.at(-1)?.[2]).toBe("shell.documentTransfer.import-cancelled");
    expect(core.documentTransferFlightRef.current).toBe(false);
    expect(transfers.current.size).toBe(0);
  } finally { releaseGate(); gate.connect({ capture: () => null }); await React.act(async () => root.unmount()); node.remove(); }
});
