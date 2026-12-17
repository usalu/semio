import { mkdir, writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";

const url = "http://127.0.0.1:6097/";
const receipt = async () => (await (await fetch(url + "🔌️plugin-modules/🏗️fem/🧾️receipt.json")).json()).wasmSha256;
const expected = process.argv[2];
if (!/^[\da-f]{64}$/.test(expected ?? "") || await receipt() !== expected) throw Error("Unexpected component digest");
const runName = process.argv[3] ?? "playback-hop-1216";
if (!/^[\w-]+$/.test(runName)) throw Error("Run name must be within generated ticket output");
const out = "../🗑️generated/" + runName;
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ headless: true });
try {
  const x = new Ctx({ ...APPS["2d"], url }, browser, { out, shots: out + "/shots" });
  await x.init();
  await x.boot(180000);
  await x.panel("Results", true);
  const selector = '[id$="-play-results.transport.play"]';
  const play = x.page.locator(selector).first();
  const speed = x.page.getByRole("slider", { name: "Speed", exact: true }).first();
  await play.waitFor();
  await speed.waitFor();
  await x.page.evaluate(() => {
    window.playbackTiming = [];
    for (const kind of ["pointerup", "keydown"]) document.addEventListener(kind, (event) => {
      const control = event.target?.closest?.('[id*="-play-results"]');
      if (!control) return;
      window.playbackTiming.push({ kind, at: performance.now(), id: control.id, key: event.key });
    }, true);
    new MutationObserver((changes) => {
      if (!changes.some(({ target }) => target.matches?.('[id$="-play-results.transport.play"]'))) return;
      const button = document.querySelector('[id$="-play-results.transport.play"]');
      window.playbackTiming.push({ kind: "pressed", at: performance.now(), value: button?.getAttribute("aria-pressed") });
    }).observe(document.body, { attributes: true, subtree: true, attributeFilter: ["aria-pressed"] });
  });
  const spans = () => x.page.evaluate(() => ({
    events: window.playbackTiming,
    hops: performance.getEntriesByType("measure").filter(({ name }) => name.startsWith("semio.hop.")).map(({ name, startTime, duration, detail }) => ({ name, startTime, duration, detail })),
  }));
  const time = () => x.page.evaluate(() => performance.now());
  const captures = [];
  for (const [label, act] of [["play", () => play.click()], ["pause", () => play.click()], ["speed", () => speed.press("ArrowRight")], ["play-warm", () => play.click()]]) {
    const start = await time();
    await act();
    if (label !== "speed") await x.page.waitForFunction(([selector, pressed]) => document.querySelector(selector)?.getAttribute("aria-pressed") === pressed, [selector, label === "pause" ? "false" : "true"], { timeout: 12000 });
    else await x.page.waitForTimeout(1000);
    const observed = await time();
    const captured = await spans();
    const events = captured.events.filter(({ at }) => at >= start);
    const hops = captured.hops.filter(({ startTime, duration }) => startTime + duration >= start);
    captures.push({ label, start, observed, events, hops });
    const input = events.find(({ kind }) => kind !== "pressed")?.at ?? start;
    const commands = hops.filter(({ name, detail }) => name === "semio.hop.invoke" && detail?.actionId?.includes("Animation")).slice(0, 3);
    const guests = hops.filter(({ name }) => name === "semio.hop.worker.guest").sort((a, b) => b.duration - a.duration).slice(0, 3);
    console.log(JSON.stringify({ label, pressedMs: events.find(({ kind }) => kind === "pressed")?.at - input, commands: commands.map(({ detail, startTime, duration }) => [detail.actionId, startTime - input, duration]), guests: guests.map(({ startTime, duration, detail }) => [startTime - input, duration, detail]) }));
  }
  const actual = await receipt();
  await writeFile(out + "/spans.json", JSON.stringify({ digest: expected, actual, captures }, null, 2));
  if (actual !== expected) throw Error("Component digest changed while probing");
} finally {
  await browser.close();
}
