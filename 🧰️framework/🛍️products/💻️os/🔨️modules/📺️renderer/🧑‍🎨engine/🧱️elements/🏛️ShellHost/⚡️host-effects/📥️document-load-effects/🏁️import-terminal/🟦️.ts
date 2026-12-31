type Terminal = Readonly<{ operation: bigint; lane: "terminal" | "fault" }>;
type Completion = Readonly<{ operation: bigint; fault?: unknown }>;
/** 🏁️ Joins one admitted operation with its completion and acknowledged terminal page. */
export async function awaitImportTerminalV1<T extends Completion>(input: { readonly signal: AbortSignal; readonly current: () => boolean; readonly subscribeTerminal: (listener: (event: Terminal) => void) => () => void; readonly subscribeCompletion: (listener: (event: T) => void) => () => void; readonly dispatch: (admit: (operation: bigint | undefined) => void) => Promise<void>; readonly timeoutMs: number }): Promise<T | undefined> {
  const terminals: Terminal[] = [], completions: T[] = [];
  let notify = () => {}, admitted = false, operation: bigint | undefined, overflow = false;
  const receive = <V>(list: V[], event: V) => { if (list.length >= 64) overflow = true; else list.push(event); notify(); };
  const offTerminal = input.subscribeTerminal(event => receive(terminals, event));
  let offCompletion = () => {};
  try {
    offCompletion = input.subscribeCompletion(event => receive(completions, event));
    input.signal.throwIfAborted();
    await input.dispatch(value => { if (admitted) throw new Error("import.duplicate-admission"); admitted = true; operation = value; });
    input.signal.throwIfAborted();
    if (!input.current()) throw new Error("import.owner-retired");
    if (!admitted) throw new Error("import.missing-admission");
    if (operation === undefined) return undefined;
    return await new Promise<T>((resolve, reject) => {
      let timer: ReturnType<typeof setTimeout>;
      const finish = (value?: T, error?: unknown) => { clearTimeout(timer); input.signal.removeEventListener("abort", abort); notify = () => {}; error === undefined ? resolve(value!) : reject(error); };
      const abort = () => finish(undefined, input.signal.reason ?? new Error("import.aborted"));
      notify = () => {
        if (overflow) return finish(undefined, new Error("import.terminal-capacity"));
        if (input.signal.aborted) return abort();
        if (!input.current()) return finish(undefined, new Error("import.owner-retired"));
        const terminal = terminals.find(event => event.operation === operation);
        const completion = completions.find(event => event.operation === operation);
        if (terminal && completion) {
          if (terminal.lane === "fault" && completion.fault === undefined) return finish(undefined, new Error("import.fault-without-completion"));
          finish(completion);
        }
      };
      timer = setTimeout(() => finish(undefined, new Error("import.terminal-timeout")), input.timeoutMs);
      input.signal.addEventListener("abort", abort, { once: true });
      notify();
    });
  } finally { offCompletion(); offTerminal(); }
}
