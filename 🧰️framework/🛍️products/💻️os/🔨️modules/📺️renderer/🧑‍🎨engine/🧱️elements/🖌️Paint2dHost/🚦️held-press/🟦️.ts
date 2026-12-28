/** 🚦️ Keeps a press that arrives while the chosen tool is not yet on screen, with the moves and the release that follow it, and
 * hands them over in order once it is, so that a fast stroke is neither lost nor drawn with the previous tool. A wait that lasts
 * is reported to its owner, which brings the surface back in step; nothing held is ever given up for waiting. */
import { createHeldInputV1, HELD_INPUT_LIMIT } from "../../🚦️input-order/🟦️.ts";

/** ⏲️ How often a held input looks whether the chosen tool is on screen. */
export const HELD_PRESS_POLL_MS = 16;
/** ⌛️ The longest the surface waits for the program before it takes the chosen tool itself. */
export const HELD_PRESS_RESYNC_MS = 750;

export type HeldPressV1 = {
  /** ✋️ Takes `deliver` when it has to wait; `false` lets the input through now. Only a press starts a wait. */
  readonly offer: (deliver: () => void, press: boolean) => boolean;
  readonly size: () => number;
  /** 🗑️ Forgets everything held and stops looking. */
  readonly dispose: () => void;
};

type Held = { readonly deliver: () => void; readonly press: boolean };

export function createHeldPressV1(options: { readonly blocked: () => boolean; readonly overdue: () => void; readonly overflowed: (inputs: number) => void; readonly limitMs?: number; readonly capacity?: number }): HeldPressV1 {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let waited = 0;
  let overflown = 0;
  let delivering = false;
  const queue = createHeldInputV1<Held>(() => options.blocked(), (entry) => entry.press, () => { overflown += 1; }, options.capacity ?? HELD_INPUT_LIMIT * 16);
  const stop = (): void => {
    clearTimeout(timer);
    timer = undefined;
    waited = 0;
  };
  const deliver = (): void => {
    delivering = true;
    try {
      queue.flush((entry) => entry.deliver());
    } finally {
      delivering = false;
    }
  };
  const look = (): void => {
    timer = undefined;
    deliver();
    waited += HELD_PRESS_POLL_MS;
    if (queue.size() > 0) {
      if (waited >= (options.limitMs ?? HELD_PRESS_RESYNC_MS)) {
        waited = 0;
        options.overdue();
      }
      timer = setTimeout(look, HELD_PRESS_POLL_MS);
      return;
    }
    const lost = overflown;
    overflown = 0;
    stop();
    if (lost > 0) options.overflowed(lost);
  };
  return {
    offer: (input, press) => {
      if (delivering) return false;
      if (queue.size() > 0 && !options.blocked()) deliver();
      if (!press && queue.size() === 0) return false;
      if (!queue.offer({ deliver: input, press }, false)) return false;
      timer ??= setTimeout(look, HELD_PRESS_POLL_MS);
      return true;
    },
    size: queue.size,
    dispose: () => {
      queue.drop();
      stop();
    },
  };
}
