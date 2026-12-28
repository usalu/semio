import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { setTimeout as delay } from "node:timers/promises";

type Renderer = "react" | "wgpu";
type Result = Readonly<{ code: number; output: string }>;
type RepoCommand = (args: readonly string[], hubOrigin?: string, signal?: AbortSignal) => Promise<Result>;

/** 🧭️ Runs the repository supervisor using the current workspace and an explicit Hub join. */
export function managedPlayCommandV1(workspace: string): RepoCommand {
  return (args, hubOrigin, signal) => new Promise((resolve, reject) => {
    const env = hubOrigin === undefined ? process.env : { ...process.env, S_HUB_URL: hubOrigin, S_LOCAL_ONLY: "0" };
    const child = spawn("repo", [...args, "--language=en"], { cwd: workspace, env, signal, stdio: ["ignore", "pipe", "inherit"] });
    const output: string[] = [];
    child.stdout.setEncoding("utf8").on("data", value => output.push(value));
    child.once("error", reject);
    child.once("close", (code, endedBy) => {
      if (code === null) reject(new Error("Play supervisor command ended by " + endedBy));
      else resolve({ code, output: output.join("") });
    });
  });
}

/** 🛎️ Starts one fresh Play target, drives its admitted URL, then confirms its supervisor released it. */
export async function withManagedPlayV1(
  command: RepoCommand, renderer: Renderer, name: string, hubOrigin: string, signal: AbortSignal, exercise: (url: URL) => Promise<void>,
): Promise<void> {
  const hub = new URL(hubOrigin);
  assert(hub.protocol === "http:" && ["127.0.0.1", "localhost", "[::1]"].includes(hub.hostname) && hub.origin === hubOrigin && hub.port, "An isolated loopback Hub origin is required");
  assert(/^[a-z0-9][a-z0-9-]{0,62}$/u.test(name), "A unique serve name is required");
  const target = "@semio-tech/framework-os-dev:dev-s-" + renderer + "-prototype";
  const readySignal = AbortSignal.any([signal, AbortSignal.timeout(900_000)]);
  const readiness = renderer === "wgpu" ? /WGPU browser ready: (https?:\/\/[^\s]+)/u : /\[dev\] serving s for agent .*? at (https?:\/\/[^\s]+)/u;
  signal.throwIfAborted();
  let started = false;
  let originalError: unknown;
  try {
    console.log("Starting managed Play " + target);
    const start = await command(["serve", "start", target, "--name=" + name, "--first-log-timeout=900", "--json"], hubOrigin);
    assert.equal(start.code, 0, "Play supervisor start failed " + start.output);
    started = true;
    let ready: Result;
    do {
      readySignal.throwIfAborted();
      ready = await command(["serve", "wait", name, "--timeout=45", "--json"], undefined, readySignal);
    } while (ready.code === 3);
    assert.equal(ready.code, 0, "Play did not become ready " + ready.output);
    const record = JSON.parse(ready.output);
    assert(record.version === 1 && record.name === name && record.phase === "ready" && typeof record.url === "string", "The requested Play owner must report its URL");
    let advertised: string | undefined;
    do {
      readySignal.throwIfAborted();
      const log = await command(["serve", "logs", name, "--tail=100"], undefined, readySignal);
      assert.equal(log.code, 0, "Play supervisor could not read the owned child log " + log.output);
      advertised = readiness.exec(log.output)?.[1];
      if (!advertised) {
        const status = await command(["serve", "status", name, "--json"], undefined, readySignal);
        assert.equal(status.code, 0, "Play ended before renderer readiness " + status.output);
        const current = JSON.parse(status.output);
        assert.equal(current.name, name);
        assert(["starting", "building", "ready"].includes(current.phase), "Play ended before renderer readiness");
        await delay(250, undefined, { signal: readySignal });
      }
    } while (!advertised);
    const url = new URL(advertised);
    if (url.hostname === "0.0.0.0") url.hostname = "127.0.0.1";
    assert(url.protocol === "http:" && ["127.0.0.1", "localhost", "[::1]"].includes(url.hostname) && url.port && !url.username && !url.password, "Play must report a loopback URL");
    assert.notEqual(url.port, hub.port, "Play cannot use the isolated Hub listener");
    await exercise(url);
  } catch (error) {
    originalError = error;
    throw error;
  } finally {
    try {
      const stop = await command(["serve", "stop", name, "--json"]);
      if (started || stop.code !== 2) assert.equal(stop.code, 0, "Play supervisor did not confirm shutdown " + stop.output);
    } catch (cleanupError) {
      if (originalError !== undefined) throw new AggregateError([originalError, cleanupError], "Play check and shutdown failed");
      throw cleanupError;
    }
  }
}
