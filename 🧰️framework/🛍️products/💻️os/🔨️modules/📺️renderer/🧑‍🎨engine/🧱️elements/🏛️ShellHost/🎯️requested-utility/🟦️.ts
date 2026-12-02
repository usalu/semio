// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/requested-utility/component.ts
/** 🎯️ Applies the utility a committed editor state asks a window to switch to, once per revision. */
// #endregion 🧲️Header

import type { WindowEngagement } from "@semio-tech/framework";

/** 📒️ The last request revision the shell saw per window: the first sight of a window only records. */
export type RequestedUtilityLedgerV1 = Map<string, number>;

/** 🎯️ Writes each window's requested utility whose revision is newer than the ledger's; a first sight records the revision without applying it, and a session change resets the ledger. */
export function applyRequestedUtilitiesV1(ledger: RequestedUtilityLedgerV1, engagements: Readonly<Record<string, WindowEngagement>>, writeUtilityRegister: (windowId: string, utilityId: string | null, expectedGeneration: number | null) => unknown, sessionChanged = false): void {
  if (sessionChanged) ledger.clear();
  for (const [windowId, engagement] of Object.entries(engagements)) {
    const request = engagement.requestedUtility;
    const revision = request?.revision ?? 0;
    const seen = ledger.get(windowId);
    if (seen === undefined || revision > seen) ledger.set(windowId, revision);
    if (seen !== undefined && request !== undefined && revision > seen) writeUtilityRegister(windowId, request.utility || null, null);
  }
}
