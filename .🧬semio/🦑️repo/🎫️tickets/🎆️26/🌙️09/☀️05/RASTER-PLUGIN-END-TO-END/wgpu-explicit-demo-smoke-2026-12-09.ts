import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Page } from "playwright";
import { PNG } from "pngjs";

const address = process.argv[2];
assert(address, "Pass the current Raster WGPU URL");
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const temp = await mkdtemp(join(generated, "wgpu-smoke-"));
const browser = await chromium.launch({ headless: true, downloadsPath: temp, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
const faults: string[] = [];
let activePage: Page | undefined;

async function setup(): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1050 }, deviceScaleFactor: 1, locale: "en-US" });
  const page = await context.newPage();
  activePage = page;
  page.on("pageerror", error => faults.push(error.message));
  page.on("console", message => { if (message.text().includes("WGPU_SMOKE_FAULT")) faults.push(message.text()); });
  await page.addInitScript(() => {
    const Native = Worker;
    window.Worker = class extends Native {
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        this.addEventListener("message", event => {
          if (event.data?.kind === "fault") console.error("WGPU_SMOKE_FAULT", event.data.code, event.data.detail);
        });
      }
    };
  });
  const preview = new URL(address);
  await page.routeWebSocket(url => url.host === preview.host && url.pathname === "/" && url.searchParams.has("token"), socket => { void socket.close(); });
  const response = await page.goto(address, { waitUntil: "domcontentloaded", timeout: 30_000 });
  assert(response?.ok(), "WGPU preview HTTP failed");
  await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]", { state: "attached", timeout: 180_000 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "WGPU shell reported a startup error");
  await page.waitForFunction(() => typeof (window as any).semioWgpuIntrospection?.dumpAccessibility === "function", null, { timeout: 120_000 });
  await page.locator('canvas[aria-label="Semio workspace"]').first().waitFor({ state: "visible", timeout: 120_000 });
  return page;
}

async function observe(page: Page) {
  return page.evaluate(async () => {
    const host = (window as any).semioWgpuIntrospection;
    const accessibility = JSON.parse(await host.dumpAccessibility());
    const stats = JSON.parse(await host.dumpFrameStats());
    function document(windowId: string) {
      const window = accessibility.windows.find((entry: any) => entry.windowId === windowId);
      if (!window) return null;
      const nodes = window.nodes as any[];
      const start = nodes.findIndex(node => node.key === "framework.scene.paint2d.documentSync");
      if (start < 0) return null;
      const depth = nodes[start].depth;
      let text = "";
      for (let i = start + 1; i < nodes.length && nodes[i].depth > depth; i++) if (nodes[i].role === "paragraph") text += nodes[i].label ?? "";
      try { return JSON.parse(text); } catch { return null; }
    }
    return { accessibility, stats, composite: document("raster-composite"), navigator: document("raster-navigator") };
  });
}

function layer(document: any, id: string): any {
  for (const row of document?.layers ?? []) {
    if (row.id === id) return row;
    const nested = layer({ layers: row.children ?? [] }, id);
    if (nested) return nested;
  }
  return undefined;
}

async function until(page: Page, predicate: (state: any) => boolean, label: string, timeout = 120_000) {
  const deadline = Date.now() + timeout;
  let state: any;
  while (Date.now() < deadline) {
    if (faults.length) throw Error(faults.join("\n"));
    state = await observe(page).catch(() => null);
    if (state && predicate(state)) return state;
    await page.waitForTimeout(500);
  }
  throw Error(`${label}: ${JSON.stringify({ composite: state?.composite, navigator: state?.navigator })}`);
}

async function click(page: Page, role: "button" | "treeitem" | "option", name: string) {
  const item = page.getByRole(role, { name, exact: true }).first();
  await item.waitFor({ state: "visible", timeout: 30_000 });
  await item.click({ timeout: 30_000 });
}

async function openPanel(page: Page, name: string) {
  const button = page.getByRole("button", { name, exact: true }).first();
  await button.waitFor({ state: "visible", timeout: 30_000 });
  if (await button.getAttribute("aria-pressed") !== "true") await button.click();
}

