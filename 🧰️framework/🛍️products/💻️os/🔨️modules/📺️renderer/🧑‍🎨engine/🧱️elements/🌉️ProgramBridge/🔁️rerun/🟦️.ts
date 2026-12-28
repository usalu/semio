/** 🔁️ The TypeScript twin of `🦀️.rs`: a finished action is held until the program confirms or refuses it, run again while the refusal is stale, at most `RERUN_LIMIT` times and never after a later action that could change what it means. */

export const STALE_FAULT_CODE = "interactive-job.stale";
export const RERUN_LIMIT = 8;
export const HELD_CAPACITY = 32;
export const HELD_BYTES = 1 << 20;

/** 👀️ Verbs that only look: every other later action supersedes what is held. */
export const PASSIVE_VERBS: readonly string[] = ["canvasPointerMove", "interactionHover", "canvasDragOver", "canvasDragLeave"];

export type HeldActionV1<A> = { readonly operation: bigint; attempt: number; readonly bytes: number; superseded: boolean; readonly action: A };

export type RerunVerdictV1<A> = Readonly<{ kind: "confirmed" | "rerun" | "refused"; held: HeldActionV1<A> }>;

/** ⚖️ Whether a refusal of attempt `attempt` with `code` is answered by running the action again. */
export function rerunsV1(code: string, attempt: number, superseded: boolean): boolean {
  return code === STALE_FAULT_CODE && attempt < RERUN_LIMIT && !superseded;
}

/** 📒️ The held actions of one program instance, oldest first, bounded in number and bytes. */
export function createRerunLedgerV1<A>() {
  let held: HeldActionV1<A>[] = [];
  return {
    hold(operation: bigint, attempt: number, bytes: number, action: A): readonly HeldActionV1<A>[] {
      held.push({ operation, attempt, bytes, superseded: false, action });
      const dropped: HeldActionV1<A>[] = [];
      while (held.length > HELD_CAPACITY || held.reduce((total, entry) => total + entry.bytes, 0) > HELD_BYTES) dropped.push(held.shift()!);
      return dropped;
    },
    dispatched(verb: string): void {
      if (!PASSIVE_VERBS.includes(verb)) for (const entry of held) entry.superseded = true;
    },
    settle(operation: bigint, fault: string | null): RerunVerdictV1<A> | null {
      const at = held.findIndex(entry => entry.operation === operation);
      if (at < 0) return null;
      const [entry] = held.splice(at, 1) as [HeldActionV1<A>];
      if (fault === null) return { kind: "confirmed", held: entry };
      if (!rerunsV1(fault, entry.attempt, entry.superseded)) return { kind: "refused", held: entry };
      entry.attempt += 1;
      return { kind: "rerun", held: entry };
    },
    close(): readonly HeldActionV1<A>[] {
      const closed = held;
      held = [];
      return closed;
    },
  };
}
