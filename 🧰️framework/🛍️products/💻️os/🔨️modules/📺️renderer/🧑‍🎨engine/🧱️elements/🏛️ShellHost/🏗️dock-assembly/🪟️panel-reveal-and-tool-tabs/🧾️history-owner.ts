/** 🧾️ Selects a new history owner when the open panel changes program. */
export function historyRefreshOwnerV1(previous: HistoryOwner | null, open: boolean, owner: HistoryOwner | null): { owner: HistoryOwner | null; refresh: boolean } {
  if (!open || !owner) return { owner: null, refresh: false };
  return { owner, refresh: !previous || previous.pluginId !== owner.pluginId || previous.instanceId !== owner.instanceId };
}

export type HistoryOwner = Readonly<{ pluginId: string; instanceId: number }>;
