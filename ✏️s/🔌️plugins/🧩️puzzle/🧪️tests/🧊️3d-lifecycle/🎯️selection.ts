/** 🎯️ Reads the selected IDs painted by the world host. An absent observation cannot confirm a clear selection. */
export function readPuzzle3dSelectedIdsV1(value: string | null): string[] | null {
  if (value === null) return null;
  const selection = JSON.parse(value) as { selectedIds?: unknown } | null;
  const ids = selection?.selectedIds;
  return Array.isArray(ids) && ids.every((id) => typeof id === "string") ? ids : null;
}
