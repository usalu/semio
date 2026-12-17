/** 🧪 Verifies the pinned shell handoff with an actual Chromium download. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";

const directory = process.argv[2];
const build = await Bun.build({ entrypoints: [join(directory, "entry.ts")], target: "browser", format: "iife" });
assert.ok(build.success, build.logs.map(String).join("\n"));
const code = await build.outputs[0].text();
const context = await chromium.launchPersistentContext(join(directory, "chromium-profile"), {
  headless: true,
  executablePath: process.env.DRAW_ORACLE_CHROMIUM,
  acceptDownloads: true,
  downloadsPath: directory,
  args: ["--disk-cache-size=1048576", "--media-cache-size=1048576"],
});
try {
  const page = await context.newPage();
  const faults = [];
  let downloads = 0;
  page.on("pageerror", error => faults.push(error.message));
  page.on("download", () => { downloads += 1; });
  await page.setContent("<!doctype html><title>Draw download</title><body></body>");
  await page.addScriptTag({ content: code });
  const expected = process.env.DRAW_DOWNLOAD_SHA;
  const encoded = await readFile(join(directory, "pdf.b64"), "utf8");
  const [download, delivery] = await Promise.all([
    page.waitForEvent("download", { timeout: 15_000 }),
    page.evaluate(async wire => {
      const { drainSegmentedMediaExport, shellSegmentedDownloadSinkFactory, SEGMENTED_DOWNLOAD_CONTRACT } = globalThis.drawDownloadFixture;
      const encoder = new TextEncoder();
      const chunkBytes = SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes;
      let calls = 0;
      const start = performance.now();
      await drainSegmentedMediaExport("draw-retained.pdf", "application/pdf", "34", "semio-segmented-handle-v1:base64", async operation => {
        if (operation !== 34n) throw new Error("unexpected operation");
        const offset = calls++ * chunkBytes;
        return offset < wire.length ? encoder.encode(wire.slice(offset, offset + chunkBytes)) : undefined;
      }, { sinkFactory: shellSegmentedDownloadSinkFactory });
      return { calls, milliseconds: performance.now() - start };
    }, encoded),
  ]);
  assert.equal(download.suggestedFilename(), "draw-retained.pdf");
  assert.equal(await download.failure(), null);
  const bytes = await readFile(await download.path());
  assert.equal(bytes.byteLength, 3_687_893);
  assert.equal(createHash("sha256").update(bytes).digest("hex"), expected);
  assert.equal(delivery.calls, 1202);

  const events = await page.evaluate(async () => {
    const { drainSegmentedMediaExport, shellSegmentedDownloadSinkFactory } = globalThis.drawDownloadFixture;
    const controller = new AbortController();
    const events = [];
    const chunks = [new TextEncoder().encode("YQ=="), undefined];
    await drainSegmentedMediaExport("cancelled.pdf", "application/pdf", "35", "semio-segmented-handle-v1:base64", async () => chunks.shift(), {
      signal: controller.signal,
      sinkFactory: async (name, type) => {
        const sink = await shellSegmentedDownloadSinkFactory(name, type);
        return {
          write: async chunk => { await sink.write(chunk); events.push("write"); controller.abort(new Error("cancelled-final-page")); },
          close: async () => { events.push("close"); await sink.close(); },
          abort: async reason => { events.push("abort"); await sink.abort(reason); },
        };
      },
    }).catch(error => events.push(error.message));
    return events;
  });
  assert.deepEqual(events, ["write", "abort", "cancelled-final-page"]);
  assert.equal(downloads, 1);
  const timing = await page.evaluate(async wire => {
    const { baselineDrain, drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_CONTRACT } = globalThis.drawDownloadFixture;
    const encoder = new TextEncoder();
    const pages = [];
    for (let offset = 0; offset < wire.length; offset += SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes)
      pages.push(encoder.encode(wire.slice(offset, offset + SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes)));
    const times = { baseline: [], candidate: [] };
    const implementations = { baseline: baselineDrain, candidate: drainSegmentedMediaExport };
    for (let index = 0; index < 12; index += 1) {
      const order = index % 2 === 0 ? ["baseline", "candidate"] : ["candidate", "baseline"];
      for (const current of order) {
        let cursor = 0;
        let length = 0;
        const start = performance.now();
        await implementations[current]("draw-retained.pdf", "application/pdf", "34", "semio-segmented-handle-v1:base64",
          async () => pages[cursor++], { sinkFactory: async () => ({
            write: async chunk => { length += chunk.byteLength; },
            close: async () => {},
            abort: async () => {},
          }) });
        if (length !== 3_687_893 || cursor !== 1202) throw new Error("benchmark did not complete");
        if (index >= 3) times[current].push(performance.now() - start);
      }
    }
    return Object.fromEntries(Object.entries(times).map(([name, values]) => [name, values.sort((a, b) => a - b)[4]]));
  }, encoded);
  assert.deepEqual(faults, []);
  console.log(JSON.stringify({ browser: context.browser()?.version(), bytes: bytes.byteLength, sha256: expected, downloads, delivery, events, timing }));
} finally {
  await context.close();
}
