import { createKeyChainV1, createShellKeyChainV1 } from "../⛓️key-chain/🟦️.ts";
import { LOST_KEY_RELEASE_MS, type InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";

/** ⏸️ Held keys of commands that merge their repeats: the first press runs at once, later repeats are gathered into one step per frame, and the end of the press is committed exactly once. */
export type HeldStepV1 = Readonly<{ hold: "step"; times: number } | { hold: "commit" } | { hold: "cancel" }>;

/** 🏃️ Sends one step, the commit or the cancel of a held command. */
export type HeldRunV1 = (step: HeldStepV1) => Promise<unknown>;

type HeldOwner = Readonly<{ shell: object; pluginId: string; appId: string; instanceId: string | number; windowId: string | null }>;

/** 🗝️ One press: every key held until the last one is released belongs to it, whichever command each sends. `schedule` runs a step on the next frame, and no step is sent while one is still in flight. */
export function createHeldCommandsV1(schedule: (flush: () => void) => void, submit: ReturnType<typeof createKeyChainV1> = run => run()) {
  const closing = new Map<HeldOwner, Promise<unknown>>();
  const keys = new Set<string>();
  const owed = new Map<string, { times: number; run: HeldRunV1 }>();
  let last: HeldRunV1 | null = null;
  let owner: HeldOwner | null = null;
  let scheduled = false;
  let busy = 0;
  let releaseTimer: ReturnType<typeof setTimeout> | null = null;
  const flush = (): void => {
    const steps = [...owed.values()];
    owed.clear();
    for (const { times, run } of steps) {
      busy += 1;
      const settled = () => {
        busy -= 1;
        later();
      };
      void submit(() => run({ hold: "step", times })).then(settled, settled);
    }
  };
  const later = (): void => {
    if (scheduled || busy > 0 || owed.size === 0) return;
    scheduled = true;
    schedule(() => {
      scheduled = false;
      if (busy === 0) flush();
    });
  };
  const end = (hold: "commit" | "cancel"): boolean => {
    const run = last;
    const target = owner;
    if (run === null || target === null) return false;
    if (releaseTimer !== null) clearTimeout(releaseTimer);
    releaseTimer = null;
    if (hold === "commit") flush();
    else owed.clear();
    last = null;
    owner = null;
    keys.clear();
    const sent = submit(() => run({ hold }));
    closing.set(target, sent);
    const settled = () => {
      if (closing.get(target) === sent) closing.delete(target);
    };
    void sent.then(settled, settled);
    return true;
  };
  const commitFor = (pluginId: string, instanceId: string | number): boolean =>
    owner?.pluginId === pluginId && owner.instanceId === instanceId && end("commit");
  const commitIfMoved = (next: HeldOwner): void => {
    if (owner && (owner.shell !== next.shell || owner.pluginId !== next.pluginId || owner.appId !== next.appId || owner.instanceId !== next.instanceId || owner.windowId !== next.windowId)) end("commit");
  };
  return {
    open: (): boolean => last !== null,
    commitIfMoved,
    press(key: string, id: string, run: HeldRunV1, next: HeldOwner): void {
      commitIfMoved(next);
      const first = last === null;
      owner = next;
      keys.add(key);
      last = run;
      if (releaseTimer !== null) clearTimeout(releaseTimer);
      releaseTimer = setTimeout(() => end("commit"), LOST_KEY_RELEASE_MS);
      owed.set(id, { times: (owed.get(id)?.times ?? 0) + 1, run });
      if (first) flush();
      else later();
    },
    release(key: string): void {
      if (keys.delete(key) && keys.size === 0) end("commit");
    },
    commitFor,
    async finishFor(pluginId: string, instanceId: string | number): Promise<void> {
      commitFor(pluginId, instanceId);
      const pending = [...closing].filter(([target]) => target.pluginId === pluginId && target.instanceId === instanceId);
      if (pending.length) await Promise.all(pending.map(([, sent]) => sent));
    },
    commit: (): boolean => end("commit"),
    cancel: (): boolean => end("cancel"),
  };
}

/** 🔂️ Whether a held chord must not run `verb` again: cut, paste and every command that changes the document act once per press; view commands, input actions and history keep repeating. */
export function actsOncePerPressV1(verb: string, commands: readonly Readonly<{ id: string; kind: string }>[]): boolean {
  return verb === "cut" || verb === "paste" || commands.some((command) => command.id === verb && command.kind === "mutation");
}

/** 🎹️ Each shell orders key presses, their repeats and the final commit on the same queue. */
export function createShellKeyboardV1(barrier: InputBarrierV1) {
  const enqueue = createShellKeyChainV1(barrier);
  const held = createHeldCommandsV1(flush => {
    if (typeof requestAnimationFrame === "function") requestAnimationFrame(flush);
    else setTimeout(flush, 16);
  }, enqueue);
  return { held, enqueue };
}
