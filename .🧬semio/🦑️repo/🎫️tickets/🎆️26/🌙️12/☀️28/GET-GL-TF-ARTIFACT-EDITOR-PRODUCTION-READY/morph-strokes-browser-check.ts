import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const world = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
const source = (path: string) => JSON.stringify(resolve(world, path));
const bundle = await Bun.build({
  entrypoints: ["morph-strokes-entry"],
  target: "browser",
  plugins: [{
    name: "morph-strokes-browser",
    setup(builder) {
      builder.onResolve({ filter: /^@semio-tech\/framework\/infinite\/world\/r3f$/ }, () => ({
        path: resolve("🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🧷️r3f-foundation/🟦️.ts"),
      }));
      builder.onResolve({ filter: /^@semio-tech\/ui-react$/ }, ({ path }) => ({ path, namespace: "stroke-three-port" }));
      builder.onLoad({ filter: /.*/, namespace: "stroke-three-port" }, () => ({
        resolveDir: process.cwd(),
        contents: "import * as three from 'three'; export * from 'three'; export { Sphere as ThreeSphere } from 'three'; export { MeshBVH } from 'three-mesh-bvh'; export const sceneHostPort = { three, fiber: {}, drei: {} };",
      }));
      builder.onResolve({ filter: /^morph-strokes-entry$/ }, ({ path }) => ({ path, namespace: "morph-strokes" }));
      builder.onLoad({ filter: /.*/, namespace: "morph-strokes" }, () => ({
        resolveDir: process.cwd(),
        contents: `
          import { Bone, BufferGeometry, DirectionalLight, Group, LineBasicMaterial, LineSegments, Matrix4, OrthographicCamera, PointLight, Points, PointsMaterial, Scene, Skeleton, SkinnedMesh, SpotLight, WebGLRenderer } from "three";
          import { geometryFromMesh } from ${source("🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts")};
          import { readRigLane } from ${source("🎞️rig/🧬️lane/🟦️.ts")};
          import { createRigTransportStore } from ${source("🎞️rig/⏯️transport/🟦️.ts")};
          import { createRigStage } from ${source("🎞️rig/🎭️stage/🟦️.ts")};
          import { laneOf } from ${source("🎞️rig/🧪️tests/🧰️build.ts")};
          import fixture from ${source("🎞️rig/🧪️tests/🎭️stage/morph-strokes.json")};

          const renderer = new WebGLRenderer({ preserveDrawingBuffer: true });
          renderer.setSize(128, 128);
          const camera = new OrthographicCamera(-1, 4, 1, -1, 0.1, 10);
          camera.position.z = 3;
          const geometry = (mode) => geometryFromMesh({
            mode, positions: fixture.basePositions, indices: [0, 1], normals: [],
            morphs: [{ positions: fixture.morphPositions }],
          });
          const scene = new Scene();
          const group = new Group();
          const root = new Group();
          root.userData.world3dInstanceId = "node-0-0";
          const line = new LineSegments(geometry("lines"), new LineBasicMaterial({ color: 0xff0000 }));
          const points = new Points(geometry("points"), new PointsMaterial({ color: 0x00ff00, size: 7, sizeAttenuation: false }));
          line.position.y = -0.5;
          points.position.y = 0.5;
          root.add(line, points);
          group.add(root);
          scene.add(group);

          const f32 = values => ({ f32: btoa(String.fromCharCode(...new Uint8Array(Float32Array.from(values).buffer))) });
          const lane = readRigLane(JSON.stringify(laneOf({
            nodes: [{ parent: -1, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], weights: [0] }],
            clips: [{ id: "animation-0", name: "Stroke shift", channels: [{
              node: 0, path: "weights", interpolation: "LINEAR", times: f32(fixture.times), values: f32(fixture.weights),
            }] }],
          }))).lane;
          const transport = createRigTransportStore();
          transport.send({ type: "clips", clips: lane.clips });
          const kit = { Bone, Skeleton, SkinnedMesh, DirectionalLight, PointLight, SpotLight, Matrix4, BufferGeometry };
          const stage = createRigStage(kit, lane, transport.get, () => ({ scene, camera, controls: null, size: { width: 128, height: 128 }, invalidate: () => {} }), group);
          const gl = renderer.getContext();
          function frame() {
            renderer.render(scene, camera);
            const pixels = new Uint8Array(128 * 128 * 4);
            gl.readPixels(0, 0, 128, 128, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
            const bounds = [[], []];
            for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) {
              const at = (y * 128 + x) * 4;
              for (let channel = 0; channel < 2; channel++) if (pixels[at + channel] > 128) bounds[channel].push(x);
            }
            return { strokes: bounds.map(xs => [xs.length, Math.min(...xs), Math.max(...xs)]), glError: gl.getError() };
          }
          window.drawStrokeMorph = () => {
            const rest = frame();
            transport.send({ type: "seek", time: fixture.seek });
            stage.apply();
            const posed = frame();
            stage.release();
            return { rest, posed, released: frame() };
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
  await page.route("https://morph-strokes.test/**", route => {
    const script = new URL(route.request().url()).pathname === "/app.js";
    return route.fulfill({
      contentType: script ? "text/javascript" : "text/html",
      body: script ? code : '<!doctype html><script type="module" src="/app.js"></script>',
    });
  });
  await page.goto("https://morph-strokes.test/");
  await page.waitForFunction(() => "drawStrokeMorph" in window, undefined, { timeout: 8000 }).catch(error => {
    throw new Error(errors.length ? errors.join("\n") : String(error));
  });
  type Frame = { strokes: number[][]; glError: number };
  const frames = await page.evaluate(() => (window as unknown as {
    drawStrokeMorph: () => { rest: Frame; posed: Frame; released: Frame };
  }).drawStrokeMorph());
  assert.deepEqual(errors, []);
  assert.equal(frames.rest.glError, 0);
  assert.equal(frames.posed.glError, 0);
  assert.deepEqual(frames.released, frames.rest);
  for (let channel = 0; channel < 2; channel++) {
    const rest = frames.rest.strokes[channel]!;
    const posed = frames.posed.strokes[channel]!;
    assert.ok(rest[0]! > 10 && posed[0]! > 10);
    assert.ok(Math.abs(posed[1]! - rest[1]! - 57.6) < 1.1);
    assert.ok(Math.abs(posed[2]! - rest[2]! - 57.6) < 1.1);
  }
  console.log(JSON.stringify({ stage: "morph-strokes-webgl-checked", ...frames }));
} finally {
  await browser.close();
}
