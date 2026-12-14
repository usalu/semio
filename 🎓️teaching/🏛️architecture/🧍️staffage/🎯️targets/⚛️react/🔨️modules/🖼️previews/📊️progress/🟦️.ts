/** 📊️ The progress of the previews of a page: how many of the figures that were asked for are drawn, the cancel that holds the waiting ones and the retry that draws them again. A batch starts counting from zero when the first preview asks after the last one was drawn.
 *
 * @see ../🚦️live/🟦️.ts — `runFigure`, which tracks every preview it draws
 * @see ../../🗃️browse/🟦️.tsx — the notice that shows it
 */
import { useSyncExternalStore } from "react";

/** 🎟️ What a tracked preview lets the progress do: stop asking for its drawing, and ask again. */
export type ProgressTarget = { readonly hold: () => void; readonly resume: () => void };

/** 📸️ The counts of the current batch and whether the reader cancelled it. */
export type PreviewProgressState = { readonly done: number; readonly total: number; readonly held: boolean };

/** 🔖️ The handle of one tracked preview: it was `drawn`, or it `stop`ped before it was. */
export type ProgressMark = { readonly drawn: () => void; readonly stop: () => void };

/** 📊️ The counter of one document's previews. */
export class PreviewProgress {
  readonly #waiting = new Set<ProgressTarget>();
  readonly #listeners = new Set<() => void>();
  #state: PreviewProgressState = { done: 0, total: 0, held: false };

  get state(): PreviewProgressState {
    return this.#state;
  }

  get waiting(): number {
    return this.#waiting.size;
  }

  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  track(target: ProgressTarget): ProgressMark {
    const fresh = this.#waiting.size === 0;
    this.#waiting.add(target);
    this.#set(fresh ? { done: 0, total: 1, held: this.#state.held && !fresh } : { ...this.#state, total: this.#state.total + 1 });
    if (this.#state.held) target.hold();
    let open = true;
    return {
      drawn: () => {
        if (!open) return;
        open = false;
        this.#waiting.delete(target);
        this.#set({ ...this.#state, done: this.#state.done + 1, held: this.#state.held && this.#waiting.size > 0 });
      },
      stop: () => {
        if (!open) return;
        open = false;
        this.#waiting.delete(target);
        this.#set({ ...this.#state, total: this.#state.total - 1, held: this.#state.held && this.#waiting.size > 0 });
      },
    };
  }

  cancel(): void {
    if (this.#waiting.size === 0 || this.#state.held) return;
    this.#set({ ...this.#state, held: true });
    for (const target of [...this.#waiting]) target.hold();
  }

  retry(): void {
    if (!this.#state.held) return;
    this.#set({ ...this.#state, held: false });
    for (const target of [...this.#waiting]) target.resume();
  }

  #set(next: PreviewProgressState): void {
    this.#state = next;
    for (const listener of [...this.#listeners]) listener();
  }
}

/** 🌐️ The progress of the previews of this page. */
export const previewProgress = new PreviewProgress();

/** 🪝️ The counts of the previews drawing now, and the number still waiting. */
export function usePreviewProgress(): PreviewProgressState & { readonly waiting: number } {
  const state = useSyncExternalStore(previewProgress.subscribe, () => previewProgress.state, () => previewProgress.state);
  return { ...state, waiting: previewProgress.waiting };
}
