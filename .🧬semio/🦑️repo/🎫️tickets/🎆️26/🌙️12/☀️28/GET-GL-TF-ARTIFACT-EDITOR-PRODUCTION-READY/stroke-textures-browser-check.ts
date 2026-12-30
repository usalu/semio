import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import sharp from "sharp";

const mesh = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render");
const geometry = resolve(mesh, "🔺️mesh-geometry-and-appearance/🟦️.ts");
const fixture = await Bun.file(resolve(mesh, "🧶️surface-material/🧫️fixtures/stroke-textures.json")).json() as {
  base: number[][];
  emissive: number[][];
  uvs: number[];
  uv1s: number[];
  offset: number[];
  expected: Record<"lit" | "unlit", number[]>;
};
const entry = "stroke-textures-browser-entry";
const bundle = await Bun.build({
  entrypoints: [entry],
  target: "browser",
  plugins: [{
    name: "stroke-textures",
    setup(builder) {
      builder.onResolve({ filter: /^@semio-tech\/framework\/infinite\/world\/r3f$/ }, () => ({
        path: resolve("🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🧷️r3f-foundation/🟦️.ts"),
      }));
      builder.onResolve({ filter: /^(stroke-textures-browser-entry|@semio-tech\/ui-react)$/ }, ({ path }) => ({ path, namespace: entry }));
      builder.onLoad({ filter: /.*/, namespace: entry }, ({ path }) => ({
        resolveDir: process.cwd(),
        contents: path === entry ? `
          import { LineSegments, OrthographicCamera, Points, Scene, WebGLRenderer } from "three";
          import { buildMeshVisuals, disposeMeshVisuals, worldAppearanceRedraw } from ${JSON.stringify(geometry)};
          const renderer = new WebGLRenderer({ preserveDrawingBuffer: true });
          renderer.setSize(128, 128);
          const camera = new OrthographicCamera(-1.25, 1.25, 1.25, -1.25, .1, 10);
          camera.position.z = 3;
          window.renderStroke = async ({ mode, unlit, masked, base, emissive, uvs, uv1s, offset }) => {
            const point = mode === "points";
            const data = {
              mode,
              positions: point ? [0, 0, 0] : [-1, 0, 0, 1, 0, 0],
              indices: point ? [0] : [0, 1],
              uvs: point ? uvs : [...uvs, ...uvs],
              uvSets: [point ? uv1s : [...uv1s, ...uv1s]],
            };
            const material = {
              unlit,
              alphaMode: masked ? "MASK" : "OPAQUE",
              baseColor: [1, 1, 1, 1],
              emissive: [1, 1, 1],
              baseColorTexture: "base",
              emissiveTexture: "emissive",
              textureCoordinates: { baseColorTexture: 1, emissiveTexture: 0 },
              textureTransforms: { baseColorTexture: { offset } },
              textureSamplers: {
                baseColorTexture: { magFilter: 9728, minFilter: 9728 },
                emissiveTexture: { magFilter: 9728, minFilter: 9728 },
              },
            };
            const images = new Map([
              ["base", { key: base, mime: "image/png", base64: base }],
              ["emissive", { key: emissive, mime: "image/png", base64: emissive }],
            ]);
            const visuals = buildMeshVisuals({ id: "mesh", data, material }, images);
            const appearance = visuals.appearance;
            if (!appearance || !visuals.geometry) throw new Error(visuals.fault ?? "Appearance missing");
            const scene = new Scene();
            const renderable = new (point ? Points : LineSegments)(visuals.geometry, appearance.materials[0]);
            scene.add(renderable);
            try {
              if (appearance.pending) {
                await new Promise((resolve, reject) => {
                  const timeout = setTimeout(() => { off(); reject(new Error("Texture work timed out")); }, 5000);
                  const off = worldAppearanceRedraw(appearance, () => {
                    if (appearance.pending) return;
                    clearTimeout(timeout);
                    off();
                    resolve();
                  });
                });
              }
              renderer.render(scene, camera);
              const gl = renderer.getContext();
              const pixels = new Uint8Array(4 * 8);
              gl.readPixels(64, 60, 1, 8, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
              return { pixels: [...pixels], leases: appearance.leases.length, fault: appearance.fault, glError: gl.getError() };
            } finally {
              scene.remove(renderable);
              disposeMeshVisuals(visuals);
            }
          };
        ` : "import * as three from 'three'; export * from 'three'; export { Sphere as ThreeSphere } from 'three'; export const sceneHostPort = { three, fiber: {}, drei: {} };",
      }));
    },
  }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const code = await bundle.outputs[0]!.text();
const png = async (samples: number[][]) => {
  const raw = Buffer.from(samples.flat());
  const encoded = await sharp(raw, { raw: { width: samples.length, height: 1, channels: 4 } }).png().toBuffer();
  assert.deepEqual(await sharp(encoded).raw().toBuffer(), raw);
  return encoded.toString("base64");
};
const transparent = fixture.base.map((pixel, index) => index === 1 ? [...pixel.slice(0, 3), 0] : pixel);
const [base, emissive, mask] = await Promise.all([png(fixture.base), png(fixture.emissive), png(transparent)]);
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
  await page.route("https://stroke-textures.test/**", route => {
    const script = new URL(route.request().url()).pathname === "/app.js";
    return route.fulfill({
      contentType: script ? "text/javascript" : "text/html",
      body: script ? code : '<!doctype html><script type="module" src="/app.js"></script>',
    });
  });
  await page.goto("https://stroke-textures.test/");
  await page.waitForFunction(() => "renderStroke" in window, undefined, { timeout: 5000 });
  for (const mode of ["lines", "points"]) for (const shading of ["lit", "unlit", "masked"] as const) {
    const masked = shading === "masked";
    const input = { ...fixture, base: masked ? mask : base, emissive, mode, unlit: shading !== "lit", masked };
    const result = await page.evaluate(value => (window as unknown as {
      renderStroke: (input: typeof value) => Promise<{ pixels: number[]; leases: number; fault?: string; glError: number }>;
    }).renderStroke(value), input);
    assert.deepEqual(errors, []);
    assert.deepEqual([result.leases, result.fault, result.glError], [input.unlit ? 1 : 2, undefined, 0]);
    const samples = Array.from({ length: 8 }, (_, at) => result.pixels.slice(at * 4, at * 4 + 4));
    if (shading === "masked") {
      assert.ok(samples.every(pixel => pixel.slice(0, 3).every(channel => channel === 0)),
        `${mode} drew a texel below the alpha cutoff`);
    } else {
      assert.ok(samples.some(pixel => pixel.every((channel, index) => Math.abs(channel - fixture.expected[shading][index]!) <= 1)),
        `${mode} ${shading}: ${JSON.stringify(samples)}`);
    }
  }
  console.log(JSON.stringify({ stage: "stroke-textures-webgl-checked", cases: 6 }));
} finally {
  await browser.close();
}
