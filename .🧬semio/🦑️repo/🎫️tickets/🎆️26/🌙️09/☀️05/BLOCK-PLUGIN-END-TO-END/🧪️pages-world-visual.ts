import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { PNG } from "pngjs";
import { chromium, type Browser } from "playwright";
import { hideIndexedTriangles } from "./🧪️forest-mesh-control.mjs";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const output = process.env.SEMIO_BROWSER_DIAGNOSTICS;
assert.ok(output, "Set the output directory outside the site candidate");
await mkdir(output, { recursive: true });

const delivery = new URL(forest.delivery, origin);
const asset = await fetch(delivery);
assert.ok(asset.ok, `Missing ${delivery.pathname}: ${asset.status}`);
const hidden = hideIndexedTriangles(Buffer.from(await asset.arrayBuffer()));
const variants = [
  ["block3d", "window:block3d-world"],
  ["block5d", "window:block5d-world"],
] as const;

type Capture = {
  first: Buffer;
  second: Buffer;
  camera: string | null;
  geometry: (string | null)[];
};

/** 🎥️ Capture the same camera and scene with either the original or the index-only control. */
async function capture(browser: Browser, variant: string, surface: string, control: boolean): Promise<Capture> {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, reducedMotion: "reduce" });
  try {
    let replacements = 0;
    if (control) {
      await context.route(delivery.href, async route => {
        replacements++;
        await route.fulfill({ status: 200, contentType: "model/gltf-binary", body: hidden });
      });
    }
    const page = await context.newPage();
    const url = new URL(`/${variant}/`, origin);
    url.searchParams.set("example", forest.example);
    const [pageResponse] = await Promise.all([
      page.goto(url.href),
      context.waitForEvent("response", { predicate: response => response.ok() && response.url() === delivery.href, timeout: 45_000 }),
    ]);
    assert.ok(pageResponse?.ok());
    assert.ok(!control || replacements > 0, "The renderer did not request the control");
    const world = page.locator(`[data-surface-id="${surface}"][data-meshes-json*=${JSON.stringify(forest.identity)}]:visible`).first();
    const canvas = world.locator("canvas").first();
    await canvas.waitFor({ timeout: 30_000 });
    await page.mouse.move(0, 0);
    const metadata = async () => ({
      camera: await world.getAttribute("data-viewport-camera-json"),
      geometry: await Promise.all([world.getAttribute("data-meshes-json"), world.getAttribute("data-instances-json")]),
    });
    let first = await canvas.screenshot({ animations: "disabled" });
    for (let attempt = 0; attempt < 8; attempt++) {
      const initial = await metadata();
      await page.waitForTimeout(500);
      const second = await canvas.screenshot({ animations: "disabled" });
      const accepted = await metadata();
      if (attempt >= 3 && JSON.stringify(initial) === JSON.stringify(accepted) && magnitude(first, second).changed < 32) {
        assert.ok(accepted.camera && accepted.geometry[0] && accepted.geometry[1]);
        const path = join(output, `${variant}-${control ? "no-triangles" : "authored"}.png`);
        await writeFile(path, second);
        return { first, second, ...accepted };
      }
      first = second;
    }
    await writeFile(join(output, `${variant}-${control ? "no-triangles" : "authored"}-unstable.png`), first);
    throw new Error(`The ${variant} world did not settle for visual comparison`);
  } finally {
    await context.close();
  }
}

/** 🖼️ Compare RGB at each pixel while tolerating small differences from antialiasing. */
function magnitude(left: Buffer, right: Buffer): { changed: number; total: number } {
  const before = PNG.sync.read(left), after = PNG.sync.read(right);
  assert.deepEqual([before.width, before.height], [after.width, after.height]);
  let changed = 0;
  for (let i = 0; i < before.data.length; i += 4) {
    const difference = Math.max(
      Math.abs(before.data[i]! - after.data[i]!),
      Math.abs(before.data[i + 1]! - after.data[i + 1]!),
      Math.abs(before.data[i + 2]! - after.data[i + 2]!),
    );
    if (difference > 12) changed++;
  }
  return { changed, total: before.width * before.height };
}

const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
try {
  for (const [variant, surface] of variants) {
    const authored = await capture(browser, variant, surface, false);
    const control = await capture(browser, variant, surface, true);
    assert.deepEqual(authored.geometry, control.geometry, `${variant} scene identity changed`);
    assert.equal(authored.camera, control.camera, `${variant} camera changed`);
    const noise = Math.max(magnitude(authored.first, authored.second).changed, magnitude(control.first, control.second).changed);
    const { changed, total } = magnitude(authored.second, control.second);
    assert.ok(changed >= Math.max(128, total * 0.0005, 4 * noise), `${variant} no attributable geometry pixels (${changed}/${total}, repeat drift ${noise})`);
    console.log(JSON.stringify({ variant, changed, total, noise }));
  }
} finally {
  await browser.close();
}
