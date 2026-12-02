/** 🔖️ Separates exact owned publications from external receipt changes. */
export function activationReceiptDeltaV1(before: readonly (readonly string[])[], after: readonly (readonly string[])[], owned: ReadonlyMap<string, string>): { reload: boolean; built: string[] } {
  const prior = new Map(before.map(row => [row[0]!, row[1]!]));
  const next = new Map(after.map(row => [row[0]!, row[1]!]));
  const built = after.filter(([id, identity]) => prior.get(id!) !== identity && owned.get(id!) !== identity).map(row => row[0]!);
  const removed = before.some(([id]) => !next.has(id!));
  const added = after.some(([id, identity]) => !prior.has(id!) && owned.get(id!) !== identity);
  return { reload: removed || added, built };
}
