/** ⏳️ Owns the fixture-only hold between an admitted archive reply and its next browser poll. */

type ArchivePhase = Readonly<{ operation: number; state: string; instance: number }>;
type ArchiveTrace = Readonly<{ held: ArchivePhase | null; aborted: boolean; terminal: ArchivePhase | null; outcome: string | null; reads: number; readInstance: number | null }>;
type ArchiveCancellationProbe = Readonly<{
  arm(): void;
  wait(signal: AbortSignal | undefined, status: Omit<ArchivePhase, "instance"> | undefined, instance: number): Promise<void> | undefined;
  observe(signal: AbortSignal | undefined, status: Omit<ArchivePhase, "instance">, instance: number): void;
  finish(signal: AbortSignal | undefined, outcome: string, instance: number): void;
  read(instance: number): void;
  snapshot(): ArchiveTrace;
}>;

declare global {
  interface Window {
    __cadArchiveCancellationProbe: ArchiveCancellationProbe;
  }
}

/** 🪝 Adds fixture observers at the unique status and next-poll sites without replacing any guest command. */
export function instrumentArchivePollingModule(source: string): string {
  const publish = /progress\?\.\(answer\.status\);/gu;
  const wait = /await\s+nextArchivePollTurnV1\(\);/gu;
  const finished = /if\s*\(step\.kind\s*===\s*"finished"\)\s*\{/gu;
  const read = /await\s+this\.ledger\.send\(\{\s*ReadDocumentArchive:\s*\{\s*seq\s*\}\s*\}\);/gu;
  if ([publish, wait, finished, read].some(anchor => [...source.matchAll(anchor)].length !== 1)) {
    throw new Error("CAD archive fixture requires one status publication, poll delay, completion, and archive read");
  }
  return source
    .replace(publish, "$&\n        globalThis.__cadArchiveCancellationProbe?.observe(signal, answer.status, this.ledger.instanceId);")
    .replace(wait, "await (globalThis.__cadArchiveCancellationProbe?.wait(signal, answer.status, this.ledger.instanceId) ?? nextArchivePollTurnV1());")
    .replace(finished, "$&\n        globalThis.__cadArchiveCancellationProbe?.finish(signal, step.outcome.kind, this.ledger.instanceId);")
    .replace(read, "$&\n    globalThis.__cadArchiveCancellationProbe?.read(this.ledger.instanceId);");
}

/** 🛑 Binds one future pending operation to its real task signal and releases it only on that signal's abort. */
export function installArchiveCancellationProbe(): void {
  let armed = false;
  let signalOwner: AbortSignal | undefined;
  let held: ArchivePhase | null = null;
  let terminal: ArchivePhase | null = null;
  let outcome: string | null = null;
  let reads = 0;
  let readInstance: number | null = null;
  window.__cadArchiveCancellationProbe = {
    arm() {
      if (armed || held !== null) throw new Error("CAD archive fixture is already in use");
      armed = true;
    },
    wait(signal, status, instance) {
      if (!armed || !signal || signal.aborted || !status || !Number.isSafeInteger(instance) || instance < 0 || (status.state !== "pending" && status.state !== "running")) return undefined;
      armed = false;
      signalOwner = signal;
      held = { operation: status.operation, state: status.state, instance };
      return new Promise<void>(resolve => signal.addEventListener("abort", () => resolve(), { once: true }));
    },
    observe(signal, status, instance) {
      if (signal && signal === signalOwner && instance === held?.instance && status.operation === held?.operation &&
          (status.state === "ready" || status.state === "cancelled" || status.state === "fault")) {
        terminal = { operation: status.operation, state: status.state, instance };
      }
    },
    finish(signal, result, instance) {
      if (signal && signal === signalOwner && instance === held?.instance && terminal !== null) outcome = result;
    },
    read(instance) {
      if (!Number.isSafeInteger(instance) || instance < 0) return;
      readInstance = instance;
      reads++;
    },
    snapshot() {
      return { held, aborted: signalOwner?.aborted === true, terminal, outcome, reads, readInstance };
    },
  };
}
