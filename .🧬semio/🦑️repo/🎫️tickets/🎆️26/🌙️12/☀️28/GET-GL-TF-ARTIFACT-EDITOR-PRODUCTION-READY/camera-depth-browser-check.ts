import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const world = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
const view = resolve(world, "🎞️rig/📷️view/🟦️.ts");
const occlusion = resolve(world, "🌘️ambient-occlusion/🟦️.ts");
const fixture = resolve(world, "🎞️rig/🧪️tests/🎭️stage/camera-depth.json");
const bundle = await Bun.build({
  entrypoints: ["camera-depth-browser-entry"],
  target: "browser",
  plugins: [{
    name: "camera-depth-fixture",
    setup(builder) {
      builder.onResolve({ filter: /^camera-depth-browser-entry$/ }, ({ path }) => ({ path, namespace: "camera-depth" }));
      builder.onLoad({ filter: /.*/, namespace: "camera-depth" }, () => ({
        resolveDir: process.cwd(),
        contents: `
          import { Mesh, MeshBasicMaterial, PerspectiveCamera, PlaneGeometry, Scene, WebGLRenderer } from "three";
          import { applyRigFrustum, rigFrustum } from ${JSON.stringify(view)};
          import { createWorld3dAmbientOcclusionPassV1 } from ${JSON.stringify(occlusion)};
          import fixture from ${JSON.stringify(fixture)};
          const renderer = new WebGLRenderer({ preserveDrawingBuffer: true });
          renderer.setSize(128, 128);
          renderer.setClearColor(0x243b57, 1);
          const camera = new PerspectiveCamera();
          const scene = new Scene();
          const marker = new Mesh(new PlaneGeometry(100000, 85000), new MeshBasicMaterial({ color: 0x47c230 }));
          marker.position.z = -fixture.samples.at(-1).distance;
          scene.add(marker);
          const pass = createWorld3dAmbientOcclusionPassV1();
          window.drawCameraCheck = (finite, withOcclusion) => {
            const source = { ...fixture.camera, zfar: finite ? fixture.finiteFar : null };
            const frustum = rigFrustum(source, 1);
            camera.near = frustum.near;
            camera.far = frustum.far;
            applyRigFrustum(camera.projectionMatrix, frustum);
            camera.projectionMatrixInverse.copy(camera.projectionMatrix).invert();
            renderer.render(scene, camera);
            if (withOcclusion) pass.apply(renderer, scene, camera, 2500);
            const gl = renderer.getContext();
            const pixel = (x, y) => {
              const rgba = new Uint8Array(4);
              gl.readPixels(x, y, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
              return [...rgba];
            };
            return { center: pixel(64, 64), edge: pixel(50, 64), background: pixel(6, 6), glError: gl.getError() };
          };
        `,
      }));
    },
  }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const code = await bundle.outputs[0]!.text();
const browser = await chromium.launch({
  headless: true,
  channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
});
try {
  const page = await browser.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
  await page.route("https://camera-depth.test/**", route => {
    const script = new URL(route.request().url()).pathname === "/app.js";
    return route.fulfill({
      contentType: script ? "text/javascript" : "text/html",
      body: script ? code : '<!doctype html><script type="module" src="/app.js"></script>',
    });
  });
  await page.goto("https://camera-depth.test/");
  await page.waitForFunction(() => "drawCameraCheck" in window);
  const frames = await page.evaluate(() => {
    const draw = (window as unknown as {
      drawCameraCheck: (finite: boolean, occlusion: boolean) => { center: number[]; edge: number[]; background: number[]; glError: number };
    }).drawCameraCheck;
    return { clipped: draw(true, false), projected: draw(false, false), occluded: draw(false, true) };
  });
  assert.deepEqual(frames.clipped.center, frames.clipped.background);
  assert.ok(frames.projected.center[1]! > frames.projected.center[2]! + 96, "The distant green marker was not drawn");
  assert.notDeepEqual(frames.projected.edge, frames.projected.background);
  assert.deepEqual(frames.occluded, frames.projected);
  assert.deepEqual(errors, []);
  assert.equal(frames.occluded.glError, 0);
  console.log(JSON.stringify({ stage: "camera-depth-webgl-checked", ...frames }));
} finally {
  await browser.close();
}
