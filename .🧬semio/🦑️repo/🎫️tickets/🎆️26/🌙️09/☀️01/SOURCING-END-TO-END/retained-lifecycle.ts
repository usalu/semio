import { appendFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const { isOwnedCommandFailureV1, ownedCommandExitCodeV1, runOwnedCommand } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts"));

type Outcome = { kind: "exited"; code: number; status: number | null; signal: string | null } | { kind: "cancelled" } | { kind: "error"; message: string };
type Command = { command: string; args: string[]; env?: Record<string, string | undefined> };

export async function runLifecycle(ownerCommand: Command, watcherCommand: (pid: number) => Command, out: string): Promise<number> {
  const ownerStop = new AbortController(), watcherStop = new AbortController();
  let interrupted = false;
  const stop = () => { interrupted = true; ownerStop.abort(); watcherStop.abort(); };
  process.once("SIGINT", stop); process.once("SIGTERM", stop);
  let resolvePid!: (pid: number) => void;
  const pid = new Promise<number>(resolve => { resolvePid = resolve; });
  const run = async (command: Command, label: string, signal: AbortSignal, onSpawn?: (pid: number) => void): Promise<Outcome> => {
    try {
      await runOwnedCommand(command.command, command.args, process.cwd(), label, 0, { env: command.env ?? process.env, signal, onSpawn, input: "", output: { maximumBytes: 100_000_000, maximumLines: 1_000_000, stream: true }, outputConsumer: bytes => appendFileSync(join(out, `${label}.log`), bytes) });
      return { kind: "exited", code: 0, status: 0, signal: null };
    } catch (error) {
      if (isOwnedCommandFailureV1(error)) return { kind: "exited", code: ownedCommandExitCodeV1(error.outcome), status: error.outcome.status, signal: error.outcome.signal };
      if (signal.aborted) return { kind: "cancelled" };
      return { kind: "error", message: String(error) };
    }
  };
  try {
    const owner = run(ownerCommand, "owner", ownerStop.signal, value => { writeFileSync(join(out, "owner.pid"), `${value}\n`); resolvePid(value); });
    const first = await Promise.race([pid.then(value => ({ pid: value })), owner.then(value => ({ owner: value }))]);
    let ownerResult: Outcome, acceptance: Outcome, ownerFirst = false;
    if ("owner" in first) {
      ownerFirst = true; ownerResult = first.owner; acceptance = { kind: "error", message: "owner ended before watcher started" };
    } else {
      const watcher = run(watcherCommand(first.pid), "acceptance", watcherStop.signal);
      const terminal = await Promise.race([owner.then(value => ({ owner: value })), watcher.then(value => ({ acceptance: value }))]);
      if ("owner" in terminal) { ownerFirst = true; ownerResult = terminal.owner; watcherStop.abort(); acceptance = await watcher; }
      else { acceptance = terminal.acceptance; if (acceptance.kind === "exited") writeFileSync(join(out, "acceptance.exit"), `${acceptance.code}\n`); ownerStop.abort(); ownerResult = await owner; }
    }
    const result = interrupted ? 130 : !ownerFirst && acceptance.kind === "exited" ? acceptance.code : 1;
    if (ownerResult.kind === "exited") writeFileSync(join(out, "owner.exit"), `${ownerResult.code}\n`);
    if (acceptance.kind === "exited") writeFileSync(join(out, "acceptance.exit"), `${acceptance.code}\n`);
    writeFileSync(join(out, "results.json"), JSON.stringify({ owner: ownerResult, acceptance, result }) + "\n");
    return result;
  } finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
}
