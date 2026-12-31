import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import sharp from "sharp";
import { comparePunctualLightFrames } from "./pages-light-pixels.ts";

const rig = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig");
const fixture = await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/material-light.gltf")).text();
const entry = "punctual-light-webgl-entry";
const bundle = await Bun.build({
  entrypoints: [entry],
  target: "browser",
  plugins: [{
    name: entry,
    setup(builder) {
      builder.onResolve({ filter: /^(punctual-light-webgl-entry|@semio-tech\/ui-react)$/ }, ({ path }) => ({ path, namespace: entry }));
      builder.onLoad({ filter: /.*/, namespace: entry }, ({ path }) => ({
        resolveDir: process.cwd(),
        contents: path === entry ? `
          import * as T from "three";
          import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
          import { readRigLane, RIG_FRAME } from ${JSON.stringify(resolve(rig, "🧬️lane/🟦️.ts"))};
          import { createRigStage } from ${JSON.stringify(resolve(rig, "🎭️stage/🟦️.ts"))};
          import { createRigTransportStore } from ${JSON.stringify(resolve(rig, "⏯️transport/🟦️.ts"))};

          const fixture = ${JSON.stringify(fixture)};
          const source = JSON.parse(fixture);
          const lightIndex = source.nodes.findIndex(node => node.extensions?.KHR_lights_punctual);
          const light = source.extensions.KHR_lights_punctual.lights[0];
          const renderer = new T.WebGLRenderer({ preserveDrawingBuffer: true });
          renderer.setSize(96, 96);
          renderer.setClearColor(0x282828);
          renderer.toneMapping = T.NeutralToneMapping;
          const frame = new T.Matrix4().fromArray(RIG_FRAME);
          const pose = rotated => {
            const camera = new T.OrthographicCamera(-2.2, 2.2, 1.3, -1.3, 0.1, 50);
            camera.position.set(0, 0.1, 6);
            const target = new T.Vector3(0, 0.1, 0);
            if (rotated) {
              camera.position.applyMatrix4(frame);
              camera.up.transformDirection(frame);
              target.applyMatrix4(frame);
            }
            camera.lookAt(target);
            return camera;
          };
          const capture = (scene, camera) => {
            renderer.render(scene, camera);
            return renderer.domElement.toDataURL("image/png");
          };
          const loader = new GLTFLoader();
          const control = await loader.parseAsync(fixture, "");
          const reference = control.scene.getObjectByProperty("isSpotLight", true);
          const independent = [0, 120].map(intensity => {
            reference.intensity = intensity;
            return capture(control.scene, pose(false));
          });

          const candidate = await loader.parseAsync(fixture, "");
          const original = candidate.scene.getObjectByProperty("isSpotLight", true);
          original.target.removeFromParent();
          original.removeFromParent();
          const group = new T.Group().add(candidate.scene);
          group.matrixAutoUpdate = false;
          group.matrix.copy(frame);
          const scene = new T.Scene().add(group);
          const camera = pose(true);
          const transport = createRigTransportStore();
          const candidateFrames = [0, 120].map(intensity => {
            const lane = readRigLane(JSON.stringify({
              nodes: source.nodes.map((node, at) => ({ id: "node-" + at, parent: -1, translation: node.translation })),
              clips: [],
              lights: [{ node: lightIndex, type: light.type, color: light.color, range: light.range, intensity,
                innerConeAngle: light.spot.innerConeAngle, outerConeAngle: light.spot.outerConeAngle }],
              frame: RIG_FRAME,
            })).lane;
            if (!lane) throw new Error("Punctual fixture did not produce a rig lane");
            const stage = createRigStage(T, lane, transport.get, () => ({
              scene, camera, controls: null, size: { width: 96, height: 96 }, gl: renderer, invalidate() {},
            }), group);
            const image = capture(scene, camera);
            stage.release();
            return image;
          });
          globalThis.punctualResult = { independent, candidate: candidateFrames };
          renderer.dispose();
        ` : "import * as three from 'three'; export * from 'three'; export { MeshBVH } from 'three-mesh-bvh'; export const sceneHostPort = { three };",
      }));
    },
  }],
});
assert.ok(bundle.success, bundle.logs.map(String).join("\n"));
if (process.argv.includes("--bundle-only")) {
  console.log("Bundled the production rig stage and independent Khronos fixture loader.");
  process.exit(0);
}
const managed = resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
if (!process.env.PLAYWRIGHT_BROWSERS_PATH && existsSync(managed)) process.env.PLAYWRIGHT_BROWSERS_PATH = managed;
const { chromium } = await import("playwright");
const script = await bundle.outputs[0]!.text();
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  return new URL(request.url).pathname === "/check.js"
    ? new Response(script, { headers: { "content-type": "text/javascript" } })
    : new Response('<script type="module" src="/check.js"></script>', { headers: { "content-type": "text/html" } });
} });
try {
  const browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
  try {
    const page = await browser.newPage();
    const browserErrors: string[] = [];
    page.on("pageerror", error => browserErrors.push(error.message));
    await page.goto(server.url.href);
    const handle = await page.waitForFunction(() => (globalThis as typeof globalThis & {
      punctualResult?: Record<"independent" | "candidate", [string, string]>;
    }).punctualResult, undefined, { timeout: 15_000 }).catch(error => {
      throw new Error(browserErrors.join("\n") || error.message, { cause: error });
    });
    const output = await handle.jsonValue();
    assert.ok(output);
    const decode = (uri: string) => sharp(Buffer.from(uri.split(",")[1]!, "base64")).removeAlpha().raw().toBuffer();
    const [referenceOff, referenceOn, candidateOff, candidateOn] = await Promise.all([...output.independent, ...output.candidate].map(decode));
    const independent = comparePunctualLightFrames(referenceOff!, referenceOn!, 96);
    const candidate = comparePunctualLightFrames(candidateOff!, candidateOn!, 96);
    assert.ok(independent.litPixels >= 12 && independent.greenPixels >= 24);
    assert.ok(candidate.litPixels >= 12 && candidate.greenPixels >= 24 && candidate.stableGreenPixels >= 0.9 * candidate.greenPixels);
    assert.ok(Math.abs(candidate.litPixels - independent.litPixels) <= independent.litPixels * 0.03, JSON.stringify({ independent, candidate }));
    assert.deepEqual(browserErrors, []);
    console.log(JSON.stringify({ independent, candidate }));
  } finally { await browser.close(); }
} finally { await server.stop(true); }
