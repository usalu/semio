import { isDeepStrictEqual } from "node:util";

type Snapshot = Readonly<Record<string, unknown>>;

/** 🧾️ Requires a real seed change and the complete exported document after reopen. */
export function packedPersistenceProof(variant: string, before: Snapshot, edited: Snapshot, reopened: Snapshot, seed: number): boolean {
  const schema = "s.wfc." + variant;
  return before.schema === schema && edited.schema === schema && before.seed !== seed && edited.seed === seed && isDeepStrictEqual(edited, reopened);
}
