/** 🧭️ Checks the exact saved-history node sequence independently of a browser. */
export function historyNodeMatchesV1(value: unknown, id: string, present: boolean): boolean {
  if (!value || typeof value !== "object" || !Array.isArray((value as { widgets?: unknown }).widgets)) return false;
  const widgets = (value as { widgets: unknown[] }).widgets;
  const ids = widgets.map(row => row && typeof row === "object" ? (row as { id?: unknown }).id : undefined);
  return ids.every(value => typeof value === "string") && new Set(ids).size === ids.length && ids.length === (present ? 1 : 0) && ids.includes(id) === present;
}
