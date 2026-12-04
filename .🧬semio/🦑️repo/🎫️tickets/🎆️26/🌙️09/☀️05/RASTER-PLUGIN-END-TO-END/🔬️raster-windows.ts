import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, rmdir } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Page } from "playwright";
import sharp from "sharp";
import { dismissIntroduction, seatLocale, windowIds } from "@semio-tech/framework-os-dev/testing/program-matrix";

const url = process.argv[2] ?? "http://127.0.0.1:6060/?plugin=raster";
const surfaces = '[data-view-mode][data-surface-id][data-layers-json][data-assets-json]';
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const temp = await mkdtemp(join(generated, "raster-windows-"));
process.env.TMPDIR = temp;
process.env.TMP = temp;
process.env.TEMP = temp;

async function witness(page: Page) {
  const rendered = await page.locator(surfaces).evaluateAll(elements => elements.map(surface => {
    const layers = JSON.parse(surface.getAttribute("data-layers-json") ?? "[]") as { name: string; imageKey?: string }[];
    const assets = JSON.parse(surface.getAttribute("data-assets-json") ?? "{}") as Record<string, unknown>;
    return {
      mode: surface.getAttribute("data-view-mode"), id: surface.getAttribute("data-surface-id"),
      layers: layers.map(layer => ({ name: layer.name, imageKey: layer.imageKey })),
      assets,
      canvases: Array.from(surface.querySelectorAll("canvas")).map(canvas => {
        const box = canvas.getBoundingClientRect();
        return { width: canvas.width, height: canvas.height, visible: box.width > 0 && box.height > 0 };
      }),
      alerts: Array.from(surface.querySelectorAll('[role="alert"]')).map(alert => alert.textContent?.trim()),
    };
  }));
  return { locale: await page.locator("html").getAttribute("lang"), windows: await windowIds(page), rendered };
}


const browser = await chromium.launch({ headless: true, downloadsPath: temp, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1050 }, locale: "en-US" })).newPage();
try {
  const preview = new URL(url);
  await page.routeWebSocket(address => address.host === preview.host && address.pathname === "/" && address.searchParams.has("token"), socket => { void socket.close(); });
  const errors: string[] = [], warnings: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
    if (message.type() !== "error" && message.type() !== "warning") return;
    if (!/validation|webgpu|raster|example|dispatch|texture/i.test(message.text())) return;
    const target = message.type() === "error" ? errors : warnings;
    if (target.length < 35 && !target.includes(message.text().slice(0, 350))) target.push(message.text().slice(0, 350));
  });
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 30_000 });
  assert(response?.ok(), "Raster preview did not return a successful response");
  console.log("[DEBUG] Raster windows preview HTTP ready");
  await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]", { timeout: 120_000, state: "attached" });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
  console.log("[DEBUG] Raster windows shell ready");
  await dismissIntroduction(page);
  const locale = await seatLocale(page, "en");
  console.log("[DEBUG] Raster windows locale", locale);
  const trigger = page.getByRole("combobox", { name: "Example", exact: true });
  await trigger.waitFor({ state: "visible", timeout: 20_000 });
  for (const mode of ["composite", "navigator"]) {
    await page.locator(`${surfaces}[data-view-mode="${mode}"] canvas`).first().waitFor({ state: "visible", timeout: 35_000 });
    console.log("[DEBUG] Raster canvas visible", mode);
  }
  const checkWindows = async (label: string) => {
    const expected = label === "Demo" ? ["Backdrop", "Brighten"] : ["Emblem"];
    await page.waitForFunction(({ selector, expected }) => ["composite", "navigator"].every(mode => {
      const surface = document.querySelector(`${selector}[data-view-mode="${mode}"]`);
      const layers = JSON.parse(surface?.getAttribute("data-layers-json") ?? "[]") as { name: string }[];
      return surface && layers.length === expected.length && expected.every((name, index) => layers[index]?.name === name)
        && Object.keys(JSON.parse(surface.getAttribute("data-assets-json") ?? "{}")).length > 0;
    }), { selector: surfaces, expected }, { timeout: 35_000 });
    const state = await witness(page);
    for (const mode of ["composite", "navigator"]) {
      const surface = state.rendered.find(item => item.mode === mode);
      assert(surface, `Missing ${mode} surface`);
      assert(surface.layers.length > 0, `${mode} has no layers`);
      assert(Object.keys(surface.assets).length > 0, `${mode} has no image assets`);
      assert(surface.canvases.some(canvas => canvas.visible && canvas.width > 0 && canvas.height > 0), `${mode} has no visible nonempty canvas`);
      assert.deepEqual(surface.alerts, [], `${mode} reported a rendering alert`);
      const canvas = page.locator(`${surfaces}[data-view-mode="${mode}"] canvas`).first();
      const until = Date.now() + 30_000;
      let colors = 0;
      while (Date.now() < until && colors < 2) {
        const pixels = await sharp(await canvas.screenshot({ animations: "disabled" })).removeAlpha().raw().toBuffer();
        const first = pixels.subarray(0, 3);
        colors = 1;
        for (let i = 3; i < pixels.length; i += 3) {
          if (pixels[i] !== first[0] || pixels[i + 1] !== first[1] || pixels[i + 2] !== first[2]) { colors = 2; break; }
        }
        if (colors < 2) await page.waitForTimeout(250);
      }
      assert(colors >= 2, `${mode} canvas has no visible pixel variation`);
    }
    return state;
  };
  const initial = { label: (await trigger.textContent())?.trim(), ...await checkWindows("Demo") };
  assert.equal(initial.label, "Demo");
  console.log("[DEBUG] Raster initial declared windows", JSON.stringify({ locale, initial }));
  await trigger.press("ArrowDown");
  await page.getByRole("listbox").waitFor({ state: "visible", timeout: 10_000 });
  const options = await page.getByRole("listbox").getByRole("option").allTextContents();
  await page.keyboard.press("Escape");
  console.log("[DEBUG] Raster example catalogue", JSON.stringify(options));
  assert(options.some(option => option.trim() === "Emblem Study"), "Second example is missing");
  for (const label of ["Emblem Study", "Demo"]) {
    const choice = label.trim();
    await trigger.press("ArrowDown");
    await page.getByRole("listbox").getByRole("option", { name: choice, exact: true }).click();
    assert.equal((await trigger.textContent())?.trim(), choice);
    console.log("[DEBUG] Raster example selection", JSON.stringify({ choice, ...await checkWindows(choice) }));
  }
  const hops = await page.evaluate(() => performance.getEntriesByName("semio.hop.invoke").flatMap(entry => {
    const detail = (entry as PerformanceMeasure).detail;
    return detail?.actionId === "setActiveExample" ? [{ duration: entry.duration, ...detail }] : [];
  }));
  assert.deepEqual(errors, [], "Raster window browser reported fatal errors");
  console.log("[DEBUG] Raster window browser observations", JSON.stringify({ hops, warnings }));
} catch (error) {
  const snapshot = await witness(page).catch(() => null);
  const status = await page.getByRole("status").allTextContents().catch(() => []);
  console.error("[DEBUG] Raster window probe stopped", JSON.stringify({ snapshot, status: status.map(text => text.trim().slice(0, 200)) }));
  throw error;
} finally {
  try { await browser.close(); }
  finally {
    await rm(temp, { recursive: true, force: true });
    await rmdir(generated).catch((error: NodeJS.ErrnoException) => {
      if (!["ENOENT", "ENOTEMPTY"].includes(error.code ?? "")) throw error;
    });
  }
}
