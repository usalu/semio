import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, rmdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { PNG } from "pngjs";

const address = process.argv[2] ?? "http://127.0.0.1:6160/?plugin=raster";
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const temp = await mkdtemp(join(generated, "wgpu-strict-"));
const browser = await chromium.launch({ headless: true, downloadsPath: temp, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1050 }, locale: "en-US" })).newPage();
const faults: string[] = [];
page.on("pageerror", error => faults.push(error.message));
page.on("console", message => { if (message.text().includes("WGPU_ORIGINAL_FAULT")) faults.push(message.text()); });
await page.addInitScript(() => {
  const Native = Worker;
  window.Worker = class extends Native {
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      this.addEventListener("message", event => {
        if (event.data?.kind !== "fault") return;
        const failure = event.data.originalFailure;
        console.error("WGPU_ORIGINAL_FAULT", JSON.stringify({ ...event.data, originalFailure: failure ? { ...failure, bytes: Array.from(failure.bytes ?? []) } : null }));
      });
    }
  };
});
async function snapshot() {
  return page.evaluate(async () => {
    const host = (window as any).semioWgpuIntrospection;
    if (!host) return null;
    const parse = async (method: string, windowId?: string) => JSON.parse(await host[method](windowId));
    const stats = await parse("dumpFrameStats");
    const windows = stats.windowIds as string[];
    return {
      stats,
      windows: await Promise.all(windows.map(async id => ({ id, frame: await parse("dumpFrameStats", id), structure: await parse("dumpStructure", id) }))),
      accessibility: await parse("dumpAccessibility"),
      chrome: await parse("dumpChrome"),
    };
  });
}
async function waitSnapshot(predicate: (value: any) => boolean, message: string, timeout = 120_000) {
  const until = Date.now() + timeout;
  let latest: any = null;
  while (Date.now() < until) {
    if (faults.length) throw Error(faults.join("\n"));
    latest = await snapshot().catch(() => null);
    if (latest && predicate(latest)) return latest;
    await page.waitForTimeout(500);
  }
  throw Error(`${message}: ${JSON.stringify(latest)}`);
}
try {
  const preview = new URL(address);
  await page.routeWebSocket(url => url.host === preview.host && url.pathname === "/" && url.searchParams.has("token"), socket => { void socket.close(); });
  const response = await page.goto(address, { waitUntil: "domcontentloaded", timeout: 30_000 });
  assert(response?.ok(), "WGPU preview HTTP failed");
  await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]", { state: "attached", timeout: 180_000 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "WGPU shell reported a startup error");
  await page.waitForFunction(() => typeof (window as any).semioWgpuIntrospection?.dumpFrameStats === "function", null, { timeout: 120_000 });
  const canvas = page.locator('canvas[aria-label="Semio workspace"]').first();
  await canvas.waitFor({ state: "visible", timeout: 120_000 });
  const current = await waitSnapshot(value => ["raster-composite", "raster-navigator"].every(suffix =>
    value.windows.some((window: any) => window.id.endsWith(suffix) && window.frame.drawCalls > 0 && window.frame.quadCount > 0)),
    "Both Raster windows must have nonempty rendered frames");
  let png: PNG, colors: Set<string>;
  const paintDeadline = Date.now() + 120_000;
  do {
    if (faults.length) throw Error(faults.join("\n"));
    png = PNG.sync.read(await canvas.screenshot());
    colors = new Set<string>();
    for (let i = 0; i < png.data.length; i += 4 * 19) colors.add(png.data.subarray(i, i + 3).toString("hex"));
    if (png.width > 0 && png.height > 0 && colors.size > 8) break;
    await page.waitForTimeout(1000);
  } while (Date.now() < paintDeadline);
  assert(png!.width > 0 && png!.height > 0 && colors!.size > 8, "WGPU canvas paint is empty after 120 seconds");
  console.log("WGPU_INITIAL", JSON.stringify({ canvas: [png.width, png.height], sampledColors: colors.size, windows: current.windows.map((w: any) => ({ id: w.id, frame: w.frame })) }));
  const example = page.getByRole("combobox", { name: "Example", exact: true }).first();
  await example.waitFor({ state: "attached", timeout: 30_000 });
  await example.focus();
  await page.keyboard.press("ArrowDown");
  const emblem = page.getByRole("option", { name: "Emblem Study", exact: true }).first();
  await emblem.waitFor({ state: "attached", timeout: 15_000 });
  await emblem.focus();
  await page.keyboard.press("Enter");
  const selected = (value: any, label: string) => value.accessibility.windows.some((window: any) => window.nodes.some((node: any) => node.role === "combobox" && node.label === "Example" && node.valueText === label));
  await waitSnapshot(value => selected(value, "Emblem Study"), "Example selection was not accepted", 30_000);
  await example.focus();
  await page.keyboard.press("ArrowDown");
  const demo = page.getByRole("option", { name: "Demo", exact: true }).first();
  await demo.waitFor({ state: "attached", timeout: 15_000 });
  await demo.focus();
  await page.keyboard.press("Enter");
  const restored = await waitSnapshot(value => selected(value, "Demo"), "Demo selection was not restored", 30_000);
  assert.deepEqual(faults, [], "WGPU worker faulted");
  console.log("WGPU_EXAMPLE_SWITCH", JSON.stringify({ ok: true, windows: restored.stats.windowIds }));
} catch (error) {
  const state = await snapshot().catch(() => null);
  const screenshot = await page.screenshot().catch(() => null);
  if (screenshot) await writeFile(join(generated, "wgpu-strict-failure.png"), screenshot);
  console.error("WGPU_STRICT_FAILURE", JSON.stringify({ error: String(error), faults, state }));
  throw error;
} finally {
  await browser.close();
  await rm(temp, { recursive: true, force: true });
  await rmdir(generated).catch((error: NodeJS.ErrnoException) => { if (!["ENOENT", "ENOTEMPTY"].includes(error.code ?? "")) throw error; });
}
