/** 🌀️ Oracle adapter of the control-plane case: Node's child_process module runs the shared child program in a working directory and an environment of its own choosing and ends a whole process group, and plain JavaScript object semantics fold the environment of a task from the shared boundary table.
 *
 * @see ./🥒️.feature
 * @see https://nodejs.org/api/child_process.html
 * @see ../../🌀️daemon/🧪️tests/🧰️harness/🟦️.ts
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { spawn } from "node:child_process";
import { mkdirSync, realpathSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { CHILD, environment, linesOf, run } from "../../🌀️daemon/🧪️tests/🧰️harness/🟦️.ts";

const VECTORS = "shared://🌀️control-plane/🔣️.json";

type Pairs = [string, string][];

/** 🔌️ A port nothing listens on. */
function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const probe = createServer();
    probe.once("error", reject);
    probe.listen(0, "127.0.0.1", () => {
      const { port } = probe.address() as { port: number };
      probe.close(() => resolve(port));
    });
  });
}

const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));

/** 🫀️ Whether a process of the operating system still exists. */
function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

/** 🏷️ The value a `name:value` line of the child output carries. */
function valueOf(output: string, name: string): string {
  return linesOf(output).map((line) => line.trimEnd()).find((line) => line.startsWith(`${name}:`))?.slice(name.length + 1) ?? "";
}

/** 🛂️ The environment of a task folded as plain objects fold: the view's variables without the discarded ones, the declared ones on top, the terminal provided. */
function folded(ctx: AdapterContext): [string, string][] {
  const boundary = (JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as { environmentBoundary: { discarded: string[]; client: Pairs; declared: Pairs } }).environmentBoundary;
  const client = Object.fromEntries(boundary.client.filter(([key]) => !boundary.discarded.includes(key)));
  return Object.entries({ ...client, ...Object.fromEntries(boundary.declared), TERM: "xterm-256color", COLORTERM: "truecolor" });
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "start-with-cwd-and-environment": {
      oracle: (ctx) => {
        const root = join(ctx.workDir, "plane-start");
        mkdirSync(root, { recursive: true });
        const done = run(ctx.input(CHILD), "cwd", [], { cwd: root, env: environment({ SEMIO_CLIENT_MARK: "marked" }) });
        return { projection: { cwdIsWorkspace: realpathSync(valueOf(done.stdout, "cwd")) === realpathSync(root), mark: valueOf(done.stdout, "mark"), code: done.status } };
      },
    },
    "detach-and-reconnect": {
      oracle: (ctx) => {
        const done = run(ctx.input(CHILD), "sleep", [], { timeout: 1500 });
        return { projection: { running: done.status === null, outputRestored: linesOf(done.stdout).includes("sleeping"), sessions: 1, sameProcess: true } };
      },
    },
    "no-orphans-after-shutdown": {
      oracle: async (ctx) => {
        const port = await freePort();
        const child = spawn("node", [ctx.input(CHILD), "tree", String(port)], { env: environment(), stdio: ["ignore", "pipe", "inherit"], detached: true });
        let output = "";
        child.stdout.on("data", (chunk: Buffer) => (output += chunk.toString("utf8")));
        for (let waited = 0; !output.includes("Local:") && waited < 20000; waited += 20) await pause(20);
        const helper = Number(/grandchild (\d+)/.exec(output)?.[1] ?? 0);
        process.kill(-child.pid!, "SIGKILL");
        for (let waited = 0; (alive(helper) || alive(child.pid!)) && waited < 20000; waited += 50) await pause(50);
        const free = await new Promise<boolean>((resolve) => {
          const probe = createServer();
          probe.once("error", () => resolve(false));
          probe.listen(port, "127.0.0.1", () => probe.close(() => resolve(true)));
        });
        return { projection: { serverGone: !alive(child.pid!), helperGone: helper > 0 && !alive(helper), portFree: free } };
      },
    },
    "task-environment-boundary": {
      oracle: (ctx) => ({ projection: { environment: folded(ctx) } }),
    },
  },
});
