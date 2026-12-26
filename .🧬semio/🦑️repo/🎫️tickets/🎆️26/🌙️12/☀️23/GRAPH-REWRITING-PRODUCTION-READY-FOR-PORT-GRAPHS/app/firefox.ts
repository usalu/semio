/** 🦊️ Opens the served site in a Firefox copy over WebDriver BiDi and reports what a user sees over time: `bun firefox.ts <Firefox.app> <profile> <url> <screenshot.png> [<seconds>]`. */
import { spawn } from "node:child_process";
import { writeFileSync } from "node:fs";

const [app, profile, url, shot, seconds = "60"] = process.argv.slice(2);
if (!app || !profile || !url || !shot) throw new Error("firefox.ts <Firefox.app> <profile> <url> <screenshot.png> [<seconds>]");
const firefox = spawn(`${app}/Contents/MacOS/firefox`, ["--headless", "--no-remote", "--profile", profile, "--remote-debugging-port", "9333", "--window-size", "1600,1000", "about:blank"], { stdio: "ignore" });
const pause = (milliseconds: number) => new Promise((done) => setTimeout(done, milliseconds));

async function connect(): Promise<WebSocket> {
  for (let attempt = 0; attempt < 60; attempt++) {
    const socket = new WebSocket("ws://127.0.0.1:9333/session");
    if (await new Promise((done) => ((socket.onopen = () => done(true)), (socket.onerror = () => done(false))))) return socket;
    await pause(500);
  }
  throw new Error("Firefox did not open its remote port");
}

const waiting = new Map<number, (value: any) => void>();
const told: string[] = [];
let next = 0;
const socket = await connect();
const send = (method: string, params: object): Promise<any> => new Promise((done) => (waiting.set(++next, done), socket.send(JSON.stringify({ id: next, method, params }))));
socket.onmessage = (event) => {
  const message = JSON.parse(String(event.data));
  if (message.id) waiting.get(message.id)?.(message);
  else if (message.method === "log.entryAdded" && message.params.level !== "info" && message.params.level !== "debug") told.push(`${message.params.level}: ${String(message.params.text).slice(0, 400)}`);
};

try {
  await send("session.new", { capabilities: {} });
  await send("session.subscribe", { events: ["log.entryAdded"] });
  const context = (await send("browsingContext.getTree", {})).result.contexts[0].context;
  const read = async (expression: string) => (await send("script.evaluate", { expression, target: { context }, awaitPromise: true })).result?.result?.value;
  const started = Date.now();
  await send("browsingContext.navigate", { context, url, wait: "none" });
  await read("globalThis.__gaps = []; let last = performance.now(); setInterval(() => { const now = performance.now(); if (now - last > 400) globalThis.__gaps.push(Math.round(now - last)); last = now; }, 50); 0");
  console.log("engine:", await read("navigator.userAgent + ' | Suspending ' + typeof WebAssembly.Suspending + ' | promising ' + typeof WebAssembly.promising + ' | WebGPU ' + ('gpu' in navigator) + ' | WebGL2 ' + !!document.createElement('canvas').getContext('webgl2')"));
  let seen = "";
  while (Date.now() - started < Number(seconds) * 1000) {
    const text = String((await read("document.body ? document.body.innerText.replace(/\\s+/g, ' ').slice(0, 260) : ''")) ?? "");
    if (text !== seen) console.log(((Date.now() - started) / 1000).toFixed(1), (seen = text));
    if (/Finished after/.test(text) || /Finished after/.test(String(await read("document.body?.innerText ?? ''")))) break;
    await pause(500);
  }
  console.log("blocked for (ms):", await read("JSON.stringify(globalThis.__gaps)"));
  console.log("ends with:", String(await read("document.body?.innerText.replace(/\\s+/g, ' ').slice(-700)")));
  const picture = (await send("browsingContext.captureScreenshot", { context })).result?.data;
  if (picture) writeFileSync(shot, Buffer.from(picture, "base64"));
  console.log([...new Set(told)].slice(0, 12).join("\n"));
} finally {
  firefox.kill();
}
