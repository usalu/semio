/** 🐌️ Saves a map, then opens it again and again on a slowed processor in several browsers at once, and counts openings that end without the document. Usage: node stress.mjs <origin> <browsers> <openings each> <slowdown> <output folder> */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const [origin, browsers, openings, slowdown, out] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms)), drop = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "page/drop.js"), "utf8");
const BUSY = /Rebuilding|Opening|Loading semio|Reading|Restoring/;
async function one(number) {
  const port = 9390 + number, home = mkdtempSync(join(out, "browser-")), result = { opened: 0, lost: 0, late: 0, times: [], says: [] };
  const browser = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${home}`, "--no-first-run", "--window-size=1280,800", "about:blank"], { stdio: "ignore" });
  try {
    let target;
    for (let attempt = 0; attempt < 80 && !target; attempt++) { await wait(250); target = await fetch(`http://127.0.0.1:${port}/json`).then((reply) => reply.json()).then((all) => all.find((entry) => entry.type === "page")).catch(() => undefined); }
    const socket = new WebSocket(target.webSocketDebuggerUrl), pending = new Map();
    await new Promise((resolve) => { socket.onopen = resolve; });
    let ordinal = 0, failed = false;
    socket.onmessage = ({ data }) => {
      const message = JSON.parse(data);
      if (message.method === "Runtime.consoleAPICalled") { const text = message.params.args.map((part) => part.value ?? part.description).join(" "); if (/load-failed|rejected by its typed open|Capacity/.test(text)) { failed = true; result.says.push(text.slice(0, 200)); } }
      pending.get(message.id)?.(message.result);
    };
    const send = (method, params = {}) => new Promise((resolve) => { pending.set(++ordinal, resolve); socket.send(JSON.stringify({ id: ordinal, method, params })); });
    const run = async (expression) => (await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }))?.result?.value;
    await send("Page.enable"); await send("Runtime.enable"); await send("Page.navigate", { url: `${origin}/map/` });
    await wait(12000); await run(drop); await wait(6000);
    await send("Emulation.setCPUThrottlingRate", { rate: Number(slowdown) });
    for (let opening = 0; opening < Number(openings); opening++) {
      failed = false; await send("Page.reload"); const start = Date.now(); await wait(1500);
      let quiet = 0, text = "";
      while (Date.now() - start < 90000 && quiet < 4) { await wait(500); text = (await run("document.body.innerText")) ?? ""; quiet = /Saved in this browser/.test(text) && !BUSY.test(text) ? quiet + 1 : 0; if (failed) break; }
      if (failed) result.lost++; else if (quiet < 4) { result.late++; result.says.push(text.slice(-200).replaceAll("\n", " ")); } else { result.opened++; result.times.push(Date.now() - start); }
    }
  } finally { browser.kill(); await wait(1500); rmSync(home, { recursive: true, force: true }); }
  return result;
}
const all = await Promise.all(Array.from({ length: Number(browsers) }, (_, number) => one(number)));
const times = all.flatMap((entry) => entry.times).sort((a, b) => a - b);
console.log(`opened ${all.reduce((n, entry) => n + entry.opened, 0)}, lost ${all.reduce((n, entry) => n + entry.lost, 0)}, late ${all.reduce((n, entry) => n + entry.late, 0)}, median ${times[times.length >> 1]} ms, longest ${times.at(-1)} ms`);
for (const line of new Set(all.flatMap((entry) => entry.says))) console.log(" ", line);
process.exit(0);