async function pixels(page: Page, box: { x: number; y: number; width: number; height: number }) {
  const clip = { x: Math.round(box.x), y: Math.round(box.y), width: Math.round(box.width), height: Math.round(box.height) };
  const data = await page.screenshot({ clip });
  return { data, png: PNG.sync.read(data) };
}

function changed(a: PNG, b: PNG) {
  assert.equal(a.width, b.width); assert.equal(a.height, b.height);
  let count = 0;
  for (let i = 0; i < a.data.length; i += 4) if (!a.data.subarray(i, i + 4).equals(b.data.subarray(i, i + 4))) count++;
  return count;
}

function colors(png: PNG) {
  const found = new Set<string>();
  for (let i = 0; i < png.data.length; i += 4 * 13) found.add(png.data.subarray(i, i + 3).toString("hex"));
  return found.size;
}

try {
  const page = await setup();
  const initial = await until(page, s => s.composite && s.navigator, "Raster document windows did not initialize", 120000);
  console.log("WGPU_EXPLICIT_INITIAL", JSON.stringify({composite:initial.composite,navigator:initial.navigator,controls:initial.accessibility.windows.flatMap((w:any)=>w.nodes.filter((n:any)=>["combobox","option"].includes(n.role)).map((n:any)=>({window:w.windowId,role:n.role,label:n.label,valueText:n.valueText})))}));
  const language = page.getByRole("combobox", { name: /language|sprache/i }).first();
  if (await language.isVisible().catch(() => false)) {
    await language.click();
    await click(page, "option", "English");
    console.log("WGPU_EXPLICIT_LANGUAGE", "English");
  } else console.log("WGPU_EXPLICIT_LANGUAGE", "no visible language selector");
  const demo = page.getByRole("combobox", {name:"Example",exact:true}).first();
  await demo.waitFor({state:"visible",timeout:120000});
  await demo.click();
  await click(page, "option", "Demo");
  console.log("WGPU_EXPLICIT_DEMO", "selected");
  const baseline = await until(page, s => s.composite?.id === "semio-demo" && s.navigator?.id === "semio-demo" && !!layer(s.composite, "backdrop")?.imageKey && layer(s.composite, "backdrop")?.imageKey === layer(s.navigator, "backdrop")?.imageKey, "Demo did not publish paired Backdrop images");
  const beforeId = layer(baseline.composite, "backdrop").imageKey;
  await openPanel(page, "Artifact");
  await click(page, "treeitem", "Backdrop");
  await click(page, "button", "Brush");
  await openPanel(page, "History");
  const composite = await page.getByRole("application", { name: "Raster canvas", exact: true }).first().boundingBox();
  const navigator = await page.getByRole("application", { name: "Raster navigator", exact: true }).first().boundingBox();
  assert(composite && navigator && composite.width > 100 && navigator.width > 50, "Raster pane bounds are unavailable");
  const beforeComposite = await pixels(page, composite), beforeNavigator = await pixels(page, navigator);
  await writeFile(join(generated, "wgpu-smoke-before-composite.png"), beforeComposite.data);
  await writeFile(join(generated, "wgpu-smoke-before-navigator.png"), beforeNavigator.data);
  assert(colors(beforeComposite.png) > 8 && colors(beforeNavigator.png) > 8, "Raster panes did not visibly paint");
  const y = composite.y + composite.height * 0.5, x = composite.x + composite.width * 0.45;
  await page.mouse.move(x, y); await page.mouse.down();
  await page.mouse.move(x + Math.min(80, composite.width * 0.08), y + 12, { steps: 12 }); await page.mouse.up();
  await page.mouse.move(1, 1);
  const painted = await until(page, s => { const a = layer(s.composite, "backdrop")?.imageKey, b = layer(s.navigator, "backdrop")?.imageKey; return !!a && a === b && a !== beforeId; }, "Stroke did not publish a new image in both panes");
  const afterId = layer(painted.composite, "backdrop").imageKey;
  await page.waitForTimeout(1000);
  const afterComposite = await pixels(page, composite), afterNavigator = await pixels(page, navigator);
  await writeFile(join(generated, "wgpu-smoke-after-composite.png"), afterComposite.data);
  await writeFile(join(generated, "wgpu-smoke-after-navigator.png"), afterNavigator.data);
  assert(changed(beforeComposite.png, afterComposite.png) > 8, "Composite pixels did not change");
  assert(changed(beforeNavigator.png, afterNavigator.png) > 8, "Navigator pixels did not change");
  await click(page, "button", "Undo");
  await until(page, s => layer(s.composite, "backdrop")?.imageKey === beforeId && layer(s.navigator, "backdrop")?.imageKey === beforeId, "Undo did not restore both image IDs");
  await page.waitForTimeout(1000);
  const undoComposite = await pixels(page, composite), undoNavigator = await pixels(page, navigator);
  await writeFile(join(generated, "wgpu-smoke-undo-composite.png"), undoComposite.data);
  await writeFile(join(generated, "wgpu-smoke-undo-navigator.png"), undoNavigator.data);
  assert.equal(changed(beforeComposite.png, undoComposite.png), 0, "Undo did not restore Composite pixels");
  assert.equal(changed(beforeNavigator.png, undoNavigator.png), 0, "Undo did not restore Navigator pixels");
  await click(page, "button", "Redo");
  await until(page, s => layer(s.composite, "backdrop")?.imageKey === afterId && layer(s.navigator, "backdrop")?.imageKey === afterId, "Redo did not restore both image IDs");
  await page.waitForTimeout(1000);
  const redoComposite = await pixels(page, composite), redoNavigator = await pixels(page, navigator);
  await writeFile(join(generated, "wgpu-smoke-redo-composite.png"), redoComposite.data);
  await writeFile(join(generated, "wgpu-smoke-redo-navigator.png"), redoNavigator.data);
  assert.equal(changed(afterComposite.png, redoComposite.png), 0, "Redo did not restore Composite pixels");
  assert.equal(changed(afterNavigator.png, redoNavigator.png), 0, "Redo did not restore Navigator pixels");
  console.log("WGPU_PAINT_HISTORY", JSON.stringify({ beforeId, afterId, compositeChanged: changed(beforeComposite.png, afterComposite.png), navigatorChanged: changed(beforeNavigator.png, afterNavigator.png) }));

  const fresh = await setup();
  const example = fresh.getByRole("combobox", { name: "Example", exact: true }).first();
  await example.waitFor({ state: "visible", timeout: 30_000 });
  await example.click();
  await click(fresh, "option", "Emblem Study");
  const switched = await until(fresh, s => s.composite?.id === "emblem-study" && s.navigator?.id === "emblem-study" && s.accessibility.windows.some((w: any) => w.nodes.some((n: any) => n.role === "combobox" && n.label === "Example" && n.valueText === "Emblem Study")), "Fresh example selection did not reach both panes");
  const freshComposite = await fresh.getByRole("application", { name: "Raster canvas", exact: true }).first().boundingBox();
  const freshNavigator = await fresh.getByRole("application", { name: "Raster navigator", exact: true }).first().boundingBox();
  assert(freshComposite && freshNavigator, "Emblem pane bounds are unavailable");
  assert(colors((await pixels(fresh, freshComposite)).png) > 8 && colors((await pixels(fresh, freshNavigator)).png) > 8, "Emblem panes did not visibly paint");
  assert.deepEqual(faults, []);
  console.log("WGPU_EXAMPLE", JSON.stringify({ composite: switched.composite.id, navigator: switched.navigator.id }));
} catch (error) {
  const screenshot = await activePage?.screenshot().catch(() => undefined);
  if (screenshot) await writeFile(join(generated, "wgpu-smoke-failure.png"), screenshot);
  console.error("WGPU_SMOKE_FAILURE", JSON.stringify({ error: String(error), faults }));
  throw error;
} finally {
  await browser.close();
  await rm(temp, { recursive: true, force: true });
}
