import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

/** 🦊️ Checks the PDF site on an installed Firefox through a temporary WebDriver BiDi session. */
const url = new URL(process.env.PDF_PANE_URL ?? "http://127.0.0.1:6292/");
assert.equal(url.hostname, "127.0.0.1");
const defaultExecutables = {
  darwin: "/Applications/Firefox.app/Contents/MacOS/firefox",
  win32: join(process.env.ProgramFiles ?? "C:\\Program Files", "Mozilla Firefox", "firefox.exe"),
};
const executable = process.env.PDF_FIREFOX_BINARY ?? defaultExecutables[process.platform] ?? "firefox";
const evidenceName = process.env.PDF_JOURNEY_OUT ?? "pages-firefox-native";
assert.match(evidenceName, /^[A-Za-z0-9][A-Za-z0-9_-]{0,40}(?:\/[A-Za-z0-9][A-Za-z0-9_-]{0,40})?$/u);
const out = fileURLToPath(new URL("./🗑️generated/" + evidenceName, import.meta.url));
await mkdir(out, { recursive: true });
const profile = await mkdtemp(join(out, "profile-"));
const firefox = spawn(executable, ["--headless", "--no-remote", "--profile", profile, "--remote-debugging-port", "0", "about:blank"], {
  stdio: ["ignore", "ignore", "pipe"],
});
const closed = once(firefox, "close").catch(() => undefined);
let ws;
try {
  const endpoint = await new Promise((resolve, reject) => {
    let output = "";
    const timer = setTimeout(() => reject(new Error("Firefox did not announce its loopback endpoint")), 10000);
    firefox.stderr.on("data", chunk => {
      output = (output + chunk.toString()).slice(-4000);
      const match = output.match(/WebDriver BiDi listening on (ws:\/\/127\.0\.0\.1:\d+)/u);
      if (match) { clearTimeout(timer); resolve(match[1]); }
    });
    firefox.once("error", error => { clearTimeout(timer); reject(error); });
    firefox.once("exit", status => { clearTimeout(timer); reject(new Error(`Firefox exited with status ${status}`)); });
  });
  ws = new WebSocket(endpoint + "/session");
  await once(ws, "open", { signal: AbortSignal.timeout(10000) });
  let messageId = 0;
  async function send(method, params = {}) {
    const id = ++messageId;
    const signal = AbortSignal.timeout(15000);
    const reply = new Promise((resolve, reject) => {
      signal.addEventListener("abort", () => reject(new Error(`Firefox did not reply to ${method}`)), { once: true });
      const receive = event => {
        const response = JSON.parse(event.data);
        if (response.id !== id) return;
        ws.removeEventListener("message", receive);
        if (response.type === "error") reject(new Error(`${method} failed: ${response.message}`));
        else resolve(response.result);
      };
      ws.addEventListener("message", receive, { signal });
    });
    ws.send(JSON.stringify({ id, method, params }));
    return reply;
  }
  const session = await send("session.new", { capabilities: {} });
  const result = await send("browsingContext.getTree", { maxDepth: 0 });
  const context = result.contexts[0].context;
  await send("browsingContext.navigate", { context, url: url.href, wait: "interactive" });
  const expression = `(() => {
    const canvas = document.querySelector(".semio-canvas-2d-host canvas");
    const painted = canvas?.width && canvas.height && canvas.getContext("2d")?.getImageData(canvas.width >> 1, canvas.height >> 1, 1, 1).data[3] === 255;
    return JSON.stringify({
    ready: document.documentElement.dataset.semioOsReady,
    error: document.documentElement.dataset.semioOsError,
    jspi: typeof WebAssembly.Suspending,
    painted: !!painted,
    language: document.documentElement.lang,
    body: document.body.innerText.slice(0, 250)
    });
  })()`;
  const deadline = Date.now() + 45000;
  let observed;
  do {
    const value = await send("script.evaluate", { expression, target: { context }, awaitPromise: false });
    observed = JSON.parse(value.result.value);
    if ((observed.ready && observed.painted) || observed.error) break;
    await delay(350);
  } while (Date.now() < deadline);
  assert.equal(observed.ready, "stdio-pdf-1-7");
  assert(observed.painted);
  const german = observed.language.startsWith("de");
  const titleField = german ? 'input[aria-label="Titel"]' : 'input[aria-label="Title"]';
  const startLabel = german ? "Mit leerem Dokument beginnen" : "Start with a blank document";
  const evaluate = async expression => {
    const reply = await send("script.evaluate", { expression, target: { context }, awaitPromise: false });
    if (reply.type === "exception") throw new Error(reply.exceptionDetails.text);
    return reply.result.value;
  };
  await evaluate(`Array.from(document.querySelectorAll("button")).find(button => button.textContent.trim() === ${JSON.stringify(startLabel)})?.click()`);
  await delay(Number(process.env.PDF_FIREFOX_PRE_EDIT_DELAY_MS ?? 0));
  const expectedTitle = "Firefox edit";
  const focusTitle = `(() => {
    const field = document.querySelector(${JSON.stringify(titleField)});
    if (!field || field.closest("[inert]") || document.querySelector("[data-semio-blank-starting]")) return false;
    field.focus();
    field.select();
    return document.activeElement === field;
  })()`;
  const focusDeadline = Date.now() + 10000;
  let focused = false;
  do {
    focused = await evaluate(focusTitle);
    if (!focused) await delay(50);
  } while (!focused && Date.now() < focusDeadline);
  assert.equal(focused, true, "The title field must accept keyboard focus after document initialization");
  await send("input.performActions", {
    context,
    actions: [{ type: "key", id: "document-title", actions: [...expectedTitle, "\uE007"].flatMap(value => [
      { type: "keyDown", value }, { type: "keyUp", value },
    ]) }],
  });
  const titleRead = `document.querySelector(${JSON.stringify(titleField)})?.value ?? ""`;
  assert.equal(await evaluate(titleRead), expectedTitle);
  const checkpointCount = await evaluate('Object.keys(sessionStorage).filter(key => key.startsWith("semio.text-draft.v1:")).length');
  await delay(Number(process.env.PDF_FIREFOX_RELOAD_DELAY_MS ?? 3000));
  await send("browsingContext.reload", { context, wait: "interactive" });
  const recoveryDeadline = Date.now() + 20000;
  let restored = "";
  do {
    restored = await evaluate(titleRead);
    if (restored === expectedTitle) break;
    await delay(350);
  } while (Date.now() < recoveryDeadline);
  const screenshot = await send("browsingContext.captureScreenshot", { context });
  await writeFile(join(out, "native-ready.png"), Buffer.from(screenshot.data, "base64"));
  const report = { firefox: session.capabilities.browserVersion, ...observed, typedTitle: expectedTitle, checkpointCount, restoredTitle: restored };
  await writeFile(join(out, "results.json"), JSON.stringify(report, null, 2));
  console.log(JSON.stringify(report));
  assert.equal(restored, expectedTitle);
  await send("session.end");
} finally {
  ws?.close();
  firefox.kill();
  await closed;
  await rm(profile, { recursive: true, force: true });
}
