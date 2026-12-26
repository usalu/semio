/** 📸️ Opens a page in a private headless browser and takes timed screenshots. Usage: node shots.mjs <url> <output folder> <ms|script.js> … (a script file runs in the page at that point) */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [url, out, ...times] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const home = mkdtempSync(join(out, "browser-")), wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const browser = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--remote-debugging-port=9378", `--user-data-dir=${home}`, "--no-first-run", "--window-size=1280,800", "about:blank"], { stdio: "ignore" });
try {
  let target;
  for (let attempt = 0; attempt < 60 && !target; attempt++) { await wait(250); target = await fetch("http://127.0.0.1:9378/json").then((reply) => reply.json()).then((all) => all.find((one) => one.type === "page")).catch(() => undefined); }
  const socket = new WebSocket(target.webSocketDebuggerUrl), pending = new Map();
  await new Promise((resolve) => { socket.onopen = resolve; });
  let ordinal = 0;
  socket.onmessage = ({ data }) => { const message = JSON.parse(data); if (message.method === "Runtime.consoleAPICalled") console.log(message.params.type, message.params.args.map((one) => one.value ?? one.description).join(" ").slice(0, 600)); pending.get(message.id)?.(message.result); };
  const send = (method, params = {}) => new Promise((resolve) => { pending.set(++ordinal, resolve); socket.send(JSON.stringify({ id: ordinal, method, params })); });
  await send("Page.enable"); await send("Runtime.enable"); await send("Page.navigate", { url });
  const start = Date.now();
  for (const time of times) {
    if (time.endsWith(".js")) { const { result } = await send("Runtime.evaluate", { expression: readFileSync(time, "utf8"), awaitPromise: true, returnByValue: true }); if (typeof result?.value === "string") console.log(result.value); continue; }
    await wait(Math.max(0, Number(time) - (Date.now() - start)));
    const at = Date.now() - start, { data } = await send("Page.captureScreenshot", { format: "jpeg", quality: 50, clip: { x: 0, y: 0, width: 1280, height: 800, scale: 0.35 } });
    writeFileSync(join(out, `${String(at).padStart(6, "0")}.jpg`), Buffer.from(data, "base64"));
  }
} finally { browser.kill(); await wait(1500); rmSync(home, { recursive: true, force: true }); }
process.exit(0);
