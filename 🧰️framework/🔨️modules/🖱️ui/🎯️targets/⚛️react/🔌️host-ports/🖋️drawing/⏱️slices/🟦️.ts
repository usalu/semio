/** ⏱️ Cooperative time slices for drawing work, see https://developer.mozilla.org/en-US/docs/Web/API/MessageChannel. */
const SLICE_MILLISECONDS = 4;
const ITEMS_PER_CLOCK = 64;

/** ⌛️ One cancellable run of work that hands the thread back about every four milliseconds. */
export class Slices {
  readonly signal?: AbortSignal;
  private started = performance.now();
  private items = 0;

  constructor(signal?: AbortSignal) {
    this.signal = signal;
    signal?.throwIfAborted();
  }

  /** 🔔️ Counts one small unit of work and tells whether the slice is used up. */
  due(): boolean {
    return ++this.items % ITEMS_PER_CLOCK === 0 && this.spent();
  }

  /** ⌚️ Whether the slice is used up, by the clock. */
  spent(): boolean {
    return performance.now() - this.started >= SLICE_MILLISECONDS;
  }

  /** ⏸️ Yields to the host, then rejects if the run was cancelled. */
  async pause(): Promise<void> {
    await yieldToHost();
    this.signal?.throwIfAborted();
    this.started = performance.now();
  }

  /** 🥁️ Advances a bounded kernel step and yields if the slice is used up. */
  async tick(): Promise<void> {
    if (this.spent()) await this.pause();
  }

  /** 🚰️ Runs a yielding scan to its result. */
  async drain<T>(scan: Generator<unknown, T>): Promise<T> {
    try {
      this.signal?.throwIfAborted();
      while (true) {
        const step = scan.next();
        this.signal?.throwIfAborted();
        if (step.done) return step.value;
        if (this.spent()) await this.pause();
      }
    } catch (error) {
      try { Reflect.apply(scan.return, scan, []); } catch {}
      throw error;
    }
  }
}

/** 📮️ Queues behind every pending task, so that painting, messages and timers of the host are never starved as by a prioritised continuation. */
function yieldToHost(): Promise<void> {
  const { setImmediate: immediate } = globalThis as { setImmediate?: (task: () => void) => unknown };
  if (immediate) return new Promise((resolve) => immediate(resolve));
  return new Promise((resolve) => {
    const channel = new MessageChannel();
    channel.port1.onmessage = () => {
      channel.port1.close();
      channel.port2.close();
      resolve();
    };
    channel.port2.postMessage(null);
  });
}
