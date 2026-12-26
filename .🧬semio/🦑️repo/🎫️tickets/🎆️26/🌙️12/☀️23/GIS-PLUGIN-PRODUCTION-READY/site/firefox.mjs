/** 🦊️ Opens a page in a private headless copy of Firefox, `~/.g/tools/Firefox.app` with updates switched off by policy, because starting the installed one runs its updater (WebDriver BiDi), runs scripts and takes timed screenshots. Usage: node firefox.mjs <url> <output folder> <ms|script.js> … */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const [url, out, ...steps] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const home = mkdtempSync(join(tmpdir(), "firefox-")), wait = (ms) => new Promise((done) => setTimeout(done, ms));
const browser = spawn(`${process.env.HOME}/.g/tools/Firefox.app/Contents/MacOS/firefox`, ["--headless", "--no-remote", "--profile", home, "--remote-debugging-port=9379", "--width", "1280", "--height", "900"], { stdio: "ignore" });
try {
  let socket;
  for (let attempt = 0; attempt < 80 && !socket; attempt++) {
    await wait(300);
    socket = await new Promise((done) => { const next = new WebSocket("ws://127.0.0.1:9379/session"); next.onopen = () => done(next); next.onerror = () => done(undefined); });
  }
  const pending = new Map(); let ordinal = 0;
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.method === "log.entryAdded" && message.params.level === "error") console.log("error", (message.params.text ?? "").slice(0, 400));
    pending.get(message.id)?.(message);
  };
  const send = (method, params = {}) => new Promise((done) => { pending.set(++ordinal, (message) => { if (message.type === "error") console.log(method, message.error, message.message?.slice(0, 200)); done(message.result); }); socket.send(JSON.stringify({ id: ordinal, method, params })); });
  await send("session.new", { capabilities: {} });
  await send("session.subscribe", { events: ["log.entryAdded"] });
  const context = (await send("browsingContext.getTree")).contexts[0].context;
  await send("browsingContext.setViewport", { context, viewport: { width: 1280, height: 800 } });
  await send("browsingContext.navigate", { context, url, wait: "none" });
  const start = Date.now();
  for (const step of steps) {
    if (step.endsWith(".js")) { const reply = await send("script.evaluate", { expression: readFileSync(step, "utf8"), target: { context }, awaitPromise: true }); if (reply?.result?.type === "string") console.log(reply.result.value); if (reply?.exceptionDetails) console.log("exception", reply.exceptionDetails.text); continue; }
    await wait(Math.max(0, Number(step) - (Date.now() - start)));
    const at = Date.now() - start, shot = await send("browsingContext.captureScreenshot", { context, format: { type: "image/jpeg", quality: 0.6 } });
    if (shot) writeFileSync(join(out, `${String(at).padStart(6, "0")}.jpg`), Buffer.from(shot.data, "base64"));
  }
} finally { browser.kill(); await wait(1500); rmSync(home, { recursive: true, force: true }); }
process.exit(0);
