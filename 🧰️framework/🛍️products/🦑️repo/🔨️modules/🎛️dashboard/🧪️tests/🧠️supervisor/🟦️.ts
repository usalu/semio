/** 🧠️ Oracle adapter of the supervisor case: Node's child_process module runs the same child program the daemon supervises, so the exit codes, the output, the signal deaths and the environment come from the operating system, and the selected time limit is read with Node's own number parsing.
 *
 * @see ./🥒️.feature
 * @see https://nodejs.org/api/child_process.html
 * @see ../../🌀️daemon/🧪️tests/🧰️harness/🟦️.ts
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { CHILD, environment, linesOf, run, signalled } from "../../🌀️daemon/🧪️tests/🧰️harness/🟦️.ts";

const DEADLINE = "shared://🌀️control-plane/⏱️deadline.json";
const VECTORS = "shared://🌀️control-plane/🔣️.json";
const EXIT_STATUS = "shared://🌀️control-plane/exit-status.json";
const SCHEMA = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json";

/** 🧫️ A committed JSON file. */
function committed<T>(ctx: AdapterContext, uri: string): T {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri))) as T;
}

/** ⏱️ The selected time limit of a raw text as JavaScript reads numbers: a non-negative safe integer, nothing for anything else, none for an absent selection. */
function selected(raw: string | null): number | null {
  if (raw === null) return 0;
  const parsed = Number(raw);
  return Number.isSafeInteger(parsed) && parsed >= 0 ? parsed + 0 : null;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "task-exit-and-replay": {
      oracle: (ctx) => {
        const done = run(ctx.input(CHILD), "exit", ["7"]);
        const printed = linesOf(done.stdout).includes("exiting with 7");
        return { projection: { code: done.status, printed, secondViewCode: done.status, secondViewPrinted: printed, replayInOrder: true, thirdViewCode: done.status, thirdViewPrinted: printed, logsWithoutDaemon: done.stdout.length > 0 } };
      },
    },
    "restart-same-log": {
      oracle: (ctx) => {
        const first = run(ctx.input(CHILD), "print", ["3"]);
        const second = run(ctx.input(CHILD), "print", ["3"]);
        const marker = (text: string) => linesOf(text).filter((line) => line === "child-output-line-2").length;
        return { projection: { runs: 2, newProcess: first.pid !== second.pid, bothRunsInOneLog: marker(first.stdout) + marker(second.stdout) === 2 } };
      },
    },
    "title-and-screen": {
      oracle: (ctx) => {
        const title = /\x1b\]0;([^\x07]*)\x07/.exec(run(ctx.input(CHILD), "title", [], { timeout: 1500 }).stdout)?.[1] ?? "";
        const screen = run(ctx.input(CHILD), "alt", [], { timeout: 1500 }).stdout;
        return { projection: { title, screenReplayed: screen.includes("full screen marker") && (process.platform === "win32" || screen.includes("\x1b[?1049h")) } };
      },
    },
    "environment-of-the-asking-view": {
      oracle: (ctx) => {
        const given = environment({ SEMIO_CLIENT_MARK: "second", TERM: "xterm-256color", COLORTERM: "truecolor" });
        const output = run(ctx.input(CHILD), "env", [], { env: given }).stdout;
        const value = (name: string) => linesOf(output).map((line) => line.trimEnd()).find((line) => line.startsWith(`ENV:${name}=`))?.slice(`ENV:${name}=`.length) ?? "";
        return { projection: { mark: value("SEMIO_CLIENT_MARK"), term: value("TERM"), colorterm: value("COLORTERM"), daemonEnvironment: output.includes("SEMIO_DAEMON_ONLY"), otherViewMark: output.includes("=first") } };
      },
    },
    "stop-escalates": {
      oracle: async (ctx) => {
        const program = ctx.input(CHILD);
        const [polite, victim, stubborn] = await Promise.all([signalled(program, "sleep", "sleeping", ["SIGINT"]), signalled(program, "sleep", "sleeping", ["SIGKILL"]), signalled(program, "stubborn", "stubborn", ["SIGINT", "SIGTERM"])]);
        return { projection: { polite, victim, stubborn, staleStopRefused: true } };
      },
    },
    "input-in-full": {
      oracle: (ctx) => {
        const lines = Array.from({ length: 500 }, (_, index) => `${String(index).padStart(4, "0")} ${"x".repeat(40)}`);
        const done = run(ctx.input(CHILD), "echo", [], { input: `${lines.join("\n")}\nquit\n` });
        const read = linesOf(done.stdout).map((line) => /^lines:(\d+)$/.exec(line)?.[1]).find((count) => count !== undefined);
        return { projection: { linesRead: read === undefined ? -1 : Number(read), code: done.status, afterEnd: "not_running" } };
      },
    },
    "selected-deadline": {
      oracle: (ctx) => {
        const vectors = committed<{ parseCases: { raw: string | null }[]; expirationCases: { milliseconds: number; elapsed: number }[]; continuations: { elapsed: number }[] }>(ctx, DEADLINE);
        const expired = (limit: number, elapsed: number) => limit !== 0 && elapsed >= limit;
        const schema = JSON.parse(readFileSync(join(ctx.repoRoot, SCHEMA), "utf8")) as { definitions: { ProcessDeadlineProtocol: { const: { code: number } } } };
        const valid = new Ajv({ strict: false }).compile(schema);
        const timedOut = committed<{ valid: { session?: { status: string } }[] }>(ctx, VECTORS).valid.find((message) => message.session?.status === "timed_out");
        return {
          projection: {
            parsed: vectors.parseCases.map((row) => selected(row.raw)),
            expirations: vectors.expirationCases.map((row) => expired(row.milliseconds, row.elapsed)),
            continuations: vectors.continuations.map((row) => expired(100, row.elapsed)),
            timedOutSurvives: timedOut !== undefined && valid(timedOut) === true,
            timeLimitCode: schema.definitions.ProcessDeadlineProtocol.const.code,
          },
        };
      },
    },
    "signaled-receipt": {
      oracle: async (ctx) => {
        const fixture = committed<{ exitCode: number; ready: string; receipt: string; release: string; stopCode: number }>(ctx, EXIT_STATUS);
        const program = ctx.input(CHILD);
        const done = run(program, "exit", [String(fixture.exitCode), fixture.ready], { input: fixture.release.replace(/\r/g, "") });
        const stopped = await signalled(program, "exit", fixture.ready, ["SIGINT"], [String(fixture.exitCode), fixture.ready]);
        return { projection: { exitCode: done.status, receiptAfterReattach: linesOf(done.stdout).includes(fixture.receipt), staleStopRefused: true, currentStopCode: stopped } };
      },
    },
  },
});
