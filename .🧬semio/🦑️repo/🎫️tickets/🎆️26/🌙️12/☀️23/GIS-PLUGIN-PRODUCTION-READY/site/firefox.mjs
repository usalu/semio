/** 🦊️ Drives an installed Firefox over WebDriver BiDi with a throwaway profile: opens an app of the built site, imports nothing, but selects, pans, runs and undoes a command. Usage: bun firefox.mjs <url> <shots folder> <map|terrain> */
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [url, shots, kind] = process.argv.slice(2);
const profile = mkdtempSync(join(tmpdir(), "gis-firefox-"));
mkdirSync(shots, { recursive: true });
const browser = spawn(process.env.FIREFOX ?? "/Applications/Firefox.app/Contents/MacOS/firefox", ["--headless", "--no-remote", "--profile", profile, "--remote-debugging-port", "0", "--width", "1400", "--height", "900"], { stdio: ["ignore", "ignore", "pipe"] });
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const endpoint = await new Promise((resolve, reject) => {
  let text = "";
  browser.stderr.on("data", (chunk) => { text += chunk; const found = /WebDriver BiDi listening on (ws:\S+)/.exec(text); if (found) resolve(found[1]); });
  setTimeout(() => reject(new Error(`no endpoint: ${text.slice(-400)}`)), 40000);
});
const socket = new WebSocket(`${endpoint}/session`);
await new Promise((resolve, reject) => { socket.onopen = resolve; socket.onerror = reject; });
let next = 0;
const waiting = new Map(), errors = [];
socket.onmessage = ({ data }) => {
  const message = JSON.parse(data);
  if (message.id !== undefined) { const { resolve, reject } = waiting.get(message.id); waiting.delete(message.id); message.type === "error" ? reject(new Error(`${message.error}: ${message.message}`)) : resolve(message.result); }
  else if (message.method === "log.entryAdded" && message.params.level === "error") errors.push(String(message.params.text).slice(0, 300));
};
const send = (method, params) => new Promise((resolve, reject) => { waiting.set(++next, { resolve, reject }); socket.send(JSON.stringify({ id: next, method, params })); });
let failed = 0;
const check = (name, ok, detail = "") => { if (!ok) failed++; console.log(`${ok ? "ok  " : "FAIL"} ${name}${detail ? ` (${detail})` : ""}`); };
try {
  await send("session.new", { capabilities: {} });
  await send("session.subscribe", { events: ["log.entryAdded"] });
  const context = (await send("browsingContext.create", { type: "tab" })).context;
  const evaluate = async (expression) => (await send("script.evaluate", { expression, target: { context }, awaitPromise: true, resultOwnership: "none" })).result?.value;
  const text = () => evaluate("document.body.innerText");
  const until = async (pattern, limit = 60000) => { for (const end = Date.now() + limit; Date.now() < end; await pause(200)) if (pattern.test(await text() ?? "")) return true; return false; };
  const shot = async (name) => writeFileSync(join(shots, `firefox-${kind}-${name}.png`), Buffer.from((await send("browsingContext.captureScreenshot", { context })).data, "base64"));
  const keys = (...actions) => send("input.performActions", { context, actions: [{ type: "key", id: "k", actions: actions.map(([type, value]) => ({ type, value })) }] });
  const chord = (key) => keys(["keyDown", "\uE03D"], ["keyDown", key], ["keyUp", key], ["keyUp", "\uE03D"]);
  const mouse = (actions) => send("input.performActions", { context, actions: [{ type: "pointer", id: "m", parameters: { pointerType: "mouse" }, actions }] });
  await send("browsingContext.setViewport", { context, viewport: { width: 1400, height: 900 } });
  const begun = Date.now();
  await send("browsingContext.navigate", { context, url, wait: "complete" });
  const opened = async () => await evaluate("!!document.querySelector('canvas') && !document.querySelector('[data-editor-cover]') && !document.querySelector('progress')");
  let ready = false;
  for (const end = Date.now() + 90000; Date.now() < end && !ready; await pause(150)) ready = await opened() === true;
  check("opens", ready, `${((Date.now() - begun) / 1000).toFixed(1)} s`);
  await pause(4000);
  await shot("open");
  const [x, y] = (await evaluate("(() => { const r = [...document.querySelectorAll('canvas')].map((c) => c.getBoundingClientRect()).sort((a, b) => b.width * b.height - a.width * a.height)[0]; return `${Math.round(r.x + r.width / 2)},${Math.round(r.y + r.height / 2)}`; })()")).split(",").map(Number);
  await mouse([{ type: "pointerMove", x, y }, { type: "pause", duration: 200 }]);
  await send("input.performActions", { context, actions: [{ type: "wheel", id: "w", actions: [{ type: "scroll", x, y, deltaX: 0, deltaY: -240 }] }] });
  await pause(1500);
  await shot("zoomed");
  await chord("a");
  check("select all", await until(/\d+ [a-z ]*selected/i, 8000), (/\d+ [a-z ]*selected/i.exec(await text() ?? "") ?? [""])[0]);
  await shot("selected");
  if (kind === "map") {
    await keys(["keyDown", "\uE017"], ["keyUp", "\uE017"]);
    await pause(2500);
    check("delete", !/\d+ [a-z ]*selected/i.test(await text()));
    await shot("deleted");
    await chord("z");
    await pause(2500);
    await chord("a");
    check("undo brings it back", await until(/\d+ [a-z ]*selected/i, 8000), (/\d+ [a-z ]*selected/i.exec(await text() ?? "") ?? [""])[0]);
  } else {
    const heights = async () => (await text()).match(/[\d.,]+ m (?:highest|lowest) point/g)?.join();
    const before = await heights();
    await evaluate("[...document.querySelectorAll('button')].find((node) => /Raise Terrain/.test(node.textContent + node.ariaLabel)).click()");
    await pause(800);
    for (let stroke = 0; stroke < 3; stroke++) await mouse([{ type: "pointerMove", x: x - 160, y }, { type: "pointerDown", button: 0 }, { type: "pointerMove", x: x - 60, y: y + 20, duration: 400 }, { type: "pointerUp", button: 0 }]);
    await pause(2500);
    const raised = await heights();
    check("a brush changes the heights", raised !== before, `${before} -> ${raised}`);
    await shot("raised");
    for (let step = 0; step < 3; step++) { await chord("z"); await pause(1200); }
    check("undo takes it back", await heights() === before, await heights());
  }
  await shot("undone");
  check("no page errors", errors.length === 0, errors.slice(0, 4).join(" | "));
} finally {
  socket.close();
  browser.kill();
  await pause(1500);
  rmSync(profile, { recursive: true, force: true });
}
process.exit(failed ? 1 : 0);
