/** 🖱️ Pan probe: sweeps the pointer across the overview (the strip follows the pointer) at 4x CPU and reports frame rate; `--css=<file>` injects a stylesheet to isolate a cost, `--pets=off` hides the pets first. Usage: node pan.mjs <desktop|mobile> [label] [--css=file] [--pets=off] */
import { readFileSync } from "node:fs";
import { open, sleep, save, startFrames, stopFrames, readPerf, metrics } from "./lib.mjs";

const [profileName = "desktop", label = "pan"] = process.argv.slice(2);
const arg = (name, fallback) => process.argv.find((a) => a.startsWith(`--${name}=`))?.split("=")[1] ?? fallback;
const session = await open(profileName, { origin: arg("origin", "http://127.0.0.1:6062"), network: false, cpu: Number(arg("cpu", profileName === "desktop" ? 4 : 6)), url: arg("url", "/") });
const { page, cdp } = session;
await session.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(6000);
const skip = page.getByRole("button", { name: /Überspringen/u });
if (await skip.count()) { await skip.first().click().catch(() => {}); await sleep(800); }
if (arg("pets") === "off") { const sw = page.locator("[data-pets-switch] input").first(); if (await sw.count()) { await sw.uncheck({ force: true }).catch(() => {}); await sleep(800); } }
if (arg("power")) await page.evaluate((v) => { document.documentElement.dataset.devicePower = v; }, arg("power"));
if (arg("css")) await page.addStyleTag({ content: readFileSync(arg("css"), "utf8") });
await sleep(1000);
const vp = page.viewportSize();
const strip = () => page.evaluate(() => document.querySelector("[data-layered-strip]")?.style.transform ?? "none");
const before = await strip();
const profiling = process.argv.includes("--profile");
if (profiling) { await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 500 }); await cdp.send("Profiler.start"); }
const k0 = await metrics(cdp);
const m0 = await page.evaluate(() => performance.now());
await startFrames(page);
const sweep = async (x0, x1, y, steps) => { for (let i = 0; i <= steps; i++) { await page.mouse.move(x0 + ((x1 - x0) * i) / steps, y); await sleep(8); } };
for (let r = 0; r < 4; r++) { await sweep(vp.width * 0.1, vp.width * 0.9, vp.height * 0.5, 50); await sweep(vp.width * 0.9, vp.width * 0.1, vp.height * 0.5, 50); }
const frames = await stopFrames(page);
const k1 = await metrics(cdp);
const spent = Object.fromEntries(["ScriptDuration", "LayoutDuration", "RecalcStyleDuration", "TaskDuration", "LayoutCount", "RecalcStyleCount"].map((n) => [n, +(k1[n] - k0[n]).toFixed(3)]));
if (profiling) { const { profile } = await cdp.send("Profiler.stop"); const self = new Map(); const byId = new Map(profile.nodes.map((n) => [n.id, n])); profile.samples.forEach((id, i) => { const n = byId.get(id); const key = `${n.callFrame.functionName || "(anon)"} ${decodeURIComponent(n.callFrame.url.split("/").pop())}:${n.callFrame.lineNumber}`; self.set(key, (self.get(key) ?? 0) + (profile.timeDeltas[i] ?? 0)); }); const kids = new Map(); const parent = new Map(); for (const n of profile.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
  const selfTime = new Map(); profile.samples.forEach((id, i) => selfTime.set(id, (selfTime.get(id) ?? 0) + (profile.timeDeltas[i] ?? 0)));
  const inclusive = new Map(); for (const [id, t] of selfTime) { const seen = new Set(); for (let cur = id; cur !== undefined; cur = parent.get(cur)) { const n = byId.get(cur); const key = `${n.callFrame.functionName || "(anon)"} ${decodeURIComponent(n.callFrame.url.split("/").pop())}:${n.callFrame.lineNumber}`; if (seen.has(key)) continue; seen.add(key); inclusive.set(key, (inclusive.get(key) ?? 0) + t); } }
  const chains = new Map(); for (const n of profile.nodes) if (/^(dispatchSetState|dispatchReducerAction|forceStoreRerender|scheduleUpdateOnFiber)$/.test(n.callFrame.functionName)) { const chain = []; for (let cur = parent.get(n.id); cur !== undefined && chain.length < 6; cur = parent.get(cur)) { const f = byId.get(cur).callFrame; chain.push(`${f.functionName || "(anon)"}@${decodeURIComponent(f.url.split("/").pop())}:${f.lineNumber}`); } const key = n.callFrame.functionName + " <- " + chain.join(" <- "); chains.set(key, (chains.get(key) ?? 0) + 1); }
  spent.setters = [...chains].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([k, v]) => `${v}x ${k}`);
  spent.inclusive = [...inclusive].sort((a, b) => b[1] - a[1]).slice(0, 160).map(([k, v]) => `${(v / 1000).toFixed(0)}ms ${k}`);
  spent.top = [...self].sort((a, b) => b[1] - a[1]).slice(0, 25).map(([k, v]) => `${(v / 1000).toFixed(0)}ms ${k}`); }
const long = (await readPerf(page)).longtasks.filter((l) => l.t >= m0).map((l) => Math.round(l.d));
const result = { label, profile: profileName, css: arg("css"), pets: arg("pets", "default"), frames, spent, longCount: long.length, longMax: Math.max(0, ...long), longSum: long.reduce((a, b) => a + b, 0), stripBefore: before, stripAfter: await strip() };
save(`${label}-pan-${profileName}.json`, result);
console.log(JSON.stringify(result));
await session.browser.close();
