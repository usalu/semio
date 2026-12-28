import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp } from "node:fs/promises";
import { createInterface } from "node:readline";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const dir = new URL("./🗑️generated/", import.meta.url);
await mkdir(dir, { recursive: true });
const profile = await mkdtemp(fileURLToPath(new URL("ff-bidi-", dir)));
const origin = process.argv[2] ?? "about:blank";
const executable = "/Applications/Firefox.app/Contents/MacOS/firefox";
const firefox = spawn(executable, ["-headless", "-no-remote", "-profile", profile, "--remote-debugging-port", "0", "about:blank"]);
let socket;
try {
  const consoleErrors = [];
  const address = await new Promise((resolve, reject) => {
    const timeout = setTimeout(() => reject(new Error("Firefox did not announce BiDi listener")), 12000);
    firefox.once("error", reject);
    firefox.once("exit", code => {
      clearTimeout(timeout);
      reject(new Error(`Firefox exited with status ${code}`));
    });
    for (const stream of [firefox.stdout, firefox.stderr]) {
      createInterface({ input: stream }).on("line", line => {
        const match = /WebDriver BiDi listening on (ws:\/\/[^ ]+)/.exec(line);
        if (!match) {
          if (line.includes("Could not find profile")) console.error(line);
          return;
        }
        clearTimeout(timeout);
        resolve(match[1]);
      });
    }
  });
  socket = new WebSocket(new URL("/session", address));
  await Promise.race([once(socket, "open"), delay(10000).then(() => { throw new Error("BiDi socket timed out"); })]);
  let sequence = 0;
  const command = (method, params = {}) => new Promise((resolve, reject) => {
    const id = ++sequence;
    const timeout = setTimeout(() => {
      socket.removeEventListener("message", receive);
      reject(new Error(`${method} timed out`));
    }, 12000);
    function receive({ data }) {
      const response = JSON.parse(data);
      if (response.id !== id) return;
      clearTimeout(timeout);
      socket.removeEventListener("message", receive);
      if (response.type === "error") reject(new Error(`${method}: ${response.message}`));
      else resolve(response.result);
    }
    socket.addEventListener("message", receive);
    socket.send(JSON.stringify({ id, method, params }));
  });
  socket.addEventListener("message", ({ data }) => {
    const response = JSON.parse(data);
    if (response.method === "log.entryAdded" && response.params.level === "error") consoleErrors.push(response.params.text);
  });
  const session = await command("session.new", { capabilities: {} });
  await command("session.subscribe", { events: ["log.entryAdded"] });
  const { contexts } = await command("browsingContext.getTree");
  const { context } = contexts[0];
  await command("browsingContext.navigate", { context, url: origin, wait: "interactive" });
  const evaluate = async code => {
    const r = await command("script.evaluate", { expression: code, target: { context }, awaitPromise: true });
    assert.equal(r.type, "success", JSON.stringify(r));
    return JSON.parse(r.result.value);
  };
  const supported = await evaluate(`JSON.stringify({
    jspi: typeof WebAssembly.Suspending === "function" && typeof WebAssembly.promising === "function",
    streaming: typeof WebAssembly.compileStreaming === "function",
    gzip: typeof DecompressionStream === "function",
    serviceWorker: "serviceWorker" in navigator,
    webGpu: !!navigator.gpu,
    indexedDb: !!globalThis.indexedDB,
  })`);
  console.log(JSON.stringify({ browser: session.capabilities.browserVersion, supported }));
  if (origin !== "about:blank") {
    const until = performance.now() + 70000;
    let state;
    do {
      state = await evaluate(`JSON.stringify({
        ready: document.documentElement.dataset.semioOsReady,
        error: document.documentElement.dataset.semioOsError,
        lang: document.documentElement.lang,
        title: document.title,
        canvas: !!document.querySelector('[data-surface-role="editor"] canvas'),
      })`);
      if (state.error || state.ready && state.canvas) break;
      await delay(350);
    } while (performance.now() < until);
    console.log(JSON.stringify({ state, consoleErrors }));
    assert(state.ready && state.canvas && !state.error);
  }
  await command("session.end");
} finally {
  socket?.close();
  if (firefox.exitCode === null) {
    firefox.kill();
    await Promise.race([once(firefox, "exit"), delay(3000)]);
  }
}
