import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { verifyWorkpiece } from "./pages-editor-acceptance.ts";

const directory = await realpath(process.argv[2]!);
const viewport = { width: Number(process.argv[3] ?? 1600), height: Number(process.argv[4] ?? 1000) };
ensureRepositoryBrowserPathV1(process.cwd(), process.env);
const { chromium } = await import("playwright");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
    const path = new URL(request.url).pathname;
    const candidate = resolve(directory, "." + decodeURIComponent(path === "/" ? "/index.html" : path));
    const file = await realpath(candidate).catch(() => undefined);
    return file?.startsWith(directory + sep) ? new Response(Bun.file(file)) : new Response(null, { status: 404 });
  },
});
try {
  const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  try {
    const page = await browser.newPage({ locale: "en-US", viewport, deviceScaleFactor: 1 });
    await page.goto(server.url.href, { waitUntil: "domcontentloaded" });
    await page.locator("html[data-semio-os-ready=process3d]").waitFor({ timeout: 60_000 });
    const workpiece = await verifyWorkpiece(page, "process-workpiece");
    const canvas = workpiece.locator("canvas").first();
    const bounds = await canvas.boundingBox();
    assert.ok(bounds && bounds.width > 0 && bounds.height > 0);
    const center = { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 };
    const clip = { x: Math.floor(center.x - 180), y: Math.floor(center.y - 180), width: 360, height: 360 };
    const frame = async () => {
      await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
      return (await page.screenshot({ clip, animations: "disabled" })).toString("base64");
    };
    await page.mouse.move(center.x, center.y);
    const before = await frame();
    const toolbar = (name: string) => page.getByRole("tab", { name, exact: true })
      .or(page.getByRole("button", { name, exact: true })).filter({ visible: true }).first();
    const catalogue = toolbar("Catalogue");
    if (!(await catalogue.isVisible())) await toolbar("Artifact").click();
    const saw = page.getByRole("treeitem", { name: "Generic Saw — Cut", exact: true });
    if (!(await saw.isVisible())) await catalogue.click();
    await saw.hover();
    await saw.getByRole("button", { name: "Place capability", exact: true }).click();
    await page.getByText("Generic Saw · Cut", { exact: false }).first().waitFor();
    await page.mouse.move(center.x, center.y);
    const ghost = page.locator('[data-window-instance-id="process-workpiece"][data-engagement-preview-json]');
    await ghost.waitFor();
    const preview = await frame();
    await canvas.focus();
    await page.keyboard.press("Escape");
    await saw.waitFor({ state: "hidden" });
    if (await ghost.count()) {
      await canvas.focus();
      await page.keyboard.press("Escape");
    }
    await ghost.waitFor({ state: "detached" });
    const after = await frame();
    const stats = await page.evaluate(async images => {
      const decode = async (data: string) => {
        const image = await createImageBitmap(new Blob([Uint8Array.from(atob(data), char => char.charCodeAt(0))], { type: "image/png" }));
        const surface = new OffscreenCanvas(image.width, image.height).getContext("2d")!;
        surface.drawImage(image, 0, 0);
        const bitmap = surface.getImageData(0, 0, image.width, image.height);
        image.close();
        return bitmap;
      };
      const [baseline, active, reset] = await Promise.all(images.map(decode));
      const distance = (a: ImageData, b: ImageData, i: number) => Math.max(
        Math.abs(a.data[i]! - b.data[i]!), Math.abs(a.data[i+1]! - b.data[i+1]!), Math.abs(a.data[i+2]! - b.data[i+2]!));
      const pixels = { baselineToActive: 0, activeToReset: 0, baselineToReset: 0, transient: 0 };
      const paint = new Map<string, number>();
      for (let i = 0; i < active.data.length; i += 4) {
        const shown = distance(baseline, active, i) > 24;
        const cleared = distance(active, reset, i) > 24;
        const settled = distance(baseline, reset, i) <= 8;
        pixels.baselineToActive += Number(shown);
        pixels.activeToReset += Number(cleared);
        pixels.baselineToReset += Number(!settled);
        if (!shown || !cleared || !settled) continue;
        pixels.transient++;
        const color = [active.data[i], active.data[i+1], active.data[i+2]].join(",");
        paint.set(color, (paint.get(color) ?? 0) + 1);
      }
      return { pixels, paint: [...paint].sort((a, b) => b[1] - a[1]).slice(0, 8) };
    }, [before, preview, after]);
    console.log(JSON.stringify({ viewport, clip, stats }));
  } finally { await browser.close(); }
} finally { await server.stop(true); }
