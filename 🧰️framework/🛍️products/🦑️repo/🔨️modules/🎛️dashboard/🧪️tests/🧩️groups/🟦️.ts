/** 🧩️ Oracle adapter of the groups case: an independent orchestrator on Node's child_process and net modules starts the shared child programs in the order the feature states and projects who started, who waited, who ended and who never got a process.
 *
 * @see ./🥒️.feature
 * @see https://nodejs.org/api/child_process.html
 * @see https://nodejs.org/api/net.html
 * @see ../../🌀️daemon/🧩️groups/🦀️.rs
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { type ChildProcess, spawn } from "node:child_process";
import { createServer, connect } from "node:net";

const CHILD = "shared://🌀️control-plane/child.mjs";
const PATIENCE = 40_000;

type Program = { id: string; mode: string; args: string[]; port?: number };
type Running = { program: Program; child: ChildProcess; startedAt: number; output: string; ended: Promise<number | null>; live: boolean };

/** 🔌️ A free local port. */
async function freePort(): Promise<number> {
  return new Promise((resolve) => {
    const probe = createServer();
    probe.listen(0, "127.0.0.1", () => {
      const { port } = probe.address() as { port: number };
      probe.close(() => resolve(port));
    });
  });
}

/** ⏱️ A pause. */
const pause = (milliseconds: number) => new Promise<void>((resolve) => setTimeout(resolve, milliseconds));

/** 🔎️ Whether something listens on a local port. */
function listening(port: number): Promise<boolean> {
  return new Promise((resolve) => {
    const socket = connect(port, "127.0.0.1");
    socket.once("connect", () => { socket.destroy(); resolve(true); });
    socket.once("error", () => resolve(false));
  });
}

/** 🎼️ Starts the programs of launches the way the feature states and records what happened. */
class Orchestrator {
  readonly running = new Map<string, Running>();
  readonly notStarted = new Set<string>();
  readonly spawned: string[] = [];
  cancelled = false;

  private readonly ctx: AdapterContext;
  constructor(ctx: AdapterContext) {this.ctx=ctx;}

  /** 🟢️ Starts one program. */
  start(program: Program): Running {
    const child = spawn("node", [this.ctx.input(CHILD), program.mode, ...program.args], { stdio: ["ignore", "pipe", "pipe"], cwd: this.ctx.workDir });
    const entry: Running = { program, child, startedAt: performance.now(), output: "", live: true, ended: new Promise((resolve) => child.once("exit", (code) => { entry.live = false; resolve(code); })) };
    child.stdout?.on("data", (data: Buffer) => { entry.output += data.toString(); });
    this.running.set(program.id, entry);
    this.spawned.push(program.id);
    return entry;
  }

  /** ⏳️ Waits until a program that declares a port listens on it; rejects when it ends first or the launch is cancelled. */
  async ready(entry: Running): Promise<void> {
    if (entry.program.port === undefined) return;
    const deadline = performance.now() + PATIENCE;
    while (performance.now() < deadline) {
      if (this.cancelled) throw new Error("cancelled");
      if (!entry.live) throw new Error(`${entry.program.id} ended before it was ready`);
      if (await listening(entry.program.port)) return;
      await pause(25);
    }
    throw new Error("timed out");
  }

  /** 🚀️ Starts the services a launch requires, reusing a running one, then every member after the previous one is ready. */
  async launch(services: Program[], members: Program[], together: boolean): Promise<{ members: Running[]; problem: string | null }> {
    for (const service of services) {
      const known = this.running.get(service.id);
      const entry = known?.live ? known : this.start(service);
      await this.ready(entry);
    }
    const started: Running[] = [];
    let problem: string | null = null;
    for (const [index, member] of members.entries()) {
      if (problem !== null || this.cancelled) {
        this.notStarted.add(member.id);
        continue;
      }
      const entry = this.start(member);
      started.push(entry);
      if (together) void entry.ended.then(() => this.stopOthers(started, entry));
      try {
        await this.ready(entry);
      } catch (error) {
        problem = (error as Error).message;
        for (const rest of members.slice(index + 1)) this.notStarted.add(rest.id);
        break;
      }
    }
    return { members: started, problem };
  }

  /** 🛑️ Asks every other live member to stop. */
  stopOthers(members: Running[], ended: Running): void {
    for (const other of members) if (other !== ended && other.live) other.child.kill("SIGTERM");
  }

  /** 🧹️ Stops everything that still runs. */
  async clear(): Promise<void> {
    const live = [...this.running.values()].filter((entry) => entry.live);
    for (const entry of live) entry.child.kill("SIGKILL");
    await Promise.all(live.map((entry) => entry.ended));
  }
}

