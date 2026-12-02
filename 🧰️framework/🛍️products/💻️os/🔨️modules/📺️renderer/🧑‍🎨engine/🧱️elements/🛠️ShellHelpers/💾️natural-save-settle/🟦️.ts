/** 💾️ Natural-file save settling: a document revision landing during a save is absorbed by re-exporting the newest revision instead of failing the save. */
export const SAVED_REVISION_CHANGED_MESSAGE = "natural-file.saved-revision-changed";
export const SAVE_REVISION_ATTEMPT_LIMIT = 6;

/** 🔁️ True for the error a save raises when the document changed between persisting and verifying (or delivering) its archive. */
export function isSavedRevisionChanged(error: unknown): boolean {
  return error instanceof Error && error.message === SAVED_REVISION_CHANGED_MESSAGE;
}

/** 🔁️ Runs `attempt` (persist, export, verify, deliver of the current revision) again while a revision change interrupts it; bounded, cancellable, and any other failure propagates at once. */
export async function saveNewestRevisionV1<T>(attempt: (round: number) => Promise<T>, options: Readonly<{ signal: AbortSignal; limit?: number; onRetry?: (round: number) => void }>): Promise<T> {
  const limit = options.limit ?? SAVE_REVISION_ATTEMPT_LIMIT;
  for (let round = 1; ; round += 1) {
    if (options.signal.aborted) throw options.signal.reason;
    try {
      return await attempt(round);
    } catch (error) {
      if (!isSavedRevisionChanged(error) || round >= limit || options.signal.aborted) throw error;
      options.onRetry?.(round);
    }
  }
}
