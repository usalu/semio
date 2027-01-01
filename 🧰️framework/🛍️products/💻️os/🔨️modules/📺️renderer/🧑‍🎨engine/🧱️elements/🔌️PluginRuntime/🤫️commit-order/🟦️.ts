/** 🤫️ Commit order: after an operation that changed the document, the next typed operation of that instance is admitted
 * only once the program has finished what the commit set off. An operation admitted while that follow-up still runs can
 * stay unadmitted for ever inside the program, and everything behind it is lost. The rule waits on a signal, never on a
 * clock; a program that keeps polling past {@link COMMIT_FOLLOW_UP_POLLS_V1} is busy with something longer than a
 * follow-up and no longer holds the next input. A committing input holds the order from before it is admitted until it
 * has ended, however it ended, and its follow-up is over, whether it came from the canvas, a panel, a menu or a key; what
 * a person does meanwhile waits behind it in the order it was given. A follow-up the program or the host sends itself is
 * held for by others but is not queued behind a person's input, which may be waiting for it. A hold can order view-only
 * work without starting a document follow-up when it is released. */

export const COMMIT_FOLLOW_UP_POLLS_V1 = 64;
export const COMMIT_CALM_TURNS_V1 = 3;

export type CommitOrderPortsV1 = Readonly<{
  busy(instanceId: number): boolean;
  polls(instanceId: number): number;
  changed(): Promise<void>;
  turn(): Promise<void>;
}>;

export type CommitOrderV1 = Readonly<{
  committed(instanceId: number): void;
  settled(instanceId: number): Promise<void>;
  hold(instanceId: number, queued: boolean, followUp?: boolean): Promise<() => void>;
  turn(instanceId: number): Promise<void>;
}>;

/** ⚖️ What one drain poll counts toward the follow-up release. A poll that carried something counts whole; an empty one counts the part of a granted slice it used, so shorter and more crossings release no sooner than long ones did. */
export function followUpUnitsV1(carried: boolean, elapsedMs: number, sliceMs: number): number {
  return carried ? 1 : Math.min(1, Math.max(0, elapsedMs) / sliceMs);
}

/** 🏭️ One register of commits whose follow-up is still running. */
export function createCommitOrderV1(ports: CommitOrderPortsV1): CommitOrderV1 {
  type FollowUpV1 = { since: number; generation: number; pending: Promise<void> };
  const owed = new Map<number, FollowUpV1>();
  const follow = async (instanceId: number, entry: FollowUpV1): Promise<void> => {
    let generation = entry.generation;
    let calm = 0;
    try {
      for (;;) {
        if (generation !== entry.generation) {
          generation = entry.generation;
          calm = 0;
        }
        if (calm >= COMMIT_CALM_TURNS_V1 || ports.polls(instanceId) - entry.since >= COMMIT_FOLLOW_UP_POLLS_V1) return;
        if (ports.busy(instanceId)) {
          calm = 0;
          await ports.changed();
        } else {
          calm += 1;
          await ports.turn();
        }
      }
    } finally {
      if (owed.get(instanceId) === entry) owed.delete(instanceId);
    }
  };
  const held = new Map<number, Promise<void>>();
  const committed = (instanceId: number): void => {
    const since = ports.polls(instanceId);
    const previous = owed.get(instanceId);
    if (previous) {
      previous.since = since;
      previous.generation += 1;
      return;
    }
    const { promise: pending, resolve, reject } = Promise.withResolvers<void>();
    const entry: FollowUpV1 = { since, generation: 0, pending };
    owed.set(instanceId, entry);
    void follow(instanceId, entry).then(resolve, reject);
    void pending.catch(() => {});
  };
  const settled = async (instanceId: number): Promise<void> => {
    for (let entry = owed.get(instanceId); entry; entry = owed.get(instanceId)) await entry.pending;
  };
  const turn = async (instanceId: number): Promise<void> => {
    const requested = owed.get(instanceId)?.pending;
    await held.get(instanceId);
    await requested;
    await settled(instanceId);
  };
  return Object.freeze({
    committed,
    settled,
    turn,
    hold(instanceId: number, queued: boolean, followUp = true): Promise<() => void> {
      const before = turn(instanceId), admitted = queued ? before : settled(instanceId);
      let open!: () => void;
      const released = new Promise<void>((resolve) => { open = resolve; });
      const mine: Promise<void> = Promise.all([before.catch(() => {}), released]).then(() => undefined).finally(() => { if (held.get(instanceId) === mine) held.delete(instanceId); });
      held.set(instanceId, mine);
      let done = false;
      return admitted.then(() => () => {
        if (done) return;
        done = true;
        if (followUp) committed(instanceId);
        open();
      }, (error: unknown) => {
        open();
        throw error;
      });
    },
  });
}

type CalmPortsV1 = Readonly<{
  poll: () => Promise<Readonly<{ moreWork: boolean }> | null>;
  now: () => number;
  turn: () => Promise<unknown>;
  wait: (milliseconds: number, signal: AbortSignal) => Promise<unknown>;
}>;

/** ⏳️ Polls a program until its own answer was "no more work" for {@link COMMIT_CALM_TURNS_V1} polls in a row, bounded by the
 * supplied wall deadline; `poll` answers `null` when it could not ask (another call holds the program), which starts the count again. */
export async function calmByPollingV1(ports: CalmPortsV1, limit: number): Promise<boolean> {
  const start = ports.now();
  if (!Number.isFinite(limit) || limit <= 0 || !Number.isFinite(start)) return false;
  const stop = new AbortController(); let active = true;
  const timeout = ports.wait(limit, stop.signal).then(() => false);
  const work = (async () => {
    for (let calm = 0; active && ports.now() - start < limit;) {
      const result = await ports.poll();
      if (!active || ports.now() - start >= limit) return false;
      calm = result !== null && !result.moreWork ? calm + 1 : 0;
      if (calm === COMMIT_CALM_TURNS_V1) return true;
      await ports.turn();
    }
    return false;
  })();
  try { return await Promise.race([work, timeout]); }
  finally { active = false; stop.abort(); }
}

type CalmAnswerV1 = Readonly<{ moreWork: boolean }> | null;

type CalmAfterLoadPortsV1 = Pick<CommitOrderPortsV1, "busy" | "changed"> & Pick<Parameters<typeof calmByPollingV1>[0], "now" | "turn" | "wait"> & Readonly<{ drain(instanceId: number): Promise<CalmAnswerV1> }>;

/** 🛋️ The calm wait of every instance. Waits for one instance share each poll, because two that polled for themselves
 * found the program held by the other's poll in turn and neither ever got its calm polls in a row. A held program is
 * asked again when its holder lets go, not in between. */
export function createCalmAfterLoadV1(ports: CalmAfterLoadPortsV1): (instanceId: number, limit: number) => Promise<boolean> {
  const asking = new Map<number, Promise<CalmAnswerV1>>();
  const ask = async (instanceId: number): Promise<CalmAnswerV1> => {
    if (!ports.busy(instanceId)) return ports.drain(instanceId);
    await ports.changed();
    return null;
  };
  const poll = (instanceId: number): Promise<CalmAnswerV1> => {
    let shared = asking.get(instanceId);
    if (!shared) asking.set(instanceId, (shared = ask(instanceId).finally(() => asking.delete(instanceId))));
    return shared;
  };
  return (instanceId, limit) => calmByPollingV1({ poll: () => poll(instanceId), now: ports.now, turn: ports.turn, wait: ports.wait }, limit);
}
