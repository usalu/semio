import { isDeepStrictEqual } from "node:util";

type Snapshot = { tiles: readonly { id: string }[] };

/** 🧾️ Requires a new unique tile and complete snapshot equality after reopening. */
export function localReopenProof(before: Snapshot, edited: Snapshot, reopened: Snapshot, tileId: string): boolean {
  const count = (value: Snapshot) => value.tiles.filter(tile => tile.id === tileId).length;
  return count(before) === 0 && count(edited) === 1 && isDeepStrictEqual(edited, reopened);
}
