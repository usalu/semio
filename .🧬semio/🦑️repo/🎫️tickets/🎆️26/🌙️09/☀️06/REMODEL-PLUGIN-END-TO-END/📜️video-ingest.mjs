/** 🎞️ Records the repository's synthetic photo sequence as M4V and exercises package import. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, output, photoFolder, mode] = process.argv.slice(2);
if (!origin || !output || !photoFolder) throw Error("Usage: video-ingest.mjs <origin> <ticket output folder> <synthetic photo folder>");
const out = resolve(output);
const generated = join(ticket, "🗑️generated");
const outputName = relative(generated, out);
if (!outputName || outputName.startsWith("..") || resolve(generated, outputName) !== out) throw Error("Choose an output folder under ticket generated files");
await mkdir(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = await import("@playwright/test");
const browser = await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const report = { steps: [], errors: [] };
try {
  const seed = await browser.newPage();
  const photos = await Promise.all(Array.from({ length: 24 }, async (_, index) =>
    `data:image/jpeg;base64,${(await readFile(join(photoFolder, `photo-${String(index).padStart(2, "0")}.jpg`))).toString("base64")}`));
  const recorded = await seed.evaluate(async ({ photos, rate }) => {
    const mimeType = ["video/mp4;codecs=avc1.42001E", "video/mp4;codecs=avc1"].find(type => MediaRecorder.isTypeSupported(type));
    if (!mimeType) throw Error("Chromium has no AVC MP4 recorder");
    const canvas = document.createElement("canvas");
    canvas.width = 640;
    canvas.height = 480;
    const context = canvas.getContext("2d");
    const stream = canvas.captureStream(rate);
    const recorder = new MediaRecorder(stream, { mimeType, videoBitsPerSecond: 2_000_000 });
    const data = [];
    recorder.ondataavailable = event => data.push(event.data);
    const finished = new Promise((resolve, reject) => {
      recorder.onstop = resolve;
      recorder.onerror = event => reject(event.error);
    });
    recorder.start();
    for (const url of photos) {
      const image = new Image();
      image.src = url;
      await image.decode();
      for (let frame = 0; frame < rate / 4; frame++) {
        context.drawImage(image, 0, 0, canvas.width, canvas.height);
        await new Promise(resolve => setTimeout(resolve, 1080 / rate));
      }
    }
    recorder.stop();
    await finished;
    stream.getTracks().forEach(track => track.stop());
    const bytes = new Uint8Array(await new Blob(data, { type: mimeType }).arrayBuffer());
    return { mimeType, bytes: Array.from(bytes) };
  }, { photos, rate: mode === "--orbit" || mode === "--orbit-solve" ? 24 : 4 });
  const video = join(out, "synthetic-capture.m4v");
  assert.ok(recorded.bytes.length > 10_000);
  await writeFile(video, Uint8Array.from(recorded.bytes));
  await seed.close();
  report.steps.push(`Recorded ${recorded.bytes.length} bytes of ${recorded.mimeType}`);

  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
  page.on("pageerror", error => report.errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") report.errors.push(message.text()); });
  await page.goto(origin);
  await page.locator("[data-semio-sample-offer]").getByRole("button", { name: "Close", exact: true }).click({ timeout: 60_000 });
  const button = page.locator('[id$="remodeling-model.import-video"]').first();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), button.click()]);
  const accept = (await chooser.element().getAttribute("accept"))?.split(",").map(value => value.trim());
  report.accept = accept;
  if (mode !== "--probe-container") assert.ok(accept?.some(value => value === ".m4v" || value === "video/*" || value === "video/x-m4v"), String(accept));
  await chooser.setFiles(video);
  const cards = page.getByRole("region", { name: "All photos" }).getByRole("list").getByRole("button");
  await expect(cards.first()).toBeVisible({ timeout: 120_000 });
  const create = page.getByRole("button", { name: "Create model", exact: true });
  await expect(create).toBeVisible({ timeout: 120_000 });
  await expect.poll(() => cards.count(), { timeout: 120_000 }).toBeGreaterThanOrEqual(mode === "--orbit-solve" ? 12 : 3);
  const frameCount = await cards.count();
  await cards.first().click();
  await expect(page.getByRole("button", { name: "All photos", exact: true })).toBeVisible();
  assert.deepEqual(report.errors, []);
  report.steps.push(`Imported M4V and selected a sampled frame from ${frameCount} visible cards`);
  if (mode === "--orbit-solve") {
    await expect(page.locator("[data-semio-import-band]")).toHaveCount(0, { timeout: 120_000 });
    const selected = page.locator('[id*="/remodeling-run.preset."]').filter({ hasText: "✓", visible: true }).first();
    report.preset = await selected.innerText();
    const started = performance.now();
    await create.click();
    const result = page.getByText(/Your model is ready|The result is poor|No model could be created/).filter({ visible: true }).first();
    await expect(result).toBeVisible({ timeout: 600_000 });
    report.result = await result.innerText();
    report.reconstructionSeconds = Number(((performance.now() - started) / 1000).toFixed(2));
    await expect(page.locator('[data-instances-json*="remodeling-result"]').first()).toBeVisible({ timeout: 30_000 });
    assert.doesNotMatch(report.result, /No model could be created/);
    assert.deepEqual(report.errors, []);
    report.steps.push("Reconstructed the sampled video frames and rendered the result");
  }
  console.log(report.steps.join("\n"));
} catch (error) {
  report.failure = error.message;
  const [page] = browser.contexts().flatMap(context => context.pages()).slice(-1);
  await page?.screenshot({ path: join(out, "failure.png") }).catch(() => {});
  throw error;
} finally {
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
}
