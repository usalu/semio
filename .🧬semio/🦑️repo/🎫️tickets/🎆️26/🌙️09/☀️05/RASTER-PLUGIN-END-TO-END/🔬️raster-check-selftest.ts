/** 🧪️ Proves the shared check helpers against a page of its own; no app and no server. */
import assert from "node:assert/strict";
import { join } from "node:path";
import { readDownload } from "./🔬️raster-check-driver.ts";
import { assertPixels, centred, decode, difference, frameTimes, NotChecked, paintLatency, readClipboardImage, report, runCheck, solid, writeClipboardImage, type Check, type Outcome } from "./🔬️raster-check-harness.ts";
import { chooseFile, expectChange, expectSoon } from "./🔬️raster-check-app.ts";

const ADDRESS = "https://raster-check.test/";
const PAGE = `<!doctype html><meta charset="utf-8"><style>body{margin:0;background:#fff}canvas{position:absolute;left:0;top:0}#focus{position:absolute;left:300px;top:0;width:100px;height:100px}#late{position:absolute;left:500px;top:100px;width:80px;height:80px;background:#808080}</style>
<canvas id="art" width="120" height="80"></canvas><div id="focus" tabindex="0"></div><div id="late"></div><input id="file" type="file" style="position:absolute;top:200px"><a id="save" style="position:absolute;top:240px" download="x.bin">save</a>
<script>
const art = document.getElementById("art").getContext("2d");
art.fillStyle = "#dc2828"; art.fillRect(0, 0, 120, 80); art.fillStyle = "#2878dc"; art.fillRect(20, 20, 80, 40);
window.pasted = null; window.keys = [];
for (const type of ["copy", "cut"]) addEventListener(type, () => keys.push(type));
addEventListener("paste", async (event) => { const item = [...event.clipboardData.items].find((entry) => entry.type === "image/png"); pasted = item ? (await item.getAsFile().arrayBuffer()).byteLength : 0; });
document.getElementById("save").href = URL.createObjectURL(new Blob([new Uint8Array([1, 2, 3])]));
console.error("expected console error"); window.fetched = fetch("/missing");
</script>`;

const open = async (context: Parameters<Check["run"]>[0]) => { const page = await context.open(); await page.goto(context.address); await page.evaluate(async () => { await (globalThis as any).fetched; }); await page.waitForTimeout(100); return page; };
const cases: { check: Check; expected: Outcome }[] = [];
const expecting = (expected: Outcome, name: string, run: Check["run"], extra: Partial<Check> = {}) => cases.push({ expected, check: { name, title: name, run, ...extra } });

expecting("pass", "selftest-pixels", async (context) => {
  const page = await open(context);
  const actual = await decode(await page.locator("#art").screenshot());
  const expected = await centred(120, 80, [await solid(120, 80, [220, 40, 40]), await solid(80, 40, [40, 120, 220])]);
  assertPixels(actual, expected, "canvas against sharp");
  const off = { data: Buffer.from(expected.data), info: expected.info };
  off.data[0] = off.data[0]! - 1;
  assert.throws(() => assertPixels(actual, off, "one level off"), /max 1.*1 pixels differ/);
  assert.equal(difference(actual, await decode(await solid(10, 10, [0, 0, 0]))).sameSize, false);
  context.observed("canvas equals sharp; a single level of difference and a size mismatch are caught");
});

expecting("pass", "selftest-clipboard", async (context) => {
  const page = await open(context);
  const image = await solid(30, 20, [10, 200, 30]);
  await writeClipboardImage(page, image);
  assertPixels(await decode((await readClipboardImage(page))!), await decode(image), "clipboard round trip");
  await page.locator("#focus").focus();
  await page.keyboard.press("ControlOrMeta+v");
  await expectSoon(async () => ((await page.evaluate(() => (globalThis as any).pasted)) ?? 0) > 0, true, "a key press delivers the image in a paste event", 5_000);
  await page.keyboard.press("ControlOrMeta+c");
  await page.keyboard.press("ControlOrMeta+x");
  await expectSoon(() => page.evaluate(() => (globalThis as any).keys), ["copy", "cut"], "copy and cut events", 5_000);
  context.observed("write, read, paste, copy and cut events");
});

