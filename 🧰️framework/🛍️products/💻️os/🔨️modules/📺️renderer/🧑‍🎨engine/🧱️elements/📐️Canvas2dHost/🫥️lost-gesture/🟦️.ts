/** 🫥️ A gesture that draws is never lost without a word: from its release on it is watched until the program's history holds
 * it, and said to be missing when it does not, or when nothing answers. */

/** ⏱️ The longest releases may stay unanswered while none of them is answered: strokes queue behind each other. */
export const GESTURE_ANSWER_BOUND_MS_V1 = 30_000;
/** ⏱️ How long a new history entry may follow the answer. */
export const GESTURE_ENTRY_BOUND_MS_V1 = 3_000;
/** 📏️ The travel from which a release with a drawing tool must leave something. */
export const GESTURE_TRAVEL_PX_V1 = 6;

/** 🎫️ The key a release's arguments carry its watch under: the program never sees it. */
export const GESTURE_WATCH_V1 = Symbol("semio.canvas.gesture");

/** ✏️ Whether a drag with `utility` always adds to the drawing. */
export const drawsOnDragV1 = (utility: string): boolean => utility === "pencil" || utility === "brush" || (utility.startsWith("shape") && utility !== "shapePolygon");

export type GestureWatchV1 = Readonly<{
  /** ✅️ The history holds the gesture. */
  kept(): void;
  /** 🔎️ The release was answered without a history entry: `entered` is asked once more after the bound. */
  answered(entered: () => boolean): void;
  /** ❌️ The release was refused. */
  lost(): void;
}>;

/** ✋️ What is said when the system takes a gesture away: the stroke was kept as far as it went, the shape was not drawn, the move did not happen. */
export type InterruptedGestureV1 = "stroke-interrupted" | "shape-interrupted" | "move-interrupted";

export type GestureClockV1 = Readonly<{ setTimer(run: () => void, delayMs: number): unknown; clearTimer(handle: unknown): void }>;

/** 🏭️ One register of watched releases. */
export function createLostGesturesV1(clock: GestureClockV1) {
  const listeners = new Set<(notice: InterruptedGestureV1 | "stroke-lost") => void>(), waiting = new Set<() => void>();
  return Object.freeze({
    /** ✋️ Says what became of a gesture the system took away. */
    interrupted(notice: InterruptedGestureV1): void {
      for (const listener of [...listeners]) listener(notice);
    },
    subscribe(listener: (notice: InterruptedGestureV1 | "stroke-lost") => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    watch(): GestureWatchV1 {
      let open = true;
      const close = (missing: boolean): void => {
        if (!open) return;
        open = false;
        waiting.delete(restart);
        clock.clearTimer(timer);
        if (missing) for (const listener of [...listeners]) listener("stroke-lost");
      };
      let timer = clock.setTimer(() => close(true), GESTURE_ANSWER_BOUND_MS_V1);
      const restart = (): void => {
        clock.clearTimer(timer);
        timer = clock.setTimer(() => close(true), GESTURE_ANSWER_BOUND_MS_V1);
      };
      waiting.add(restart);
      const heard = (): void => {
        waiting.delete(restart);
        for (const other of [...waiting]) other();
      };
      return Object.freeze({
        kept: () => { heard(); close(false); },
        lost: () => { heard(); close(true); },
        answered(entered: () => boolean): void {
          if (!open) return;
          heard();
          clock.clearTimer(timer);
          timer = clock.setTimer(() => close(!entered()), GESTURE_ENTRY_BOUND_MS_V1);
        },
      });
    },
  });
}

/** 🫥️ The watched releases of this page. */
export const lostGesturesV1 = createLostGesturesV1({ setTimer: (run, delayMs) => setTimeout(run, delayMs), clearTimer: (handle) => clearTimeout(handle as ReturnType<typeof setTimeout>) });
