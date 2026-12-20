export type Puzzle3dInstanceV1 = { id: string; position?: number[]; rotation?: number[]; scale?: number[] };

/** 📐️ Reads the painted instance list. Only a published empty list is evidence of a blank world. */
export function readPuzzle3dInstancesV1(value: string | null): Puzzle3dInstanceV1[] | null {
  if (value === null) return null;
  const rows = JSON.parse(value) as Puzzle3dInstanceV1[] | null;
  if (!Array.isArray(rows) || rows.some((row) => row === null || typeof row.id !== "string")) return null;
  return rows.map(({ id, position, rotation, scale }) => ({ id, position, rotation, scale })).sort((a, b) => a.id.localeCompare(b.id));
}
