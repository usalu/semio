/** 📂️ Runs selection-only file intake without lending mutable placement to the browser. */
import { OriginalMediaCompletionRefused, OriginalMediaReadRefusal, sendOriginalMedia, type OriginalMediaFrame, type OriginalMediaSource } from "./original-media-sender.ts";
import { type OriginalMediaExchange, type OriginalMediaRequest } from "./original-media-wire.ts";

/** 🗣️ The localized notice key for a refused original-file transfer. */
export function originalMediaFailureNoticeV1(error: unknown, original = true) {
  if (error instanceof OriginalMediaReadRefusal) {
    switch (error.reason) {
      case "empty": return "import-empty-file";
      case "limit": return original ? "import-original-size-limit" : "import-size-limit";
      case "changed": return "import-file-changed";
    }
  }
  return "import-media-failed";
}

type PrepareOriginalMedia<Selected> = Readonly<{
  source(file: Selected, control: { signal: AbortSignal; current: () => boolean; progress: (completed: number, total: number) => void }): Promise<OriginalMediaSource>;
  submit(): void;
  refuse?(): Promise<void>;
}>;

export async function pickOriginalMedia<Selected extends OriginalMediaSource>(
  request: OriginalMediaRequest,
  exchange: OriginalMediaExchange,
  select: () => Promise<readonly Selected[]>,
  current: () => boolean,
  transfer: (file: OriginalMediaSource) => Readonly<{
    signal: AbortSignal;
    progress(completed: number, total: number | null): void;
    finish(): void;
  }>,
  prepare?: PrepareOriginalMedia<Selected>,
): Promise<"complete" | "cancelled"> {
  let task: ReturnType<typeof transfer> | undefined;
  let cancel: Promise<void> | undefined;
  let ownedAtRetirement = false;
  const owned = () => current() && exchange.current() && !task?.signal.aborted;
  const cancelIssued = () => {
    if (cancel === undefined) {
      ownedAtRetirement = owned();
      cancel = Promise.resolve().then(() => exchange.cross({ kind: "cancel", loan: request.loan }, undefined, () => true));
    }
    return cancel;
  };
  const sink = async (frame: OriginalMediaFrame, bytes?: Uint8Array) => {
    if (frame.kind === "cancel") return cancelIssued();
    if (frame.kind === "complete") {
      prepare?.submit();
      task?.progress(0, null);
    }
    try {
      const previewProgress = frame.kind === "complete" && task ? task.progress.bind(task) : undefined;
      await exchange.cross(frame, bytes, owned, task?.signal, previewProgress);
    } catch (error) {
      if (frame.kind === "complete" && error instanceof OriginalMediaCompletionRefused) await prepare?.refuse?.();
      throw error;
    }
  };
  try {
    if (!owned()) { await cancelIssued(); return "cancelled"; }
    if (request.source) throw new Error("original-media.draft-unavailable");
    const selected = await select();
    if (!owned() || selected.length === 0) { await cancelIssued(); return "cancelled"; }
    if (selected.length !== 1) throw new Error("original-media.selection-count");
    const file = selected[0]!;
    task = transfer(file);
    const signal = task.signal;
    const source = prepare ? await prepare.source(file, { signal, current: owned, progress: (completed, total) => task?.progress(completed, total * 2) }) : file;
    if (!owned()) { await cancelIssued(); return "cancelled"; }
    await sendOriginalMedia(request.loan, source, request.maximumFileBytes, sink, {
      signal, current: owned,
      progress: prepare ? (completed, total) => task?.progress(total + completed, total * 2) : task.progress,
    });
    return "complete";
  } catch (failure) {
    const retirementIssued = cancel !== undefined;
    try { await cancelIssued(); }
    catch (error) {
      if (!retirementIssued) throw new AggregateError([failure, error], "original-media.transfer-close");
      throw failure;
    }
    if ((!ownedAtRetirement || !current() || task?.signal.aborted) && !(failure instanceof AggregateError)) return "cancelled";
    throw failure;
  } finally {
    task?.finish();
  }
}