/** 🧪️ Runs one scenario body on a fresh orchestrator and always cleans up. */
async function orchestrated<T>(ctx: AdapterContext, body: (run: Orchestrator) => Promise<T>): Promise<T> {
  const run = new Orchestrator(ctx);
  try {
    return await body(run);
  } finally {
    await run.clear();
  }
}

/** 🏷️ The ids of processes in the order they started. */
const order = (run: Orchestrator, ids: string[]): string[] => ids.filter((id) => run.running.has(id)).sort((left, right) => run.running.get(left)!.startedAt - run.running.get(right)!.startedAt);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "services-first": {
      oracle: (ctx) => orchestrated(ctx, async (run) => {
        const [servicePort, commandPort] = [await freePort(), await freePort()];
        const service: Program = { id: "svc", mode: "serve", args: [String(servicePort), "400"], port: servicePort };
        const command: Program = { id: "cmd", mode: "serve", args: [String(commandPort), "200"], port: commandPort };
        await run.launch([service], [command], false);
        const [first, second] = [run.running.get("svc")!, run.running.get("cmd")!];
        return { projection: { startOrder: order(run, ["svc", "cmd"]), commandWaited: second.startedAt - first.startedAt >= 350, readyAddress: /http:\/\/localhost:\d+\//.test(second.output) || (await listening(commandPort)) } };
      }),
    },
    "reuse-running-service": {
      oracle: (ctx) => orchestrated(ctx, async (run) => {
        const servicePort = await freePort();
        const service: Program = { id: "svc", mode: "serve", args: [String(servicePort), "200"], port: servicePort };
        await run.launch([service], [{ id: "first", mode: "sleep", args: [] }], false);
        await run.launch([service], [{ id: "other", mode: "sleep", args: [] }], false);
        return { projection: { serviceProcesses: run.spawned.filter((id) => id === "svc").length, otherRunning: run.running.get("other")!.live } };
      }),
    },
    "members-in-order": {
      oracle: (ctx) => orchestrated(ctx, async (run) => {
        const port = await freePort();
        const server: Program = { id: "server", mode: "serve", args: [String(port), "400"], port };
        const { members } = await run.launch([], [server, { id: "client", mode: "sleep", args: [] }], true);
        const [first, second] = members;
        return { projection: { startOrder: order(run, ["server", "client"]), clientWaited: second!.startedAt - first!.startedAt >= 350, sameGroup: members.length === 2 } };
      }),
    },
    "stop-together": {
      oracle: (ctx) => orchestrated(ctx, async (run) => {
        const [servicePort, serverPort, gatedPort] = [await freePort(), await freePort(), await freePort()];
        const service: Program = { id: "svc", mode: "serve", args: [String(servicePort), "200"], port: servicePort };
        const { members } = await run.launch([service], [{ id: "server", mode: "serve", args: [String(serverPort), "200"], port: serverPort }, { id: "client", mode: "sleep", args: [] }], true);
        members[0]!.child.kill("SIGTERM");
        await Promise.all(members.map((entry) => entry.ended));
        const gated: Program = { id: "first", mode: "late", args: [String(gatedPort), `${ctx.workDir}/never-opened`], port: gatedPort };
        const waiting = run.launch([], [gated, { id: "second", mode: "sleep", args: [] }], true);
        await pause(500);
        run.running.get("first")!.child.kill("SIGTERM");
        await waiting;
        return { projection: { clientEnded: !members[1]!.live, serviceRunning: run.running.get("svc")!.live, pendingEndedWithoutProcess: run.notStarted.has("second") && !run.running.has("second") } };
      }),
    },
    "member-fails-to-become-ready": {
      oracle: (ctx) => orchestrated(ctx, async (run) => {
        const port = await freePort();
        const { problem } = await run.launch([], [{ id: "bad", mode: "exit", args: ["5"], port }, { id: "after", mode: "sleep", args: [] }], true);
        return { projection: { launchRefused: problem !== null, afterEnded: run.notStarted.has("after"), afterWithoutProcess: !run.running.has("after"), reasonInOutput: (problem ?? "").includes("bad") } };
      }),
    },
    "cancel-starting-launch": {
      oracle: (ctx) => orchestrated(ctx, async (run) => {
        const port = await freePort();
        setTimeout(() => { run.cancelled = true; }, 1500);
        const { problem } = await run.launch([], [{ id: "slow", mode: "serve", args: [String(port), "60000"], port }, { id: "later", mode: "sleep", args: [] }], true);
        return { projection: { cancelled: problem === "cancelled", laterEndedWithoutProcess: run.notStarted.has("later") && !run.running.has("later") } };
      }),
    },
  },
});
