/** 🦊️ Exercises the published Rewriting editor in stock Firefox through WebDriver BiDi. */
import { durableBrowserDocumentRevision } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/💾️checkpoint.ts";
import assert from "node:assert/strict";
import { serveBaselineSite } from "./🧪️baseline-server";
import { constants } from "node:fs";
import { cp, mkdir, mkdtemp, readdir, rm } from "node:fs/promises";
import { join, resolve, sep } from "node:path";

const release = process.argv[2];
if (!release) throw new Error("Usage: firefox-release.ts <site-root> [firefox-binary]");
const root = resolve(release);
const generated = join(import.meta.dirname, "🗑️generated");
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(generated + sep);
let stopServer: (() => void) | undefined;
let stopBrowser: (() => Promise<void>) | undefined;
let connection: WebSocket | undefined;
try {
  let executable = process.argv[3] ?? "firefox";
  if (!process.argv[3] && process.platform === "darwin") {
    const installed = "/Applications/Firefox.app";
    const isolated = join(scratch, "F.app");
    for (const entry of await readdir(installed, { recursive: true })) {
      assert.ok(join(isolated, entry).length <= 256, "The isolated Firefox bundle exceeds the path limit");
    }
    await cp(installed, isolated, { recursive: true, verbatimSymlinks: true, mode: constants.COPYFILE_FICLONE });
    executable = join(isolated, "Contents", "MacOS", "firefox");
  }
  const profile = join(scratch, "p");
  await mkdir(profile);
  const loopback = process.env.REWRITING_ACCEPTANCE_LOOPBACK_URL;
  let address: string;
  if (loopback) {
    const url = new URL(loopback);
    if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || !url.port ||
        url.username || url.password || url.pathname !== "/" || url.search || url.hash) {
      throw Error("Firefox acceptance requires an exact loopback origin");
    }
    address = url.href;
  } else {
    const server = serveBaselineSite(root, 0);
    stopServer = () => server.stop(true);
    address = server.url.href;
  }
  const headful = process.env.FIREFOX_HEADFUL ?? (process.platform === "darwin" ? "1" : "0");
  const display = headful === "1" ? [] : ["--headless"];
  const browser = Bun.spawn([executable, ...display, "--no-remote", "--profile", profile, "--remote-debugging-port=0", "about:blank"], {
    stdin: "ignore", stdout: "pipe", stderr: "pipe",
  });
  stopBrowser = async () => {
    browser.kill();
    const stop = setTimeout(() => browser.kill("SIGKILL"), 5_000);
    try { await browser.exited; } finally { clearTimeout(stop); }
  };
  const endpoint = Promise.withResolvers<string>();
  const tails: string[] = [];
  async function observe(stream: ReadableStream<Uint8Array>, index: number) {
    const output = stream.getReader();
    const decode = new TextDecoder();
    tails[index] = "";
    while (true) {
      const { done, value } = await output.read();
      if (done) break;
      tails[index] = (tails[index] + decode.decode(value, { stream: true })).slice(-2000);
      const match = tails[index].match(/WebDriver BiDi listening on (ws:\/\/(?:127\.0\.0\.1|localhost|\[::1\]):\d+)/iu);
      if (match) endpoint.resolve(match[1]);
    }
  }
  void Promise.all([observe(browser.stdout, 0), observe(browser.stderr, 1)]).then(() => endpoint.reject(new Error(`Firefox exited before starting BiDi. ${tails.join("\n")}`)), endpoint.reject);
  const timeout = setTimeout(() => endpoint.reject(new Error(`Firefox did not start BiDi. ${tails.join("\n")}`)), 25_000);
  let url: string;
  try { url = await endpoint.promise; } finally { clearTimeout(timeout); }
  const socket = new WebSocket(url + "/session");
  connection = socket;
  const messages: string[] = [];
  await new Promise<void>((ready, fail) => {
    socket.addEventListener("open", () => ready(), { once: true });
    socket.addEventListener("error", () => fail(new Error("Firefox BiDi connection failed")), { once: true });
  });
  let nextId = 0;
  async function send(method: string, params: Record<string, unknown> = {}) {
    const id = ++nextId;
    return await new Promise<any>((ready, fail) => {
      const timer = setTimeout(() => {
        socket.removeEventListener("message", receive);
        fail(new Error(`Firefox BiDi timed out during ${method}`));
      }, 20_000);
      function receive(event: MessageEvent) {
        const reply = JSON.parse(String(event.data));
        if (reply.id !== id) return;
        clearTimeout(timer);
        socket.removeEventListener("message", receive);
        if (reply.type === "error") fail(new Error(`${method}: ${reply.error} ${reply.message}`));
        else ready(reply.result);
      }
      socket.addEventListener("message", receive);
      socket.send(JSON.stringify({ id, method, params }));
    });
  }
  const session = await send("session.new", { capabilities: { alwaysMatch: { browserName: "firefox" } } });
  socket.addEventListener("message", (event) => {
    const reply = JSON.parse(String(event.data));
    if (reply.method !== "log.entryAdded" || !["error", "warn"].includes(reply.params.level)) return;
    if (messages.length === 6) messages.shift();
    messages.push(String(reply.params.text).slice(0, 512));
  });
  await send("session.subscribe", { events: ["log.entryAdded"] });
  console.info(`Testing Firefox ${session.capabilities.browserVersion}`);
  const { context } = await send("browsingContext.create", { type: "tab" });
  const readyStarted = performance.now();
  await send("browsingContext.navigate", { context, url: address, wait: "interactive" });
  async function evaluate<T extends string | boolean | number = string | boolean>(expression: string): Promise<T> {
    const result = await send("script.evaluate", { expression, target: { context }, awaitPromise: true });
    if (result.type !== "success") throw new Error(JSON.stringify(result.exceptionDetails));
    return result.result.value;
  }
  const apply = `[...document.querySelectorAll("button")].find(b => b.textContent.trim() === "Apply to graph" || b.getAttribute("aria-label") === "Apply to graph")`;
  const statuses = `[...document.querySelectorAll('[role="status"], [role="alert"]')].map(e => e.getAttribute("aria-label") || e.innerText)`;
  async function waitFor(expression: string, description: string, milliseconds = 85_000) {
    const deadline = performance.now() + milliseconds;
    while (performance.now() < deadline) {
      if (await evaluate(expression)) return;
      await Bun.sleep(200);
    }
    const diagnostic = await evaluate(`JSON.stringify({ title: document.title, statuses: ${statuses}, storageText: document.body.innerText.split("\\n").filter(l => /sav|stor|browser/i.test(l)).slice(-12), jspi: typeof WebAssembly.promising, secureContext: isSecureContext })`);
    throw new Error(`Firefox did not ${description}. ${diagnostic}\n${messages.join("\n")}`);
  }
  await waitFor(`!!(${apply})?.getClientRects().length && !(${apply})?.disabled`, "enable Apply");
  const coldReadyMs = Math.round(performance.now() - readyStarted);
  console.info(`Firefox enabled Apply in ${coldReadyMs} ms`);
  await waitFor(`document.body.innerText.includes("Finished after 1 step.")`, "show the one-step preview");
  const revision = `(${durableBrowserDocumentRevision.toString()})()`;
  const beforeApply = await evaluate<number>(revision);
  assert.ok(beforeApply > 0);
  await evaluate(`(${apply}).focus(); true`);
  await send("input.performActions", {
    context,
    actions: [{ type: "key", id: "keyboard", actions: [{ type: "keyDown", value: "\uE007" }, { type: "keyUp", value: "\uE007" }] }],
  });
  await waitFor(`document.body.innerText.includes("Finished after 0 steps.")`, "show the applied graph");
  console.info("Firefox applied the one-step preview");
  await waitFor(`${revision}.then(value => value > ${beforeApply})`, "commit a new graph checkpoint", 30_000);
  await send("browsingContext.reload", { context, wait: "interactive" });
  await waitFor(`document.body.innerText.includes("Finished after 0 steps.")`, "restore the applied graph");
  assert.equal(session.capabilities.browserName, "firefox");
  console.log(JSON.stringify({ browser: session.capabilities.browserVersion, coldReadyMs, address, restoredAppliedGraph: true }));
  await send("session.end");
} finally {
  connection?.close();
  stopServer?.();
  try { await stopBrowser?.(); }
  finally { await rm(scratch, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 }); }
}
