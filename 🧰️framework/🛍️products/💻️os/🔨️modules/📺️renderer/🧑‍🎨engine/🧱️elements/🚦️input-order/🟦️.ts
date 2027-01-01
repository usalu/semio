/** 🚦️ Keeps a viewport's pointer input behind the commands that can change how it is routed (start a tool, set an option, step, undo): while one is unsettled, presses, moves and releases are held with their own coordinates and modifiers and delivered in order afterwards. */
import type { GestureBarrierLaneV1 } from "../🏛️ShellHost/🎯️input-ledger/🟦️.ts";

/** ✍️ A tool's own presses and submits: they may commit. Keys and buttons wait for their turn; the viewport orders its presses itself and keeps previewing. */
const EDIT_TURNS: ReadonlySet<string> = new Set(["worldPointerDown", "worldPointerUp", "worldToolPick", "engagementSubmit", "gestureCommit"]);

/** 🔤️ Actions on the tool's line: each reads what the one before wrote, so they leave one at a time. */
export const LINE_TURNS: ReadonlySet<string> = new Set(["engagementInput", "engagementSubmit", "engagementPossibleSelect"]);

/** 🖱️ Actions that are pointer, hover, camera or note traffic of a viewport itself and never change how the next input is routed. */
const UNORDERED_ACTIONS: ReadonlySet<string> = new Set(["worldPointerMove", "setCamera", "interactionHover", "noteShellCommand", "noteWorldNavigation", "previewResult"]);

/** ⌛️ A command still running after this long (a long calculation with its own progress and cancel) no longer holds input back. */
export const HOLD_LIMIT_MS = 3_000;

/** ⌛️ Inactivity before settling a held keyboard gesture whose release never arrived. */
export const LOST_KEY_RELEASE_MS = 2_200;

/** 🧭️ Commands whose result decides what the next input means: input waits for them as long as they run. */
const ROUTING_COMMANDS: ReadonlySet<string> = new Set(["startTool", "setActiveTool", "setActiveUtility", "engagementInput", "engagementSubmit", "engagementPossibleSelect", "engagementAbort", "undo", "redo", "gestureCommit"]);
/** ⌛️ The longest a routing command holds input: the shell gives up on a completion after this long. */
export const ROUTING_HOLD_MS = 30_000;

export type InputBarrierV1 = {
  /** ➕️ Registers one dispatched action; only a person's command waits, everything else passes. */
  readonly track: (action: string, origin: string | undefined, outcome: PromiseLike<unknown>) => void;
  /** ⏳️ Holds pointer input until a command that is still on its way to the funnel (a key turn waiting behind another) has run. */
  readonly until: <Turn extends PromiseLike<unknown>>(turn: Turn) => Turn;
  /** 🖼️ Names the shell's publication of guest state: a command is settled for input only once what it changed is on screen. */
  readonly publishedBy: (published: () => PromiseLike<unknown>) => () => void;
  readonly pending: () => boolean;
  /** 🔒️ `pending`, or a turn that may still commit: what keys and buttons wait for. */
  readonly busy: () => boolean;
  /** 📮️ Calls `listener` each time the last pending command settles, with whether any of them failed. */
  readonly subscribe: (listener: (failed: boolean) => void) => () => void;
};

/** ❌️ A command that certainly did nothing. One whose completion was only not heard of may well have run, so its inputs are delivered. */
const refused = (outcome: unknown): boolean => {
  const { kind, reason } = (typeof outcome === "object" && outcome !== null ? outcome : {}) as { readonly kind?: unknown; readonly reason?: unknown };
  return kind === "refused" && reason !== "completion-unconfirmed";
};

