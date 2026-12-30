// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/requested-utility/component.ts
/** 🎯️ Applies the utility a committed editor state asks a window to switch to, once per revision. */
// #endregion 🧲️Header

import { resolveUtilities } from "../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { spawnedWindowInstanceIdV1 } from "../🪟️spawned-program/🟦️.ts";
import type { UiRefreshCache } from "../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import type { AppDefinition, WindowEngagement } from "@semio-tech/framework";

/** 📒️ The last request revision the shell saw per window: the first sight of a window only records. */
export type RequestedUtilityLedgerV1 = Map<string, number>;

/** 🎯️ Writes each window's requested utility whose revision is newer than the ledger's; a first sight records the revision without applying it, and a session change resets the ledger. */
export function applyRequestedUtilitiesV1(ledger: RequestedUtilityLedgerV1, engagements: Readonly<Record<string, WindowEngagement | undefined>>, writeUtilityRegister: (windowId: string, utilityId: string | null, expectedGeneration: number | null) => unknown, sessionChanged = false): void {
  if (sessionChanged) ledger.clear();
  for (const [windowId, engagement] of Object.entries(engagements)) {
    const request = engagement?.requestedUtility;
    const revision = request?.revision ?? 0;
    const seen = ledger.get(windowId);
    if (seen === undefined || revision > seen) ledger.set(windowId, revision);
    if (seen !== undefined && request !== undefined && revision > seen) writeUtilityRegister(windowId, request.utility || null, null);
  }
}

const revisions = new WeakMap<UiRefreshCache, RequestedUtilityLedgerV1>();

/** 🪟️ A program's refresh cache and utility revisions share the same lifetime. */
export function applyProgramUtilitiesV1(cache: UiRefreshCache, app: AppDefinition, windows: readonly { id: string; windowKindId: string }[], spawnedId: string | null, write: Parameters<typeof applyRequestedUtilitiesV1>[2], liveWindows: readonly { id: string }[] = windows) {
  const engagements = cache.get("engagements")?.value as Readonly<Record<string, WindowEngagement>> | undefined;
  const ledger = revisions.get(cache) ?? new Map<string, number>();
  revisions.set(cache, ledger);
  const live = new Set(liveWindows.map(window => window.id));
  for (const id of ledger.keys()) if (!live.has(id)) ledger.delete(id);
  const local = Object.fromEntries(windows.flatMap(({ id }) => engagements && Object.hasOwn(engagements, id) ? [[id, engagements[id]!] as const] : []));
  if (!engagements) return local;
  const snapshot = Object.fromEntries(windows.map(({ id }) => [id, Object.hasOwn(local, id) ? local[id] : undefined]));
  applyRequestedUtilitiesV1(ledger, snapshot, (id, utility, generation) => {
    const instance = windows.find(window => window.id === id);
    const kind = app.windowKinds.find(candidate => candidate.id === instance?.windowKindId);
    if (!kind || (utility && !resolveUtilities(app, kind).some(candidate => candidate.id === utility))) return;
    write(spawnedId === null ? id : spawnedWindowInstanceIdV1(spawnedId, id), utility, generation);
  });
  return local;
}
