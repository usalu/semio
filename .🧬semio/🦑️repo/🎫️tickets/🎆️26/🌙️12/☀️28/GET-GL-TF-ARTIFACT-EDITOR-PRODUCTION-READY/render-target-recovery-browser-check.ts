import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const world = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
const entry = "world-render-targets";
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
    builder.onResolve({ filter: /^world-render-targets$/ }, ({ path }) => ({ path, namespace: entry }));
    builder.onLoad({ filter: /.*/, namespace: entry }, () => ({
      resolveDir: process.cwd(),
      contents: `
        import { createElement, useLayoutEffect, useState } from "react";
        import { flushSync } from "react-dom";
        import { createRoot } from "react-dom/client";
        import { AmbientLight, Mesh, MeshStandardMaterial, PerspectiveCamera, PMREMGenerator, Scene, SphereGeometry, WebGLRenderer } from "three";
        import { createWorld3dAmbientOcclusionPassV1 } from ${JSON.stringify(resolve(world, "🌘️ambient-occlusion/🟦️.ts"))};
        import { worldLightingScene } from ${JSON.stringify(resolve(world, "🌤️view-environment/🏞️lighting-scenes/🟦️.ts"))};
        import { WorldImageLight } from ${JSON.stringify(resolve(world, "🌤️view-environment/🟦️.tsx"))};
        import { World3dAmbientOcclusion } from ${JSON.stringify(resolve(world, "🌘️ambient-occlusion/🎬️scene/🟦️.tsx"))};
        window.check = async (effect, mounted) => {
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
          const ao = createWorld3dAmbientOcclusionPassV1();
          let root = null;
          if (mounted) {
            globalThis.worldTargetState = { gl: renderer, scene, invalidate() {} };
            root = createRoot(document.createElement("div"));
            function Effects() {
              const [generation, next] = useState(0);
              useLayoutEffect(() => {
                const restored = () => flushSync(() => next(value => value + 1));
                canvas.addEventListener("webglcontextrestored", restored);
                return () => canvas.removeEventListener("webglcontextrestored", restored);
              }, []);
              return effect === "ibl" ? createElement(WorldImageLight, { lighting: "studio", generation })
                : createElement(World3dAmbientOcclusion, { radius: 1.5, moving: false });
            }
            flushSync(() => root.render(createElement(Effects)));
          }
          let target = null;
          const illuminate = () => {
            const lamp = worldLightingScene("studio");
            const pmrem = new PMREMGenerator(renderer);
            target = pmrem.fromScene(lamp.scene, 0.04);
            scene.environment = target.texture;
            lamp.dispose();
            pmrem.dispose();
          };
          const dispose = () => {
            if (target) { scene.environment = null; target.dispose(); target = null; }
            ao.dispose();
          };
          const pixels = () => {
            renderer.render(scene, camera);
            if (effect === "ao") {
              if (mounted) renderer.render(scene, camera);
              else ao.apply(renderer, scene, camera, 1.5);
            }
            const bytes = new Uint8Array(64 * 64 * 4);
            gl.readPixels(0, 0, 64, 64, gl.RGBA, gl.UNSIGNED_BYTE, bytes);
            return bytes;
          };
          if (effect === "ibl" && !mounted) illuminate();
          if (effect === "ao") scene.add(new AmbientLight(0xffffff, 3));
          const before = pixels();
          const beforeError = gl.getError();
          const lost = new Promise(done => canvas.addEventListener("webglcontextlost", event => {
            event.preventDefault();
            done();
          }, { once: true }));
          extension.loseContext();
          await lost;
          const restored = new Promise(done => canvas.addEventListener("webglcontextrestored", done, { once: true }));
          await new Promise(done => setTimeout(done, 1000));
          extension.restoreContext();
          await Promise.race([restored, new Promise((_, fail) => setTimeout(() => fail(new Error("Context restore timed out")), 8000))]);
          if (effect === "ibl" && !mounted) dispose();
          const restoreError = gl.getError();
          if (effect === "ibl" && !mounted && !target) illuminate();
          const after = pixels();
          const drawError = gl.getError();
          if (mounted) flushSync(() => root.unmount());
          else dispose();
          const releaseError = gl.getError();
          const changed = before.reduce((count, sample, index) => count + Number(sample !== after[index]), 0);
          sphere.geometry.dispose();
          material.dispose();
          renderer.dispose();
          return { effect, mounted, beforeError, restoreError, drawError, releaseError, changed, colored: before.filter((value, index) => index % 4 === 0 && value > 20).length };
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
  await page.route("https://world-render-targets.test/**", route => {
    const script = new URL(route.request().url()).pathname === "/app.js";
    return route.fulfill({
      contentType: script ? "text/javascript" : "text/html",
      body: script ? code : '<!doctype html><script type="module" src="/app.js"></script>',
    });
  });
  await page.goto("https://world-render-targets.test/");
  await page.waitForFunction(() => "check" in window, undefined, { timeout: 8000 }).catch(error => {
    throw new Error(errors.length ? errors.join("\n") : String(error));
  });
  const result = await page.evaluate(async () => {
    const check = (window as unknown as { check: (effect: "ibl" | "ao", mounted: boolean) => Promise<Record<string, unknown>> }).check;
    return [await check("ibl", false), await check("ibl", true), await check("ao", false), await check("ao", true)];
  });
  console.log(JSON.stringify({ result, errors }));
  assert.deepEqual(errors, []);
  for (const value of result) {
    assert.ok(Number(value.colored) > 400);
    assert.equal(value.changed, 0);
    assert.equal(value.beforeError, 0);
    assert.equal(value.drawError, 0);
    assert.equal(value.restoreError, !value.mounted && value.effect === "ibl" ? 1282 : 0);
    assert.equal(value.releaseError, !value.mounted && value.effect === "ao" ? 1282 : 0);
  }
} finally {
  await browser.close();
}
