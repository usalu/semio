/** 🪟️ Projects session-local focus order onto a live program roster. */
export function recentWindowIdsV1(recent: readonly string[], roster: readonly { readonly id: string }[], hostId: (id: string) => string = id => id): string[] {
  const byHost = new Map(roster.map(window => [hostId(window.id), window.id]));
  const seen = new Set<string>();
  return recent.flatMap(id => {
    const guest = byHost.get(id);
    if (guest === undefined || seen.has(guest)) return [];
    seen.add(guest);
    return [guest];
  }).slice(0, 64);
}

/** 🎯️ Selects the latest focused live instance of a kind, or its only unambiguous instance. */
export function selectRecentWindowIdV1(recent: readonly string[], roster: readonly { readonly id: string; readonly windowKindId: string }[], kind: string): string | null {
  const matching = roster.filter(window => window.windowKindId === kind);
  return recentWindowIdsV1(recent, matching)[0] ?? (matching.length === 1 ? matching[0].id : null);
}

/** 🧭️ Records a focus transition without replacing an unchanged order. */
export function recordWindowFocusV1(recent: readonly string[], id: string | null): readonly string[] {
  return id === null || recent[0] === id ? recent : [id, ...recent.filter(value => value !== id)];
}

/** 🪦️ Removes retired owners while preserving identity if nothing was removed. */
export function pruneWindowFocusV1(recent: readonly string[], retired: (id: string) => boolean): readonly string[] {
  const kept = recent.filter(id => !retired(id));
  return kept.length === recent.length ? recent : kept;
}
