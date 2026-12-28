/** 🚦️ When a running operation's progress is worth a repaint, and which operation Escape cancels; twin of the Rust module. */

export const SHOW_AFTER_US = 150_000;
export const INTERVAL_US = 100_000;
export const LONG_PAUSE_US = 10_000_000;

/** 📢️ What a screen reader is told, politely. */
export type Announcement = "started" | "running" | "finished" | "cancelled" | "failed";
export type Said = readonly [Announcement, string];

const WORDS: Readonly<Record<"en" | "de", Readonly<Record<Announcement, string>>>> = {
  en: { started: "started", running: "still running", finished: "finished", cancelled: "cancelled", failed: "failed" },
  de: { started: "gestartet", running: "läuft noch", finished: "fertig", cancelled: "abgebrochen", failed: "fehlgeschlagen" },
};

/** 🗣️ The sentence of one announcement. */
export const announcementText = (locale: "en" | "de", [said, label]: Said): string => `${label}: ${WORDS[locale][said]}`;

/** 🧾️ What a progress display shows; equal values are never painted twice. */
export type Shown = { readonly done: number; readonly total: number | null; readonly stage: string; readonly cancelling: boolean };

const painted = (shown: Shown): string => {
  const done = shown.total !== null && shown.total > 0 ? Math.floor((Math.min(shown.done, shown.total) * 100) / shown.total) : shown.done;
  return JSON.stringify([done, shown.stage, shown.cancelling]);
};

/** 🚦️ The repaint decisions of one operation. */
export class ProgressGate {
  private started: number | null = null;
  private last: { at: number; shown: Shown } | null = null;
  private preview: { at: number; sequence: number } | null = null;

  /** 📨️ Takes the newest state at `nowUs`; `true` asks for one repaint. */
  offer(nowUs: number, shown: Shown): boolean {
    this.started ??= nowUs;
    if (nowUs - this.started < SHOW_AFTER_US) return false;
    if (this.last) {
      const urgent = shown.cancelling && !this.last.shown.cancelling;
      if (painted(this.last.shown) === painted(shown) || (!urgent && nowUs - this.last.at < INTERVAL_US)) return false;
    }
    this.last = { at: nowUs, shown };
    return true;
  }

  /** 🫧️ Takes the number of the newest preview geometry; the first is painted at once, without the grace period. */
  offerPreview(nowUs: number, sequence: number): boolean {
    if (this.preview && (this.preview.sequence === sequence || nowUs - this.preview.at < INTERVAL_US)) return false;
    this.preview = { at: nowUs, sequence };
    return true;
  }

  /** 👁️ Whether the progress display was ever painted. */
  visible(): boolean {
    return this.last !== null;
  }

  /** 🖌️ Whether progress or preview was painted: then the end needs one repaint. */
  painted(): boolean {
    return this.visible() || this.preview !== null;
  }
}

/** 📣️ Turns the shown operations and their completions into announcements: the start, again after a long pause, and the end. */
export class Announcer {
  private readonly tracked = new Map<string, { label: string; cancelling: boolean; spokenUs: number }>();

  /** 👁️ A display of operation `id` is there; also called by a timer while it stays. */
  seen(nowUs: number, id: string, label: string, cancelling: boolean): Said | null {
    const tracked = this.tracked.get(id);
    if (!tracked) {
      this.tracked.set(id, { label, cancelling, spokenUs: nowUs });
      return ["started", label];
    }
    tracked.cancelling = cancelling;
    if (nowUs - tracked.spokenUs < LONG_PAUSE_US) return null;
    tracked.spokenUs = nowUs;
    return ["running", tracked.label];
  }

  /** 🫥️ The display went away: a cancelled operation is said at once, any other waits for its completion. */
  gone(id: string): Said | null {
    const tracked = this.tracked.get(id);
    if (!tracked?.cancelling) return null;
    this.tracked.delete(id);
    return ["cancelled", tracked.label];
  }

  /** 🔚️ The operation completed; one that was never shown says nothing. */
  completed(id: string, failed: boolean): Said | null {
    const tracked = this.tracked.get(id);
    if (!tracked) return null;
    this.tracked.delete(id);
    return [tracked.cancelling ? "cancelled" : failed ? "failed" : "finished", tracked.label];
  }
}

/** ⌨️ What holds the keyboard when Escape is pressed. */
export type EscapeState = { readonly control: boolean; readonly job: boolean; readonly preview: boolean };

/** 🪜️ Who takes one press of Escape; only that one. */
export type EscapeStep = "control" | "job" | "tool";

/** ⎋️ A focused field, menu or dialog first, then a job or its preview, then the tool. */
export function escapeStep(state: EscapeState): EscapeStep {
  return state.control ? "control" : state.job || state.preview ? "job" : "tool";
}

/** ⎋️ One live operation as Escape sees it. */
export type Target = { readonly operationId: number; readonly window: string | null; readonly visible: boolean; readonly cancelling: boolean };

/** 🎯️ The newest visible operation of `window` that is not already being cancelled. */
export function escapeTarget(targets: readonly Target[], window: string | null): number | null {
  if (window === null) return null;
  const ids = targets.filter((target) => target.visible && !target.cancelling && target.window === window).map((target) => target.operationId);
  return ids.length ? Math.max(...ids) : null;
}

/** ✂️ Whether the person may cancel an operation: it then is a row with a Cancel button and a target of Escape, both or neither. Released gestures and typed values waiting to be published are not. */
export const cancellable = (inputOnly: boolean, shown: boolean): boolean => shown && !inputOnly;
