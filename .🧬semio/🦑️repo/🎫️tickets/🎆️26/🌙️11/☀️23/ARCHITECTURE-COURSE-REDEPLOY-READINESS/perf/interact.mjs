/** 🕹️ Interaction probe: pans the overview, opens a quiz and answers it, then measures frame rate, long tasks and event latency. Usage: node interact.mjs <mobile|desktop> <label> [--pets=default|off] [--reduced] [--cpu=N] */
import { open, sleep, save, startFrames, stopFrames, readPerf, metrics, gc } from "./lib.mjs";

const [profileName = "desktop", label = "run"] = process.argv.slice(2);
const arg = (name, fallback) => process.argv.find((a) => a.startsWith(`--${name}=`))?.split("=")[1] ?? fallback;
const pets = arg("pets", "default");
const reduced = process.argv.includes("--reduced");
const cpu = Number(arg("cpu", profileName === "desktop" ? 4 : 6));
const session = await open(profileName, { network: false, cpu, reducedMotion: reduced ? "reduce" : "no-preference" });
const { page, cdp } = session;
page.on("crash", () => console.log("PAGE CRASH"));
page.on("pageerror", (e) => console.log("pageerror", String(e).slice(0, 200)));
session.browser.on("disconnected", () => console.log("BROWSER DISCONNECTED"));
await session.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(6000);
const out = { label, profile: profileName, cpu, pets, reduced };
await page.keyboard.press("Escape").catch(() => {});
const skip = page.getByRole("button", { name: /Überspringen/u });
if (await skip.count()) { await skip.first().click().catch(() => {}); await sleep(800); }
if (pets === "off") { const sw = page.locator("[data-pets-switch] input").first(); if (await sw.count()) { await sw.uncheck({ force: true }).catch(() => {}); await sleep(800); } }
const petsLayer = await page.evaluate(() => ({ stage: !!document.querySelector("[data-pet-layer],[data-pets-layer],[data-pet-stage]"), canvases: document.querySelectorAll("canvas").length, running: document.getAnimations().length }));
out.petsLayer = petsLayer;
const box = await page.evaluate(() => { const r = document.querySelector("[data-layered-overview]").getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height }; });
out.idle = await (async () => { await startFrames(page); await sleep(3000); return stopFrames(page); })();
out.idleMetrics = await metrics(cdp);
const cx = box.x + box.w / 2, cy = box.y + box.h / 2;
const pan = async (dx, dy, steps = 60) => {
  await page.mouse.move(cx, cy);
  await page.mouse.down();
  for (let i = 1; i <= steps; i++) { await page.mouse.move(cx + (dx * i) / steps, cy + (dy * i) / steps); await sleep(12); }
  await page.mouse.up();
};
const m0 = await page.evaluate(() => performance.now());
await startFrames(page);
const scrollBefore = await page.evaluate(() => document.querySelector("[data-layered-overview]").scrollLeft + "," + document.querySelector("[data-layered-overview]").scrollTop);
for (let i = 0; i < 4; i++) { await pan(-box.w * 0.6, -box.h * 0.2); await sleep(200); await pan(box.w * 0.6, box.h * 0.2); await sleep(200); }
out.pan = await stopFrames(page);
out.panLong = (await readPerf(page)).longtasks.filter((l) => l.t >= m0).map((l) => Math.round(l.d));
const m1 = await page.evaluate(() => performance.now());
await startFrames(page);
for (let i = 0; i < 20; i++) { await page.mouse.wheel(0, 120); await sleep(30); }
for (let i = 0; i < 20; i++) { await page.mouse.wheel(0, -120); await sleep(30); }
out.wheel = await stopFrames(page);
out.wheelLong = (await readPerf(page)).longtasks.filter((l) => l.t >= m1).map((l) => Math.round(l.d));
out.panMoved = { before: scrollBefore, after: await page.evaluate(() => document.querySelector("[data-layered-overview]").scrollLeft + "," + document.querySelector("[data-layered-overview]").scrollTop) };
const m2 = await page.evaluate(() => performance.now());
await startFrames(page);
const t0 = Date.now();
await page.evaluate(() => { location.hash = "energy"; });
await sleep(2500);
const start = page.getByRole("button", { name: /Starten/u }).first();
await start.click({ timeout: 15000 }).catch((e) => { out.startError = String(e).slice(0, 150); });
for (const name of [/Weiter/u, /Anmelden/u]) { await page.getByRole("dialog").getByRole("button", { name }).click({ timeout: 6000 }).catch(() => {}); await sleep(1200); }
await page.waitForSelector("main select.course-select", { timeout: 20000 }).catch(async (e) => { out.runError = String(e).slice(0, 120); await page.screenshot({ path: decodeURIComponent(new URL("../🗑️generated/perf2/run-error.png", import.meta.url).pathname) }); });
await sleep(1500);
out.open = await stopFrames(page);
out.openWallMs = Date.now() - t0;
out.openHash = await page.evaluate(() => location.hash);
const answers = [];
for (let i = 0; i < 6; i++) {
  const select = page.locator("main select.course-select").nth(i);
  const steps = [/Jetzt schon anzeigen|Show now/u, /Nächste Aufgabe|Next task/u, /Vorherige Aufgabe|Previous task/u];
  const act = async () => ((await select.count()) ? select.selectOption({ index: 1 + (i % 2) }, { timeout: 8000 }) : page.getByRole("button", { name: steps[i % steps.length] }).first().click({ timeout: 8000 }));
  const a0 = Date.now();
  await startFrames(page);
  await act().catch(() => {});
  await sleep(700);
  const f = await stopFrames(page);
  answers.push({ ms: Date.now() - a0, worst: Math.round(f.worst), fps: f.fps });
}
out.answers = answers;
const perf = await readPerf(page);
out.longtasksAfterIdle = perf.longtasks.filter((l) => l.t >= m0).map((l) => Math.round(l.d));
out.maxLongTaskInteraction = Math.max(0, ...perf.longtasks.filter((l) => l.t >= m0).map((l) => l.d));
out.events = perf.events.filter((e) => e.t >= m0).sort((a, b) => b.d - a.d).slice(0, 8);
out.cls = perf.cls;
await gc(cdp);
const m = await metrics(cdp);
out.heapMB = +(m.JSHeapUsedSize / 1048576).toFixed(1);
out.nodes = m.Nodes;
save(`${label}-interact-${profileName}${pets === "off" ? "-nopets" : ""}${reduced ? "-reduced" : ""}.json`, out);
console.log(JSON.stringify(out, null, 1));
await session.browser.close();
