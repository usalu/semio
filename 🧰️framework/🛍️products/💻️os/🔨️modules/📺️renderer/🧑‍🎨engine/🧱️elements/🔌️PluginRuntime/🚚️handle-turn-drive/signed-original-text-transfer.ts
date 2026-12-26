/** 🛑️ Owns cancellation of one signed original text transfer until its serial receipt. */
import { sendOriginalMedia, type OriginalMediaLoan } from "./original-media-sender.ts";
import type { OriginalMediaExchange } from "./original-media-wire.ts";
import { openOriginalTextSource, type OriginalTextSource } from "./original-text-source.ts";

export function startSignedOriginalTextTransfer(
  loan: OriginalMediaLoan, source: OriginalTextSource, maximum: number, exchange: OriginalMediaExchange,
  taskSignal: AbortSignal, current: () => boolean, progress: (completed: number, total: number) => void,
) {
  const abort = new AbortController();
  const signal = AbortSignal.any([taskSignal, abort.signal]);
  const owned = () => current() && exchange.current() && !signal.aborted;
  let retirement: Promise<void> | undefined;
  const retire = () => retirement ??= exchange.cross({ kind: "cancel", loan }, undefined, () => true);
  const done = (async () => {
    try {
      const media = await openOriginalTextSource(source, maximum, () => { signal.throwIfAborted(); });
      await sendOriginalMedia(loan, media, maximum, (frame, bytes) => frame.kind === "cancel" ? retire() : exchange.cross(frame, bytes, owned), { signal, current: owned, progress });
    } catch (failure) {
      const issued = retirement !== undefined;
      try { await retire(); } catch (error) {
        if (!issued) throw new AggregateError([failure, error], "original-media.transfer-close");
      }
      throw failure;
    }
  })();
  let cancellation: Promise<{ kind: "applied" | "refused" }> | undefined;
  return { done, cancel: () => cancellation ??= (async (): Promise<{ kind: "applied" | "refused" }> => {
    abort.abort();
    try { await done; } catch {}
    return { kind: exchange.cancelAccepted?.() ? "applied" : "refused" };
  })() };
}
