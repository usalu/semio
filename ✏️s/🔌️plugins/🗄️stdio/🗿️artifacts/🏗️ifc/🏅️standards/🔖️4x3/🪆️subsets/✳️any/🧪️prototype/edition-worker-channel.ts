import type {EditionMessage, EditionRequest} from "./edition.ts";

export const worker = globalThis as unknown as {
  onmessage: (event: MessageEvent<EditionRequest>) => void;
  postMessage: (message: EditionMessage) => void;
};

let latest = -Infinity;

/** ⏱️ Restarts progress throttling for a new worker request. */
export function resetProgress(): void {
  latest = -Infinity;
}

/** 📶 Posts bounded progress updates to the owning editor. */
export function progress(phase: string, completed: number, total: number): void {
  const now = performance.now();
  if (now - latest >= 75) {
    latest = now;
    worker.postMessage({kind:"progress",phase,completed,total});
  }
}
