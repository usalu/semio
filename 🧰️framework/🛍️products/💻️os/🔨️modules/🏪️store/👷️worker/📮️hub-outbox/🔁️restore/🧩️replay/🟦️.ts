type Row = Readonly<{ id: string; payload: unknown }>;
export type DurableReplayGroupV1<T> = Readonly<{ id: string; members: readonly T[]; parts: readonly Uint8Array[] }>;
type Group<T> = { size: number; members: T[]; ids: Set<string>; parts?: readonly Uint8Array[]; invalid: boolean };

const recordOf = (value: unknown): Record<string, unknown> | null => value !== null && typeof value === "object" ? value as Record<string, unknown> : null;

/** 🧩️ Admits independent durable edits and only complete, consistently declared atomic groups. */
export function durableReplayV1<T extends Row>(records: readonly T[]) {
  const singles: T[] = [], held: T[] = [];
  const pending = new Map<string, Group<T>>();
  let refused = false;
  for (const row of records) {
    const payload = recordOf(row.payload);
    const exact = recordOf(payload?.exact)?.mutation_id === row.id;
    const domain = recordOf(payload?.domain)?.id === row.id;
    if (payload === null || exact === domain) {
      refused = true;
      continue;
    }
    const group = recordOf(payload.group);
    if (payload.group === undefined) {
      if (payload.localOnly === true && !exact) refused = true;
      else (payload.localOnly === true ? held : singles).push(row);
      continue;
    }
    if (!exact || payload.localOnly === true || typeof group?.id !== "string" || group.id.length === 0 || typeof group.size !== "number" || !Number.isSafeInteger(group.size) || group.size < 1) {
      refused = true;
      continue;
    }
    let edit = pending.get(group.id);
    if (edit === undefined) {
      edit = { size: group.size, members: [], ids: new Set(), invalid: false };
      pending.set(group.id, edit);
    }
    edit.invalid ||= edit.size !== group.size || edit.ids.has(row.id);
    edit.ids.add(row.id);
    edit.members.push(row);
    if (group.parts !== undefined) {
      if (edit.parts !== undefined || !Array.isArray(group.parts) || group.parts.length === 0 || !group.parts.every((part) => part instanceof Uint8Array && part.byteLength > 0)) edit.invalid = true;
      else edit.parts = group.parts;
    }
  }
  const groups: DurableReplayGroupV1<T>[] = [];
  for (const [id, edit] of pending) {
    if (edit.invalid || edit.size !== edit.members.length || edit.parts === undefined) refused = true;
    else groups.push({ id, members: edit.members, parts: edit.parts });
  }
  return { singles, held, groups, refused };
}
