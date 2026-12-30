import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import sharp from "sharp";
import { optionalWebpInputs } from "./pages-webp-fixture.ts";

const geometry = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts");
const bundle = await Bun.build({
  entrypoints: ["semio-webp-entry"],
  target: "browser",
  plugins: [{
    name: "texture-renderer",
    setup(builder) {
      builder.onResolve({ filter: /^@semio-tech\/framework\/infinite\/world\/r3f$/ }, () => ({
        path: resolve(process.cwd(), "🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🧷️r3f-foundation/🟦️.ts"),
      }));
      builder.onResolve({ filter: /^(semio-webp-entry|@semio-tech\/ui-react)$/ }, args => ({
        path: args.path,
        namespace: "texture-browser",
      }));
      builder.onLoad({ filter: /.*/, namespace: "texture-browser" }, args => ({
        resolveDir: process.cwd(),
        contents: args.path === "semio-webp-entry" ? `
          import { Mesh, Scene, OrthographicCamera, WebGLRenderer } from "three";
          import { buildMeshVisuals, disposeMeshVisuals, worldAppearanceRedraw } from ${JSON.stringify(geometry)};
          const data = {
            positions: [-1, -1, 0, 1, -1, 0, 0, 1, 0],
            indices: [0, 1, 2],
            uvs: [0, 0, 1, 0, .5, 1],
            uvSets: [[0, 0, 1, 0, .5, 1]],
          };
          const renderer = new WebGLRenderer({ preserveDrawingBuffer: true });
          renderer.setSize(128, 128);
          document.body.append(renderer.domElement);
          const camera = new OrthographicCamera(-1.25, 1.25, 1.25, -1.25, .1, 10);
          camera.position.z = 3;
          window.renderInput = async ({ preferred, core, fallback }) => {
            const images = new Map([
              ["preferred", { key: preferred, mime: "image/webp", base64: preferred }],
              ["core", { key: core, mime: "image/png", base64: core }],
            ]);
            const material = { unlit: true, baseColorTexture: "preferred", baseColor: [1, 1, 1, 1] };
            if (fallback) material.textureFallbacks = { baseColorTexture: "core" };
            const visuals = buildMeshVisuals({ id: "mesh", data, material }, images);
            const appearance = visuals.appearance;
            if (!visuals.geometry || !appearance) throw new Error(visuals.fault ?? "Appearance missing");
            const initialPending = appearance.pending;
            const scene = new Scene();
            const surface = appearance.materials[0];
            const mesh = new Mesh(visuals.geometry, surface);
            scene.add(mesh);
            try {
              if (appearance.pending) {
                await new Promise((resolve, reject) => {
                  const timeout = setTimeout(() => {
                    off();
                    reject(new Error("Texture work timed out"));
                  }, 5000);
                  const off = worldAppearanceRedraw(appearance, () => {
                    if (appearance.pending) return;
                    clearTimeout(timeout);
                    off();
                    resolve();
                  });
                });
              }
              renderer.render(scene, camera);
              return {
                png: renderer.domElement.toDataURL("image/png"),
                fault: Boolean(appearance.fault),
                initialPending,
                pending: appearance.pending,
                hasMap: Boolean(surface.map),
              };
            } finally {
              scene.remove(mesh);
              disposeMeshVisuals(visuals);
            }
          };
        ` : "import * as three from 'three'; export * from 'three'; export { Sphere as ThreeSphere } from 'three'; export const sceneHostPort = { three, fiber: {}, drei: {} };",
      }));
    },
  }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const script = await bundle.outputs[0]!.text();
const browser = await chromium.launch({
  headless: true,
  channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
});
try {
  const page = await browser.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", event => { if (event.type() === "error") errors.push(event.text()); });
  await page.route("https://webp-test.invalid/**", async route => {
    const module = new URL(route.request().url()).pathname === "/visual.js";
    await route.fulfill({
      contentType: module ? "text/javascript" : "text/html",
      body: module ? script : '<!doctype html><meta charset="utf-8"><script type="module" src="/visual.js"></script>',
    });
  });
  await page.goto("https://webp-test.invalid/");
  type BrowserInput = { preferred: string; core: string; fallback: boolean };
  type BrowserResult = { png: string; fault: boolean; initialPending: number; pending: number; hasMap: boolean };
  await page.waitForFunction(() => typeof (globalThis as { renderInput?: unknown }).renderInput === "function", undefined, { timeout: 5_000 })
    .catch(error => { throw new Error(errors.join("\n") || "The WebGL renderer did not initialize", { cause: error }); });
  const render = (input: BrowserInput) => page.evaluate(value => {
    const browser = globalThis as typeof globalThis & { renderInput(input: BrowserInput): Promise<BrowserResult> };
    return browser.renderInput(value);
  }, input);
  const inputs = await optionalWebpInputs();
  for (const input of inputs) {
    const data = { preferred: input.preferred.toString("base64"), core: input.core.toString("base64") };
    const result = await render({ ...data, fallback: true });
    assert.deepEqual([result.initialPending, result.pending, result.fault, result.hasMap], [1, 0, false, true]);
    const pixel = await sharp(Buffer.from(result.png.split(",")[1]!, "base64"))
      .extract({ left: 64, top: 64, width: 1, height: 1 }).removeAlpha().raw().toBuffer();
    assert.deepEqual([...pixel], input.dominant === "red" ? [255, 0, 0] : [0, 255, 0]);
    if (input.corrupt) {
      const strict = await render({ ...data, fallback: false });
      assert.deepEqual([strict.pending, strict.fault, strict.hasMap], [0, true, false]);
    }
  }
  assert.deepEqual(errors, []);
  const large = inputs.find(input => input.core.byteLength > 192 * 1024);
  assert.ok(large);
  console.log(JSON.stringify({ stage: "texture-decoded-and-rendered", largePngBytes: large.core.byteLength, base64Characters: large.core.toString("base64").length }));
} finally {
  await browser.close();
}
