type Terminal = { operation: bigint; lane: "terminal" | "fault" };
type Completion = { operation: bigint; fault?: unknown };
export async function waitForImportTerminal(input: { signal: AbortSignal; current: () => boolean; subscribeTerminal: (listener: (event: Terminal) => void) => () => void; subscribeCompletion: (listener: (event: Completion) => void) => () => void; dispatch: (admit: (operation: bigint | undefined) => void) => Promise<void>; timeoutMs: number }): Promise<void> {
  const terminals: Terminal[] = [], completions: Completion[] = [];
  let notify = () => {}, admitted = false, operation: bigint | undefined, overflow = false;
  const receive = <T>(list: T[], event: T) => { if (list.length >= 64) overflow = true; else list.push(event); notify(); };
  const offTerminal = input.subscribeTerminal(event => receive(terminals, event));
  let offCompletion = () => {};
  try {
    offCompletion = input.subscribeCompletion(event => receive(completions, event));
    input.signal.throwIfAborted();
    await input.dispatch(value => { if (admitted) throw Error("import.duplicate-admission"); admitted = true; operation = value; });
    input.signal.throwIfAborted();
    if (!input.current()) throw Error("import.owner-retired");
    if (!admitted) throw Error("import.missing-admission");
    if (operation === undefined) return;
    await new Promise<void>((resolve, reject) => {
      let timer: ReturnType<typeof setTimeout>;
      const finish = (error?: unknown) => { clearTimeout(timer); input.signal.removeEventListener("abort", abort); notify = () => {}; error === undefined ? resolve() : reject(error); };
      const abort = () => finish(input.signal.reason ?? Error("import.aborted"));
      notify = () => {
        if (overflow) return finish(Error("import.terminal-capacity"));
        if (input.signal.aborted) return abort();
        if (!input.current()) return finish(Error("import.owner-retired"));
        const terminal = terminals.find(event => event.operation === operation);
        const completion = completions.find(event => event.operation === operation);
        if (terminal?.lane === "fault" || completion?.fault !== undefined) return finish(Error("import.operation-fault"));
        if (terminal && completion) finish();
      };
      timer = setTimeout(() => finish(Error("import.terminal-timeout")), input.timeoutMs);
      input.signal.addEventListener("abort", abort, { once: true });
      notify();
    });
  } finally { offCompletion(); offTerminal(); }
}
