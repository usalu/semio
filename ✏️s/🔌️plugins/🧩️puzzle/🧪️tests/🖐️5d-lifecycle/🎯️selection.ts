import { readPuzzle3dSelectedIdsV1 } from "../🧊️3d-lifecycle/🎯️selection.ts";

/** 🎯️ Requires the painted selection and active object before confirming an empty world. */
export function readPuzzle5dWorldSelectionV1(value: string | null): { selectedIds: string[]; activeObjectId: string | null } | null {
  if (value === null) return null;
  try {
    const selectedIds = readPuzzle3dSelectedIdsV1(value);
    const selection = JSON.parse(value) as { activeObjectId?: unknown } | null;
    const activeObjectId = selection?.activeObjectId;
    if (selectedIds === null || (activeObjectId !== null && typeof activeObjectId !== "string")) return null;
    return { selectedIds, activeObjectId };
  } catch {
    return null;
  }
}

/** 🧹️ An unavailable or malformed observation cannot prove that selection was cleared. */
export function puzzle5dWorldSelectionIsClearV1(selection: ReturnType<typeof readPuzzle5dWorldSelectionV1>): boolean {
  return selection !== null && selection.selectedIds.length === 0 && selection.activeObjectId === null;
}
