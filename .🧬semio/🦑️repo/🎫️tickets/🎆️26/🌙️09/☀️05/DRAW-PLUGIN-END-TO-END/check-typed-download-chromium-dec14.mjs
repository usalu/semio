/** 🧪 Verifies typed PDF delivery and final-write cancellation in Chromium. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";

const [directory, fixture, expected, encoding] = process.argv.slice(2);
assert.ok(encoding === "identity" || encoding === "base64");
const build = await Bun.build({ entrypoints: [join(directory, "entry.ts")], target: "browser", format: "iife" });
assert.ok(build.success, build.logs.map(String).join("\n"));
const context = await chromium.launchPersistentContext(join(directory, "profile"), {
  headless: true,
  executablePath: process.env.DRAW_ORACLE_CHROMIUM,
  acceptDownloads: true,
  downloadsPath: directory,
  args: ["--disk-cache-size=1048576", "--media-cache-size=1048576"],
});
try {
  const page = await context.newPage();
  const faults = [];
  let downloadCount = 0;
  page.on("pageerror", error => faults.push(error.message));
  page.on("download", () => { downloadCount += 1; });
  await page.setContent("<!doctype html><title>Draw typed download</title><body></body>");
  await page.addScriptTag({ content: await build.outputs[0].text() });

  const origin = { receiver: 7, operation: "18446744073709551615", generation: "9007199254740993", sequence: 9, attempt: 2 };
  const wire = (await readFile(fixture)).toString("base64");
  const [download, delivery] = await Promise.all([
    page.waitForEvent("download", { timeout: 15_000 }),
    page.evaluate(async ({ wire, origin, encoding }) => {
      const { drainTypedDownload, TypedDownloadRetirementOwner, SEGMENTED_DOWNLOAD_CONTRACT, shellSegmentedDownloadSinkFactory } = globalThis.drawDownloadFixture;
      const token = { ...origin, operation: BigInt(origin.operation), generation: BigInt(origin.generation) };
      const bytes = encoding === "base64"
        ? new TextEncoder().encode(wire)
        : Uint8Array.from(atob(wire), character => character.charCodeAt(0));
      const { chunkBytes, maximumBatchChunks } = SEGMENTED_DOWNLOAD_CONTRACT;
      const stride = encoding === "base64" ? chunkBytes - 1 : chunkBytes;
      let offset = 0, pages = 0, reads = 0, drives = 0;
      const started = performance.now();
      await drainTypedDownload("draw-retained.pdf", "application/pdf", encoding, token, {
        async read(actual) {
          if (Object.keys(token).some(key => token[key] !== actual[key])) throw Error("wrong download origin");
          reads += 1;
          if (offset >= bytes.byteLength) return { tag: "complete" };
          const batch = [];
          while (batch.length < maximumBatchChunks && offset < bytes.byteLength) {
            batch.push(bytes.slice(offset, offset + stride));
            offset += stride;
            pages += 1;
          }
          return { tag: "chunks", val: batch };
        },
        async retire() { throw Error("unexpected retirement"); },
        async drive() { drives += 1; },
      }, new TypedDownloadRetirementOwner(), { sinkFactory: shellSegmentedDownloadSinkFactory });
      return { pages, reads, drives, handoffMs: performance.now() - started };
    }, { wire, origin, encoding }),
  ]);
  assert.equal(download.suggestedFilename(), "draw-retained.pdf");
  assert.equal(await download.failure(), null);
  const saved = await readFile(await download.path());
  assert.equal(saved.byteLength, 3_687_893);
  assert.equal(createHash("sha256").update(saved).digest("hex"), expected);
  const expectedPages = encoding === "base64" ? Math.ceil(wire.length / 4095) : 901;
  assert.deepEqual([delivery.pages, delivery.reads, delivery.drives], [expectedPages, Math.ceil(expectedPages / 16) + 1, 1]);

  const [maximum, maximumDelivery] = await Promise.all([
    page.waitForEvent("download", { timeout: 15_000 }),
    page.evaluate(async origin => {
      const { drainTypedDownload, TypedDownloadRetirementOwner, SEGMENTED_DOWNLOAD_CONTRACT, shellSegmentedDownloadSinkFactory } = globalThis.drawDownloadFixture;
      const { chunkBytes, maximumBatchChunks, maximumOutstandingChunks } = SEGMENTED_DOWNLOAD_CONTRACT;
      const token = { ...origin, operation: BigInt(origin.operation) - 2n, generation: BigInt(origin.generation) };
      let pages = 0, reads = 0, drives = 0;
      const started = performance.now();
      await drainTypedDownload("maximum.bin", "application/octet-stream", "identity", token, {
        async read() {
          reads += 1;
          if (pages === maximumOutstandingChunks) return { tag: "complete" };
          return { tag: "chunks", val: Array.from({ length: maximumBatchChunks }, () => {
            const page = new Uint8Array(chunkBytes);
            new DataView(page.buffer).setUint32(0, pages++, false);
            return page;
          }) };
        },
        async retire() { throw Error("unexpected retirement"); },
        async drive() { drives += 1; },
      }, new TypedDownloadRetirementOwner(), { sinkFactory: shellSegmentedDownloadSinkFactory });
      return { pages, reads, drives, handoffMs: performance.now() - started };
    }, origin),
  ]);
  assert.equal(maximum.suggestedFilename(), "maximum.bin");
  assert.equal(await maximum.failure(), null);
  const hash = createHash("sha256");
  let maximumBytes = 0;
  for await (const chunk of createReadStream(await maximum.path())) {
    hash.update(chunk);
    maximumBytes += chunk.byteLength;
  }
  const maximumDigest = hash.digest("hex");
  assert.equal(maximumBytes, 33_554_432);
  assert.equal(maximumDigest, "e1e17feeb050aa0508b6899bb579ef01cb5f780b56fea142368cd38759cb993c");
  assert.deepEqual([maximumDelivery.pages, maximumDelivery.reads, maximumDelivery.drives], [8192, 513, 1]);

  const events = await page.evaluate(async origin => {
    const { drainTypedDownload, TypedDownloadRetirementOwner, shellSegmentedDownloadSinkFactory } = globalThis.drawDownloadFixture;
    const token = { ...origin, operation: BigInt(origin.operation) - 1n, generation: BigInt(origin.generation) };
    const controller = new AbortController();
    const events = [];
    let read = false;
    await drainTypedDownload("cancelled.pdf", "application/pdf", "base64", token, {
      async read() {
        if (read) return { tag: "complete" };
        read = true;
        return { tag: "chunks", val: [new TextEncoder().encode("YQ==")] };
      },
      async retire() { events.push("retire"); },
      async drive() { events.push("drive"); },
    }, new TypedDownloadRetirementOwner(), {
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
  }, origin);
  assert.deepEqual(events, ["drive", "write", "abort", "cancelled-final-page"]);
  assert.equal(downloadCount, 2);
  assert.deepEqual(faults, []);
  const decoder = await page.evaluate(async ({ wire, origin }) => {
    const { baselineDrain, BaselineOwner, drainTypedDownload, TypedDownloadRetirementOwner, SEGMENTED_DOWNLOAD_CONTRACT } = globalThis.drawDownloadFixture;
    if (!baselineDrain) return undefined;
    const { chunkBytes, maximumBatchChunks } = SEGMENTED_DOWNLOAD_CONTRACT;
    const token = { ...origin, operation: BigInt(origin.operation), generation: BigInt(origin.generation) };
    const bytes = new TextEncoder().encode(wire);
    const pages = [];
    for (let offset = 0; offset < bytes.length; offset += chunkBytes - 1) {
      pages.push(bytes.slice(offset, offset + chunkBytes - 1));
    }
    const implementations = [
      [baselineDrain, BaselineOwner],
      [drainTypedDownload, TypedDownloadRetirementOwner],
    ];
    const samples = [[], []];
    for (let iteration = 0; iteration < 12; iteration += 1) {
      for (const index of iteration % 2 === 0 ? [0, 1] : [1, 0]) {
        const [drain, Owner] = implementations[index];
        let offset = 0, size = 0, reads = 0;
        const start = performance.now();
        await drain("draw.pdf", "application/pdf", "base64", token, {
          async read() {
            reads += 1;
            if (offset >= pages.length) return { tag: "complete" };
            const batch = pages.slice(offset, offset + maximumBatchChunks);
            offset += batch.length;
            return { tag: "chunks", val: batch };
          },
          async retire() { throw Error("unexpected retirement"); },
          async drive() {},
        }, new Owner(), {
          sinkFactory: async () => ({ write: async page => { size += page.byteLength; }, close: async () => {}, abort: async () => {} }),
        });
        if (size !== 3_687_893 || reads !== 77) throw Error("incomplete timed drain");
        if (iteration >= 3) samples[index].push(performance.now() - start);
      }
    }
    return { baselineMs: samples[0].sort((a, b) => a - b)[4], stagedMs: samples[1].sort((a, b) => a - b)[4], samples: 9 };
  }, { wire, origin });
  console.log(JSON.stringify({
    browser: context.browser()?.version(), downloads: downloadCount, events, decoder,
    pdf: { encoding, bytes: saved.byteLength, sha256: expected, ...delivery },
    maximum: { bytes: maximumBytes, sha256: maximumDigest, ...maximumDelivery },
  }));
} finally {
  await context.close();
}
