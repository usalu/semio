/** ⏳️ Start the declared Grid 2D journey when its existing playground serves HTTP. */
const { spawn } = require("node:child_process");
const { setTimeout: delay } = require("node:timers/promises");
const { relative, resolve } = require("node:path");

const root = resolve(__dirname, "../../../../../../..");
const origin = "http://127.0.0.1:6042/";
const playground = Number(process.argv[2]);
if (!Number.isSafeInteger(playground) || playground < 2) throw Error("A live playground PID is required");

const cancellation = new AbortController();
for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => cancellation.abort());
const { signal } = cancellation;

function playgroundIsLive() {
  try {
    process.kill(playground, 0);
    return true;
  } catch (error) {
    if (error.code === "ESRCH") return false;
    throw error;
  }
}

async function serveIsReady() {
  try {
    const response = await fetch(origin, { signal: AbortSignal.any([signal, AbortSignal.timeout(2000)]) });
    const ready = response.ok && (response.headers.get("content-type") ?? "").includes("text/html");
    await response.body?.cancel();
    return ready;
  } catch {
    signal.throwIfAborted();
    return false;
  }
}

async function start() {
  console.log("Waiting for the Grid 2D playground already running on port 6042.");
  while (playgroundIsLive()) {
    if (await serveIsReady()) {
      const scenario = relative(root, resolve(__dirname, "wfc-browser-grid2d.ts"));
      const output = relative(root, resolve(__dirname, "🗑️generated", "browser-grid2d-live"));
      const args = ["dev", "time-travel", "--activated", "--universal", "--variant", "grid2d", "--serve", origin,
        "--renderer", "react", "--locales", "en,de", "--only", "101,102,103,9", "--scenario", scenario, "--out", output];
      console.log("Grid 2D is serving HTML. Launching the English and German browser scenarios.");
      const child = spawn(process.platform === "win32" ? "repo.exe" : "repo", args, { cwd: root, stdio: "inherit", signal });
      process.exitCode = await new Promise((resolveExit, reject) => {
        child.once("error", reject);
        child.once("exit", code => resolveExit(code ?? 1));
      });
      return;
    }
    await delay(5000, undefined, { signal });
  }
  throw Error("The existing Grid 2D playground exited before serving HTTP.");
}

start().catch(error => {
  if (!signal.aborted) console.error(error.message);
  process.exitCode = signal.aborted ? 130 : 1;
});
