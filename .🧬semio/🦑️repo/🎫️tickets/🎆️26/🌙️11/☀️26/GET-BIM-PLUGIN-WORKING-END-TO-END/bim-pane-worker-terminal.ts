export type PaneLifecycleFact = Readonly<{
  lifetime: Readonly<{ activationGeneration: bigint; instanceId: number; guestLifetime: bigint }>;
  transitionSequence: bigint;
  paneEpoch: bigint;
  windowId: string;
  windowKindId: string;
  kind: "committed-mount" | "retired";
}>;
export type PaneLifecycleTerminal = Readonly<{ input: PaneLifecycleFact; outcome: "applied" | "rejected" }>;
type Current = (child: object, input: PaneLifecycleFact) => boolean;
type Run = (child: object, input: PaneLifecycleFact, signal: AbortSignal) => Promise<unknown>;
type Drain = (child: object, input: PaneLifecycleFact, signal: AbortSignal) => Promise<void>;
type Entry = { input: PaneLifecycleFact; state: "running" | "retry" | "done" | "rejected"; terminal: boolean; running?: Promise<void> };
const MAX_U64 = (1n << 64n) - 1n;
const natural = (x: unknown): x is bigint => typeof x === "bigint" && x > 0n && x <= MAX_U64;
const text = (x: unknown): x is string => typeof x === "string" && x.length > 0 && new TextEncoder().encode(x).length <= 256;
const record = (x: unknown, keys: string[]): x is Record<string, unknown> => !!x && typeof x === "object" && !Array.isArray(x) && Object.keys(x).sort().join() === keys.sort().join();
const equal = (a: PaneLifecycleFact, b: PaneLifecycleFact) => a.lifetime.activationGeneration === b.lifetime.activationGeneration && a.lifetime.instanceId === b.lifetime.instanceId && a.lifetime.guestLifetime === b.lifetime.guestLifetime && a.transitionSequence === b.transitionSequence && a.paneEpoch === b.paneEpoch && a.windowId === b.windowId && a.windowKindId === b.windowKindId && a.kind === b.kind;
function capture(raw: unknown): PaneLifecycleFact {
  if (!record(raw, ["lifetime","transitionSequence","paneEpoch","windowId","windowKindId","kind"]) || !record(raw.lifetime, ["activationGeneration","instanceId","guestLifetime"])) throw Error("pane-lifecycle-invalid-fact");
  const l = raw.lifetime;
  if (!natural(l.activationGeneration) || !natural(l.guestLifetime) || typeof l.instanceId !== "number" || !Number.isInteger(l.instanceId) || l.instanceId < 0 || l.instanceId > 0xffffffff || !natural(raw.transitionSequence) || !natural(raw.paneEpoch) || !text(raw.windowId) || !text(raw.windowKindId) || (raw.kind !== "committed-mount" && raw.kind !== "retired")) throw Error("pane-lifecycle-invalid-fact");
  return Object.freeze({ lifetime: Object.freeze({ activationGeneration:l.activationGeneration, instanceId:l.instanceId, guestLifetime:l.guestLifetime }), transitionSequence:raw.transitionSequence, paneEpoch:raw.paneEpoch, windowId:raw.windowId, windowKindId:raw.windowKindId, kind:raw.kind });
}
function successor(a: PaneLifecycleFact, b: PaneLifecycleFact): boolean {
  return a.lifetime.activationGeneration === b.lifetime.activationGeneration && a.lifetime.instanceId === b.lifetime.instanceId && a.lifetime.guestLifetime === b.lifetime.guestLifetime && a.windowId === b.windowId && a.windowKindId === b.windowKindId && a.transitionSequence < MAX_U64 && b.transitionSequence === a.transitionSequence + 1n && (a.kind === "committed-mount" ? b.kind === "retired" && b.paneEpoch === a.paneEpoch : b.kind === "committed-mount" && b.paneEpoch > a.paneEpoch);
}
function wait<T>(promise: Promise<T>, signal: AbortSignal): Promise<T> {
  signal.throwIfAborted();
  return new Promise<T>((resolve, reject) => {
    const cancel = () => { signal.removeEventListener("abort", cancel); reject(signal.reason); };
    signal.addEventListener("abort", cancel, { once:true });
    promise.then(value => { signal.removeEventListener("abort", cancel); resolve(value); }, error => { signal.removeEventListener("abort", cancel); reject(error); });
  });
}
/** 🧷 Binds one typed guest terminal and exact Worker publication drain to the current child. */
export class PaneLifecycleSettlement {
  private readonly entries = new Map<string, Entry>();
  private readonly abort = new AbortController();
  constructor(private readonly child: object, private readonly current: Current, private readonly run: Run, private readonly drain: Drain, private readonly limit = 4096) {
    if (!child || !Number.isSafeInteger(limit) || limit < 1 || limit > 4096) throw Error("pane-lifecycle-invalid-capacity");
  }
  async settle(child: object, raw: PaneLifecycleFact): Promise<void> {
    const input = capture(raw);
    this.assertCurrent(child,input);
    let entry = this.entries.get(input.windowId);
    if (entry && !equal(entry.input,input)) {
      if (entry.state !== "done" || !successor(entry.input,input)) throw Error("pane-lifecycle-conflict");
      entry = undefined;
    }
    if (!entry) {
      if (!this.entries.has(input.windowId) && this.entries.size >= this.limit) throw Error("pane-lifecycle-capacity");
      entry = { input, state:"retry", terminal:false };
      this.entries.set(input.windowId,entry);
    }
    if (entry.state === "done") return;
    if (entry.state === "rejected") throw Error("pane-lifecycle-rejected");
    if (entry.running) return entry.running;
    const owner = entry;
    owner.state = "running";
    const work = this.advance(owner).finally(() => { delete owner.running; });
    owner.running = work;
    return work;
  }
  close(): void { this.abort.abort(Error("pane-lifecycle-owner-retired")); }
  private assertCurrent(child: object, input: PaneLifecycleFact): void {
    this.abort.signal.throwIfAborted();
    if (child !== this.child || !this.current(child,input)) throw Error("pane-lifecycle-owner-retired");
  }
  private async advance(entry: Entry): Promise<void> {
    const input = entry.input, signal = this.abort.signal;
    try {
      if (!entry.terminal) {
        const terminal = await wait(this.run(this.child,input,signal),signal);
        this.assertCurrent(this.child,input);
        if (!record(terminal, ["input","outcome"]) || (terminal.outcome !== "applied" && terminal.outcome !== "rejected") || !equal(capture(terminal.input),input)) throw Error("pane-lifecycle-terminal-mismatch");
        if (terminal.outcome === "rejected") { entry.state = "rejected"; throw Error("pane-lifecycle-rejected"); }
        entry.terminal = true;
      }
      await wait(this.drain(this.child,input,signal),signal);
      this.assertCurrent(this.child,input);
      entry.state = "done";
    } catch (error) {
      if (entry.state !== "rejected") entry.state = "retry";
      throw error;
    }
  }
}
