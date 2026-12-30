/** 🧶️ Retains a retry only while the exact cancelled visual is still held. */
export function worldTextureRetryMatchesV1<T>(pending: Map<string, T>, id: string, held: T | undefined): boolean {
  if (!pending.has(id)) return false;
  if (pending.get(id) === held) return true;
  pending.delete(id);
  return false;
}
