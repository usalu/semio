/** 🧮️ How many document edits keep their companions; older ones are dropped. */
export const HISTORY_COMPANION_CAPACITY = 64;

/** 🎛️ A point write of one config field. */
export type CompanionWrite = { readonly field: string; readonly value: unknown };

type Row = { editId: string; forwards: readonly CompanionWrite[]; inverse: readonly CompanionWrite[]; applied: boolean };

/** 🔎️ The writes restoring what `writes` would overwrite in `config`. */
export function companionInverse(writes: readonly CompanionWrite[], config: Readonly<Record<string, unknown>>): CompanionWrite[] {
  return writes.map(({ field }) => ({ field, value: config[field] }));
}

/** 📒️ Session-local ledger of the config writes bound to document edits, oldest first. */
export class HistoryCompanions {
  #rows: Row[] = [];

  /** ✍️ Binds `forwards`, about to be applied to `base`, to one document edit. */
  record(editId: string, base: Readonly<Record<string, unknown>>, forwards: readonly CompanionWrite[]): void {
    if (forwards.length === 0) return;
    const row = this.#rows.find((candidate) => candidate.editId === editId);
    if (row) {
      row.forwards = forwards;
      row.applied = true;
      return;
    }
    if (this.#rows.length === HISTORY_COMPANION_CAPACITY) this.#rows.shift();
    this.#rows.push({ editId, forwards, inverse: companionInverse(forwards, base), applied: true });
  }

  /** ⏭️ The next config write `current` needs after the applied document edits changed. */
  next(current: Readonly<Record<string, unknown>>, applied: (editId: string) => boolean): readonly CompanionWrite[] | null {
    for (;;) {
      const row = this.#rows.findLast((candidate) => candidate.applied && !applied(candidate.editId)) ?? this.#rows.find((candidate) => !candidate.applied && applied(candidate.editId));
      if (!row) return null;
      row.applied = !row.applied;
      const [from, to] = row.applied ? [row.inverse, row.forwards] : [row.forwards, row.inverse];
      if (JSON.stringify(companionInverse(from, current)) === JSON.stringify(from)) return to;
    }
  }
}