expecting("measured", "selftest-timing", async (context) => {
  const page = await open(context);
  const grey = (rgb: readonly number[]) => rgb[0]! > 200 && rgb[1]! < 60;
  const latency = await paintLatency(page, { x: 540, y: 140 }, grey, () => page.evaluate(() => { setTimeout(() => { document.getElementById("late")!.style.background = "#ff006e"; }, 150); }));
  assert(latency !== null && latency >= 140 && latency < 800, `a paint delayed by 150 ms measured ${latency}`);
  context.metric("paint delayed by 150 ms", latency);
  assert.equal(await paintLatency(page, { x: 700, y: 300 }, grey, async () => {}, 1_500), null, "nothing painted must give no number");
  const frames = await frameTimes(page, async () => {
    await page.evaluate(() => new Promise<void>((resolve) => { let n = 0; const busy = () => { const until = performance.now() + 60; while (performance.now() < until); if (++n < 10) requestAnimationFrame(busy); else resolve(); }; requestAnimationFrame(busy); }));
  });
  assert((frames.frameInterval as { median: number }).median >= 45, JSON.stringify(frames));
  assert((frames.longTasks as { samples: number }).samples >= 5, JSON.stringify(frames));
  context.metric("frames of 60 ms work", frames);
}, { measure: true });

expecting("pass", "selftest-files", async (context) => {
  const page = await open(context);
  await chooseFile(page, () => page.locator("#file").click(), { name: "a.png", mimeType: "image/png", buffer: Buffer.from([1, 2]) });
  assert.equal(await page.locator("#file").evaluate((input: HTMLInputElement) => input.files![0]!.size), 2);
  const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#save").click()]);
  assert.deepEqual([...(await readDownload(download))], [1, 2, 3]);
  await assert.rejects(expectChange(async () => 1, 1, "constant", 500), /nothing changed/);
  await assert.rejects(expectSoon(async () => 1, 2, "constant", 500), /saw 1, expected 2/);
  context.observed("file chooser, download and both waits");
});

expecting("not checked", "selftest-observes-nothing", async (context) => { await open(context); });
expecting("not checked", "selftest-not-checked", async () => { throw new NotChecked("cannot observe"); });
expecting("fail", "selftest-fail", async (context) => { await open(context); assert.fail("deliberate"); });
expecting("fail", "selftest-timeout", async (context) => { const page = await open(context); context.observed("x"); await page.waitForTimeout(20_000); }, { timeout: 1_000 });
expecting("not checked", "selftest-unobserved-number", async (context) => { context.metric("m", "not checked"); }, { measure: true });

const output = join(import.meta.dir, "🗑️generated", "selftest");
let broken = 0;
for (const { check, expected } of cases) {
  const result = await runCheck(check, ADDRESS, output, async (context) => {
    await context.route(`${ADDRESS}**`, (route) => route.request().url() === ADDRESS ? route.fulfill({ contentType: "text/html", body: PAGE }) : route.fulfill({ status: 404, body: "" }));
  });
  report(result);
  const diagnosed = !result.observed.length || result.name !== "selftest-pixels" || (result.consoleErrors.some((line) => line.includes("expected console error")) && result.failedRequests.some((line) => line.includes("/missing")));
  const pictured = !["selftest-fail", "selftest-timeout"].includes(result.name) || result.screenshots.length === 1;
  if (result.outcome !== expected || !diagnosed || !pictured) { broken++; console.log(`[SELFTEST BROKEN] ${check.name}: expected ${expected}, diagnosed ${diagnosed}, pictured ${pictured}`); }
}
console.log(`[SELFTEST] ${cases.length - broken}/${cases.length} as expected`);
process.exit(broken ? 1 : 0);
