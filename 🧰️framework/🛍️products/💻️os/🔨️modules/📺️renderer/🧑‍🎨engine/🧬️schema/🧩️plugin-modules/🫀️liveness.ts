/** 🫀️ Gives both renderers bounded, cancellable descriptor reads and reports progress without extending the overall deadline. */
import schema from "./🔣️.json" with { type: "json" };

const DEFAULT_IDLE_MS = schema["x-semio-admission"].descriptorReadIdleMilliseconds;
const DEFAULT_DEADLINE_MS = schema["x-semio-admission"].descriptorReadMaximumMilliseconds;

type DescriptorLiveness = {
  readonly idleMs?: number;
  readonly deadlineMs?: number;
  readonly onProgress?: () => void;
};

/** 🧭️ Aborts a reader on cancellation, inactivity or overall deadline even if it ignores its signal. */
export async function withDescriptorLivenessV1<Result>(
  read: (signal: AbortSignal, progress: () => void) => Promise<Result>,
  parent?: AbortSignal,
  { idleMs = DEFAULT_IDLE_MS, deadlineMs = DEFAULT_DEADLINE_MS, onProgress }: DescriptorLiveness = {},
): Promise<Result> {
  parent?.throwIfAborted();
  const controller = new AbortController();
  const forwardCancellation = () => controller.abort(parent?.reason);
  const timeout = (detail: string) => controller.abort(new Error(`plugin-catalog-invalid: descriptor ${detail}`));
  let finished = false;
  let idle: ReturnType<typeof setTimeout> | undefined;
  const refresh = () => {
    if (finished || controller.signal.aborted) return;
    if (idleMs < deadlineMs) {
      clearTimeout(idle);
      idle = setTimeout(() => timeout("idle timeout"), idleMs);
    }
  };
  let abort: (() => void) | undefined;
  const cancelled = new Promise<never>((_, reject) => {
    abort = () => reject(controller.signal.reason);
    controller.signal.addEventListener("abort", abort, { once: true });
  });
  const absolute = setTimeout(() => timeout("deadline"), deadlineMs);
  parent?.addEventListener("abort", forwardCancellation, { once: true });
  refresh();
  try {
    return await Promise.race([
      Promise.resolve().then(() => {
        controller.signal.throwIfAborted();
        return read(controller.signal, () => {
          if (finished || controller.signal.aborted) return;
          refresh();
          onProgress?.();
        });
      }),
      cancelled,
    ]);
  } finally {
    finished = true;
    clearTimeout(idle);
    clearTimeout(absolute);
    parent?.removeEventListener("abort", forwardCancellation);
    if (abort) controller.signal.removeEventListener("abort", abort);
  }
}
