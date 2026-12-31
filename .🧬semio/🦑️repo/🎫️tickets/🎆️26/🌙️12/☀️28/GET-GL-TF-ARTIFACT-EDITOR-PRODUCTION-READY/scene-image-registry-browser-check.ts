import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { makeLargeThumbnailInputs } from "./large-scene-thumbnail-oracle.ts";

const registry = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🪟️scene-images/🟦️.ts");
const ownersModule = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts");
const fixtureName = "scene-image-registry-entry";
const bundle = await Bun.build({
  entrypoints: [fixtureName],
  target: "browser",
  plugins: [{
    name: "scene-image-registry-verification",
    setup(builder) {
      builder.onResolve({ filter: /\?url$/ }, ({ path }) => ({ path, external: true }));
      builder.onResolve({ filter: /^scene-image-registry-entry$/ }, ({ path }) => ({ path, namespace: "fixture" }));
      builder.onLoad({ filter: /.*/, namespace: "fixture" }, () => ({
        resolveDir: process.cwd(),
        contents: `import { WORLD_SCENE_IMAGES, worldSceneImageRecords } from ${JSON.stringify(registry)};
          import { LocalDocumentOwnerRegistryV1 } from ${JSON.stringify(ownersModule)};
          globalThis.verifySceneImages = async () => {
            const owners = new LocalDocumentOwnerRegistryV1();
            const acquire = (sessionInstanceId) => owners.acquire({ sessionInstanceId, pluginId: "stdio-gltf", appId: "editor", runtimeKey: "page", clientInstanceId: "browser" });
            const redOwner = acquire(1), blueOwner = acquire(2);
            const id = "image-0";
            const canvas = document.createElement("canvas");
            canvas.width = canvas.height = 1;
            const context = canvas.getContext("2d");
            const mesh = (color) => {
              context.fillStyle = color;
              context.fillRect(0, 0, 1, 1);
              return { id, image: { mime: "image/png", base64: canvas.toDataURL().split(",")[1], key: id } };
            };
            const red = mesh("#ff0000"), blue = mesh("#0000ff");
            const pixel = async (url) => {
              const bitmap = await createImageBitmap(await (await fetch(url)).blob());
              context.drawImage(bitmap, 0, 0);
              bitmap.close();
              return Array.from(context.getImageData(0, 0, 1, 1).data);
            };
            const unreachable = async (url) => {
              try { await fetch(url); } catch { return true; }
              return false;
            };
            const releaseRed = WORLD_SCENE_IMAGES.publish(redOwner, worldSceneImageRecords([red]));
            const releaseBlue = WORLD_SCENE_IMAGES.publish(blueOwner, worldSceneImageRecords([blue]));
            const first = WORLD_SCENE_IMAGES.url(redOwner, id);
            const other = WORLD_SCENE_IMAGES.url(blueOwner, id);
            const firstPixel = await pixel(first);
            const otherPixel = await pixel(other);
            const releaseConflict = WORLD_SCENE_IMAGES.publish(redOwner, worldSceneImageRecords([red, blue, red]));
            const withheld = WORLD_SCENE_IMAGES.url(redOwner, id) === undefined;
            const revokedFirst = await unreachable(first);
            const otherUnchanged = WORLD_SCENE_IMAGES.url(blueOwner, id) === other;
            releaseConflict();
            const restored = WORLD_SCENE_IMAGES.url(redOwner, id);
            const restoredPixel = await pixel(restored);
            owners.retireId(redOwner.id);
            releaseRed();
            const revokedRestored = await unreachable(restored);
            const retiredIsolated = WORLD_SCENE_IMAGES.url(redOwner, id) === undefined && WORLD_SCENE_IMAGES.url(blueOwner, id) === other;
            releaseBlue();
            return { firstPixel, otherPixel, restoredPixel, withheld, revokedFirst, otherUnchanged, renewed: restored !== first, revokedRestored, retiredIsolated, revokedOther: await unreachable(other) };
          };
          globalThis.verifyLargeSceneImage = async ({ mime, base64 }) => {
            const owners = new LocalDocumentOwnerRegistryV1();
            const owner = owners.acquire({ sessionInstanceId: 1, pluginId: "stdio-gltf", appId: "editor", runtimeKey: "page", clientInstanceId: "browser" });
            const id = "image-0";
            const release = WORLD_SCENE_IMAGES.publish(owner, worldSceneImageRecords([{ id, image: { mime, base64 } }]));
            const url = WORLD_SCENE_IMAGES.url(owner, id);
            try {
              const blob = await (await fetch(url)).blob();
              const bitmap = await createImageBitmap(blob);
              const size = [bitmap.width, bitmap.height];
              bitmap.close();
              const bytes = new Uint8Array(await blob.arrayBuffer());
              const expected = atob(base64);
              return { size, exact: bytes.length === expected.length && bytes.every((byte, at) => byte === expected.charCodeAt(at)) };
            } finally { release(); }
          }; `,
      }));
    },
  }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const browser = await chromium.launch({ headless: true, channel: existsSync(chromium.executablePath()) ? "chromium" : "chrome" });
try {
  const page = await browser.newPage();
  await page.addScriptTag({ content: await bundle.outputs[0]!.text(), type: "module" });
  await page.waitForFunction(() => "verifySceneImages" in globalThis);
  const result = await page.evaluate(() => (globalThis as typeof globalThis & { verifySceneImages(): Promise<unknown> }).verifySceneImages());
  assert.deepEqual(result, {
    firstPixel: [255, 0, 0, 255], otherPixel: [0, 0, 255, 255], restoredPixel: [255, 0, 0, 255],
    withheld: true, revokedFirst: true, otherUnchanged: true, renewed: true, revokedRestored: true,
    retiredIsolated: true, revokedOther: true,
  });
  console.log(JSON.stringify(result));
  for (const { format, bytes, side } of await makeLargeThumbnailInputs()) {
    const input = { mime: `image/${format}`, base64: bytes.toString("base64") };
    const decoded = await page.evaluate((source) => (globalThis as typeof globalThis & {
      verifyLargeSceneImage(input: { mime: string; base64: string }): Promise<unknown>;
    }).verifyLargeSceneImage(source), input);
    assert.deepEqual(decoded, { size: [side, side], exact: true });
    console.log(JSON.stringify({ format, decoded }));
  }

} finally {
  await browser.close();
}
