import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { BrowserContext } from "playwright";
import { readLargeBrepCarrier } from "./🧪️large-brep-carrier.ts";

const channel = process.argv[2] ?? "chrome";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import("playwright");
const directory = fileURLToPath(new URL(".", import.meta.url));
const entry = join(directory, "🧪️retained-range-file-fixture.ts");
const bundle = await Bun.build({ entrypoints: [entry], target: "browser", write: false, define: { "import.meta.vitest": "undefined" } });
assert.ok(bundle.success, JSON.stringify(bundle.logs));
const bytes = await bundle.outputs[0]!.arrayBuffer();
const boundaries = JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️carrier-boundaries.json", "utf8"));
const payload = await readFile(boundaries.packPath), id = Buffer.from("Panel", "utf8"), header = Buffer.alloc(13);
header.write("SBRP");
header.set([1, 2, 2], 4);
header.writeUInt16LE(id.length, 7);
header.writeUInt32LE(payload.length, 9);
const carrier = process.env.SEMIO_LARGE_BREP_SOURCE === "1"
  ? (await readLargeBrepCarrier()).carrier : Buffer.concat([header, id, payload]);
const offset = 786_432 - Math.floor(carrier.length / 2);
const container = Buffer.alloc(801_336, 17);
carrier.copy(container, offset);
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    switch (new URL(request.url).pathname) {
      case "/fixture.js": return new Response(bytes, { headers: { "content-type": "application/javascript" } });
      case "/glb": return new Response(container, { headers: { "source-offset": String(offset), "source-length": String(carrier.length) } });
      default: return new Response('<button disabled>Export original</button><progress aria-label="Export progress"></progress><script src="/fixture.js" type="module"></script>', { headers: { "content-type": "text/html;charset=utf-8" } });
    }
  },
});
const scratch = await mkdtemp(join(directory, "🗑️generated", "rf-"));
let context: BrowserContext | undefined;
try {
  const browser = channel === "webkit" ? webkit : chromium;
  context = await browser.launchPersistentContext(scratch, { channel: channel === "webkit" ? undefined : channel, headless: true, acceptDownloads: true, downloadsPath: scratch });
  const page = context.pages()[0] ?? await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(server.url.toString());
  const button = page.getByRole("button", { name: "Export original" });
  const [download] = await Promise.all([page.waitForEvent("download"), button.click()]);
  assert.equal(download.suggestedFilename(), "exact.sbrep");
  const file = join(scratch, "received");
  await download.saveAs(file);
  assert.deepEqual(await readFile(file), carrier);
  await page.waitForFunction(() => Number(document.querySelector("button")?.dataset.workerReads) >= 3);
  assert.equal(await page.getByRole("progressbar", { name: "Export progress" }).evaluate((node: HTMLProgressElement) => node.value), carrier.length);
  assert.deepEqual(errors, []);
  console.log(`${channel} downloaded ${carrier.length} exact BRep bytes read by a separate real IndexedDB worker.`);
} finally {
  await context?.close();
  server.stop();
  await rm(scratch, { recursive: true, force: true });
}