export function createInputBarrierV1(holdMs: number = HOLD_LIMIT_MS, routingHoldMs: number = ROUTING_HOLD_MS): InputBarrierV1 {
  let commands = 0;
  let routing = 0;
  let edits = 0;
  let overdue = false;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let failed = false;
  let published: (() => PromiseLike<unknown>) | null = null;
  const listeners = new Set<(failed: boolean) => void>();
  const announce = (result: boolean): void => {
    for (const listener of [...listeners]) listener(result);
  };
  const settle = (command: boolean, decides: boolean, bad: boolean): void => {
    if (decides) routing -= 1;
    if (command) {
      failed ||= bad;
      commands -= 1;
    } else edits -= 1;
    const idle = commands + edits === 0;
    if (idle || (decides && routing === 0)) {
      overdue = false;
      if (timer !== null) clearTimeout(timer);
      timer = null;
      if (!idle) arm();
    }
    if (commands > 0 || (!command && !idle)) return;
    const result = failed;
    failed = false;
    announce(result);
  };
  /** ⏲️ Releases held input after a while: soon behind a long calculation, late behind a command that decides what the input means. */
  const arm = (): void => {
    if (timer !== null) clearTimeout(timer);
    timer = setTimeout(
      () => {
        overdue = true;
        announce(false);
      },
      routing > 0 ? routingHoldMs : holdMs,
    );
  };
  const wait = (outcome: PromiseLike<unknown>, command: boolean, decides: boolean = false): void => {
    if (command) commands += 1;
    else edits += 1;
    if (decides) routing += 1;
    if (commands + edits === 1 || (decides && routing === 1)) {
      overdue = false;
      arm();
    }
    const finish = (bad: boolean): void => {
      if (published) published().then(() => settle(command, decides, bad), () => settle(command, decides, bad));
      else settle(command, decides, bad);
    };
    outcome.then((value) => finish(refused(value)), () => finish(true));
  };
  return {
    track: (action, origin, outcome) => {
      if (EDIT_TURNS.has(action)) return wait(outcome, false, ROUTING_COMMANDS.has(action));
      if ((origin ?? "user") !== "user" || UNORDERED_ACTIONS.has(action)) return;
      wait(outcome, true, ROUTING_COMMANDS.has(action));
    },
    until: (turn) => {
      wait(turn, true);
      return turn;
    },
    publishedBy: (source) => {
      const current = () => source();
      published = current;
      return () => {
        if (published === current) published = null;
      };
    },
    pending: () => commands > 0 && !overdue,
    busy: () => commands + edits > 0 && !overdue,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
}

const rootBarriers = new WeakMap<object, InputBarrierV1>();

/** 🚦️ A shell and its viewports share a stable root reference across frame and surface changes. */
export function inputBarrierForRootV1(root: object): InputBarrierV1 {
  const existing = rootBarriers.get(root);
  if (existing) return existing;
  const barrier = createInputBarrierV1();
  rootBarriers.set(root, barrier);
  return barrier;
}

const inputBarriersByEventV1 = new WeakMap<Event, InputBarrierV1>();

/** 🪪️ Associates a native event with the shell that observed it. */
export function bindInputBarrierToEventV1(event: Event, barrier: InputBarrierV1): void { inputBarriersByEventV1.set(event, barrier); }

/** 🧭️ Looks up the observing shell without stopping the native event. */
export function inputBarrierForEventV1(event: Event): InputBarrierV1 | undefined { return inputBarriersByEventV1.get(event); }

/** 📏️ Most inputs one viewport holds; a hover move replaces the hover move before it, so a drag or a row of clicks is what fills it. */
export const HELD_INPUT_LIMIT = 256;

const COPIED_EVENT_FIELDS = ["bubbles", "cancelable", "composed", "detail", "view", "screenX", "screenY", "clientX", "clientY", "button", "buttons", "ctrlKey", "shiftKey", "altKey", "metaKey", "relatedTarget", "pointerId", "pointerType", "isPrimary", "width", "height", "pressure", "tiltX", "tiltY", "twist", "key", "code", "repeat"] as const;

/** 🧬️ A fresh event with everything a router reads of `event`: where, which buttons, keys and modifiers, as they were then. */
export function heldEventCopyV1(event: Event): Event {
  const init: Record<string, unknown> = {};
  for (const field of COPIED_EVENT_FIELDS) {
    const value = (event as unknown as Record<string, unknown>)[field];
    if (value !== undefined) init[field] = value;
  }
  return new (event.constructor as new (type: string, init: Record<string, unknown>) => Event)(event.type, init);
}

export type HeldInputV1<Entry> = {
  /** ✋️ Takes the entry when it has to wait; `false` lets it through now. */
  readonly offer: (entry: Entry, hover: boolean) => boolean;
  /** 🚿️ Delivers the held entries in order, stopping as soon as one of them makes the viewport wait again. */
  readonly flush: (deliver: (entry: Entry) => void) => void;
  /** 🗑️ Forgets every held entry and answers how many presses were among them. */
  readonly drop: () => number;
  readonly remove: (matches: (entry: Entry) => boolean) => void;
  readonly size: () => number;
};

/** ✋️ The ordered queue of one viewport that holds while `waiting` answers. `isPress` counts what a person would miss, `overflow` hears of an input that found the queue full. */
export function createHeldInputV1<Entry>(waiting: (entry: Entry) => boolean, isPress: (entry: Entry) => boolean, overflow: () => void, limit: number = HELD_INPUT_LIMIT): HeldInputV1<Entry> {
  let held: { readonly entry: Entry; readonly hover: boolean }[] = [];
  let delivering = false;
  return {
    offer: (entry, hover) => {
      if (delivering || (!waiting(entry) && held.length === 0)) return false;
      if ((hover || isPress(entry)) && held[held.length - 1]?.hover) held[held.length - 1] = { entry, hover };
      else if (held.length < limit) held.push({ entry, hover });
      else overflow();
      return true;
    },
    flush: (deliver) => {
      while (held.length > 0 && !waiting(held[0]!.entry)) {
        const next = held.shift()!;
        delivering = true;
        try {
          deliver(next.entry);
        } finally {
          delivering = false;
        }
      }
    },
    drop: () => {
      const presses = held.filter((row) => isPress(row.entry)).length;
      held = [];
      return presses;
    },
    remove: (matches) => { held = held.filter(({ entry }) => !matches(entry)); },
    size: () => held.length,
  };
}

/** 🚂️ Sends one message at a time: the next one leaves when the turn of the one before has settled, so it is handled against the state that turn published. An idle lane sends at once. */
export function createSendLaneV1(): ((send: () => unknown) => Promise<unknown>) & GestureBarrierLaneV1 {
  let tail: Promise<unknown> | null = null;
  const sendInOrder = (send: () => unknown): Promise<unknown> => {
    const sent = tail === null ? Promise.resolve(send()) : tail.then(send, send);
    const settled: Promise<unknown> = sent.then(
      () => void (tail === settled && (tail = null)),
      () => void (tail === settled && (tail = null)),
    );
    tail = settled;
    return sent;
  };
  return Object.assign(sendInOrder, { pending: () => tail !== null, after: sendInOrder });
}

/** 📦️ One held input: whether a person would miss it, and how to hand it over later; `deliver` answers `gone` when its target left the screen and `off` when it is there but switched off now. */
export type HeldEntryV1 = { readonly press: boolean; /** ⏳️ Whether it also waits for a turn that may still commit (keys and buttons do). */ readonly turns?: boolean; readonly deliver: () => HeldDeliveryV1 };

/** 📬️ What became of a held input. */
export type HeldDeliveryV1 = "used" | "gone" | "off";

const queues = new WeakMap<InputBarrierV1, { readonly held: HeldInputV1<HeldEntryV1>; readonly committing: { now: boolean }; overflown: () => void }>();

/** 🗂️ The one queue behind `barrier`, shared by keys, buttons and viewports so their order survives the wait. */
export function heldQueueOfV1(barrier: InputBarrierV1) {
  let queue = queues.get(barrier);
  if (!queue) {
    const committing = { now: false };
    const made = {
      committing,
      overflown: (): void => undefined,
      held: createHeldInputV1<HeldEntryV1>((entry) => committing.now || (entry.turns ? barrier.busy() : barrier.pending()), (entry) => entry.press, () => made.overflown()),
    };
    barrier.subscribe(() => void (committing.now = true));
    queues.set(barrier, (queue = made));
  }
  return queue;
}
