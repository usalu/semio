/** 🪤️ Imports a 1280×960 video into the served remodel playground, runs the reconstruction until the guest traps, then restarts the plugin from the recovery panel. Usage (repo root): node <this file> <out dir> [en|de] [crash seconds] [drawn video frames] */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
const { chromium } = createRequire(`${process.env.HOME}/.rb/pg/package.json`)("@playwright/test");
const [out, language = "en", crashSeconds = "300", drawn = "68"] = process.argv.slice(2);
const app = "http://127.0.0.1:60345/?example=demo", frames = "http://127.0.0.1:60399/";
mkdirSync(out, { recursive: true });
const listing = await (await fetch(frames)).text();
const images = [];
for (const [, href] of listing.matchAll(/href="([^"]+\.png)"/g)) images.push((Buffer.from(await (await fetch(frames + href)).arrayBuffer())).toString("base64"));
const browser = await chromium.launch({ channel: "chrome" });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: language === "de" ? "de-DE" : "en-US" });
await context.addInitScript(() => {
  const click = HTMLInputElement.prototype.click;
  HTMLInputElement.prototype.click = function () {
    if (this.type !== "file" || !window.__semioProbeFile) return click.call(this);
    const transfer = new DataTransfer();
    transfer.items.add(window.__semioProbeFile);
    this.files = transfer.files;
    this.dispatchEvent(new Event("input", { bubbles: true }));
    this.dispatchEvent(new Event("change", { bubbles: true }));
  };
});
const page = await context.newPage(), lines = [];
page.on("console", (message) => lines.push(`${message.type()} ${message.text().slice(0, 600)}`));
page.on("pageerror", (error) => lines.push(`pageerror ${String(error).slice(0, 600)}`));
const started = Date.now(), at = () => Math.round((Date.now() - started) / 1000);
const text = async () => (await page.locator("body").innerText().catch(() => "")).replace(/\s+/g, " ");
const note = async (step) => { await page.screenshot({ path: `${out}/${step}.png` }).catch(() => {}); console.log(`[${at()}s] ${step}: ${(await text()).slice(0, 900)}`); writeFileSync(`${out}/console.txt`, lines.join("\n")); };
await page.goto(app, { waitUntil: "domcontentloaded" });
await page.locator("canvas").first().waitFor({ timeout: 120000 });
await page.waitForTimeout(5000);
await note("1-boot");
const video = await page.evaluate(async ([encoded, count]) => {
  const bitmaps = await Promise.all(encoded.map(async (data) => createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob())));
  const canvas = Object.assign(document.createElement("canvas"), { width: 1280, height: 960 }), painter = canvas.getContext("2d");
  const stream = canvas.captureStream(0), track = stream.getVideoTracks()[0];
  const mimeType = ["video/mp4;codecs=avc1.640028", "video/mp4", "video/webm"].find((type) => MediaRecorder.isTypeSupported(type));
  const recorder = new MediaRecorder(stream, { mimeType, videoBitsPerSecond: 8_000_000 }), chunks = [];
  recorder.ondataavailable = (event) => chunks.push(event.data);
  const stopped = new Promise((resolve) => (recorder.onstop = resolve));
  recorder.start();
  for (let index = 0; index < count; index += 1) {
    painter.drawImage(bitmaps[index % bitmaps.length], 0, 0, 1280, 960);
    track.requestFrame();
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  recorder.stop();
  await stopped;
  const blob = new Blob(chunks, { type: mimeType.split(";")[0] });
  window.__semioProbeFile = new File([blob], `orbit.${mimeType.includes("mp4") ? "mp4" : "webm"}`, { type: blob.type });
  return { size: blob.size, type: mimeType };
}, [images, Number(drawn)]);
console.log(`[${at()}s] video ${JSON.stringify(video)} from ${images.length} images`);
await page.getByText(language === "de" ? /Video importieren/ : /Import video/).first().click();
await page.waitForTimeout(20000);
await note("2-imported");
await page.locator('[id="framework.category.tool"]').first().click({ force: true });
await page.waitForTimeout(1000);
await page.evaluate(() => document.getElementById("framework.panelTab.framework.panel.toolRun")?.click());
await page.waitForTimeout(1000);
await page.keyboard.press("Meta+Enter");
await page.waitForTimeout(5000);
await note("3-running");
const panel = page.locator("[data-plugin-recovery]");
const crashed = await panel.waitFor({ timeout: Number(crashSeconds) * 1000 }).then(() => true, () => false);
console.log(`[${at()}s] recovery panel: ${crashed ? await panel.innerText() : "absent"}`);
await note("4-crash");
if (crashed) {
  await panel.getByRole("button").first().click();
  await page.waitForTimeout(30000);
  await note("5-restarted");
  console.log(`[${at()}s] panel after restart: ${await panel.count()}`);
}
console.log(lines.filter((line) => /actor-trapped|memory allocation|trap|could not|actor-instance-lost|re-establish|^pageerror/i.test(line)).slice(0, 12).join("\n"));
writeFileSync(`${out}/console.txt`, lines.join("\n"));
await browser.close();
