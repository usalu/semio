import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const world = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
const entry = "glb-metal-recovery";
const bundle = await Bun.build({
  entrypoints: [entry],
  target: "browser",
  plugins: [{ name: entry, setup(builder) {
    builder.onResolve({ filter: /^@semio-tech\/ui-react$/ }, ({ path }) => ({ path, namespace: "three-port" }));
    builder.onLoad({ filter: /.*/, namespace: "three-port" }, () => ({ resolveDir: process.cwd(), contents: "export * from 'three'; export { Scene as ThreeSceneGraph } from 'three'; export { RoomEnvironment } from 'three/examples/jsm/environments/RoomEnvironment.js';" }));
    builder.onResolve({ filter: /🎨️mesh-render\/🟦️\.tsx$/ }, ({ path }) => ({ path, namespace: "canvas-port" }));
    builder.onLoad({ filter: /.*/, namespace: "canvas-port" }, () => ({
      resolveDir: process.cwd(), contents: "export const useThree = select => select(globalThis.worldTargetState);",
    }));
    builder.onResolve({ filter: /⚛️react-port\/🟦️\.ts$/ }, ({ path }) => ({ path, namespace: "react-port" }));
    builder.onLoad({ filter: /.*/, namespace: "react-port" }, () => ({ resolveDir: process.cwd(), contents: "export * from 'react';" }));
    builder.onResolve({ filter: /^glb-metal-recovery$/ }, ({ path }) => ({ path, namespace: entry }));
    builder.onLoad({ filter: /.*/, namespace: entry }, () => ({
      resolveDir: process.cwd(),
      contents: `
        import { Mesh, MeshStandardMaterial, PerspectiveCamera, Scene, SphereGeometry, WebGLRenderer } from "three";
        import { lightWorldMetalsV1 } from ${JSON.stringify(resolve(world, "🧩️glb-surface/🎨️material/🟦️.ts"))};
        window.check = async () => {
          const renderer = new WebGLRenderer({ preserveDrawingBuffer: true });
          renderer.setSize(64, 64);
          const canvas = renderer.domElement;
          const gl = renderer.getContext();
          const extension = gl.getExtension("WEBGL_lose_context");
          if (!extension) throw new Error("Missing WEBGL_lose_context");
          const camera = new PerspectiveCamera(50, 1, 0.1, 10);
          camera.position.z = 3;
          const scene = new Scene();
          const material = new MeshStandardMaterial({ color: 0xdd8833, metalness: 0.8, roughness: 0.35 });
          const sphere = new Mesh(new SphereGeometry(0.7, 24, 16), material);
          scene.add(sphere);
          const pixels = () => {
            lightWorldMetalsV1([material], null, renderer);
            renderer.render(scene, camera);
            const bytes = new Uint8Array(64 * 64 * 4);
            gl.readPixels(0, 0, 64, 64, gl.RGBA, gl.UNSIGNED_BYTE, bytes);
            return bytes;
          };
          const before = pixels();
          const source = material.envMap;
          const beforeError = gl.getError();
          const lost = new Promise(done => canvas.addEventListener("webglcontextlost", event => {
            event.preventDefault();
            sphere.geometry.dispose();
            done();
          }, { once: true }));
          extension.loseContext();
          await lost;
          const restored = new Promise(done => canvas.addEventListener("webglcontextrestored", done, { once: true }));
          await new Promise(done => setTimeout(done, 1000));
          extension.restoreContext();
          await Promise.race([restored, new Promise((_, fail) => setTimeout(() => fail(new Error("Context restore timed out")), 8000))]);
          const restoreError = gl.getError();
          const after = pixels();
          const drawError = gl.getError();
          const rebuilt = material.envMap !== source;
          sphere.geometry.dispose();
          material.dispose();
          const releaseError = gl.getError();
          const changed = before.reduce((count, sample, index) => count + Number(sample !== after[index]), 0);
          return { beforeError, restoreError, drawError, releaseError, rebuilt, changed, colored: before.filter((value, index) => index % 4 === 0 && value > 20).length };
        };
      `,
    }));
  }}],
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
  await page.route("https://glb-metal-recovery.test/**", route => {
    const script = new URL(route.request().url()).pathname === "/app.js";
    return route.fulfill({
      contentType: script ? "text/javascript" : "text/html",
      body: script ? code : '<!doctype html><script type="module" src="/app.js"></script>',
    });
  });
  await page.goto("https://glb-metal-recovery.test/");
  await page.waitForFunction(() => "check" in window, undefined, { timeout: 8000 }).catch(error => {
    throw new Error(errors.length ? errors.join("\n") : String(error));
  });
  const value = await page.evaluate(() => (window as unknown as { check: () => Promise<Record<string, unknown>> }).check());
  console.log(JSON.stringify({ value, errors }));
  assert.deepEqual(errors, []);
  assert.ok(Number(value.colored) > 400);
  assert.equal(value.rebuilt, true);
  assert.equal(value.changed, 0);
  for (const key of ["beforeError", "restoreError", "drawError", "releaseError"]) assert.equal(value[key], 0);
} finally {
  await browser.close();
}
