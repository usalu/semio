import { join } from "node:path";

/** 🧭️ Runs the React host and one browser probe under the same repo capacity grant. */
const [probe, ...args] = process.argv.slice(2);
const probes = new Set(["🔍️browser-probe.ts", "🐍️journey-probe.mjs", "react-journey-probe.mjs"]);
if (!probes.has(probe)) throw new Error("Choose a React browser probe");

const port = Number(process.env.S_OS_PORT ?? 6029);
const root = new URL("/?plugin=generation3d", "http://127.0.0.1:" + port);
const launch = (file, args = [], overrides = {}) => Bun.spawn(
  [process.execPath, join(import.meta.dir, file), ...args],
  { stdout: "inherit", stderr: "inherit", env: { ...process.env, ...overrides } },
);
const server = launch("serve-generation3d-native.ts", [], { S_OS_PORT: String(port) });
let browser;
let stopped = false;

function stop() {
  stopped = true;
  if (browser?.exitCode === null) browser.kill("SIGTERM");
  if (server.exitCode === null) server.kill("SIGTERM");
}

process.on("SIGINT", stop);
process.on("SIGTERM", stop);

try {
  let ready = false;
  const deadline = Date.now() + 180_000;
  while (!stopped && server.exitCode === null && Date.now() < deadline) {
    try {
      const response = await fetch(root, { signal: AbortSignal.timeout(2000) });
      await response.body?.cancel();
      if (response.ok && server.exitCode === null) {
        ready = true;
        break;
      }
    } catch {}
    await Bun.sleep(1000);
  }
  if (!ready) throw new Error("The React host did not become ready");
  const probeArgs = probe === "🔍️browser-probe.ts" ? [root.href, ...args] : args;
  browser = launch(probe, probeArgs, { SEMIO_PROBE_URL: root.href });
  process.exitCode = await browser.exited;
} finally {
  stop();
  await server.exited;
}
