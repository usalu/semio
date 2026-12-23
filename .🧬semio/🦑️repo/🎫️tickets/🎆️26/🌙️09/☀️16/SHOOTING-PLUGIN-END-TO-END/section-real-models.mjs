/** 🏛️ Plans, vertical sections and a cut isometric view of real GLB models through the React render port, for inspection. `DRAWING_OUT` changes the output folder. */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const root = findWorkspaceRoot();
const gltf = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf";
const models = {
  metabolism: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🖼️assets/🌱️metabolism/🏙️metabolism-model/🧊️.glb",
  house: gltf + "/🏠️house/🏠️house.glb",
  components: gltf + "/🪑️components/🪑️components.glb",
};

/** 📦️ Bounds in the z-up request frame, from the accessor bounds of a GLB. */
function bounds(path) {
  const bytes = readFileSync(join(root, path));
  const json = JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString("utf8"));
  const box = new Box3();
  const visit = (index, parent) => {
    const node = json.nodes[index];
    const local = node.matrix ? new Matrix4().fromArray(node.matrix) : new Matrix4().compose(new Vector3(...(node.translation ?? [0, 0, 0])), new Quaternion(...(node.rotation ?? [0, 0, 0, 1])), new Vector3(...(node.scale ?? [1, 1, 1])));
    const world = parent.clone().multiply(local);
    for (const primitive of node.mesh === undefined ? [] : json.meshes[node.mesh].primitives) {
      const { min, max } = json.accessors[primitive.attributes.POSITION];
      box.union(new Box3(new Vector3(...min), new Vector3(...max)).applyMatrix4(world));
    }
    for (const child of node.children ?? []) visit(child, world);
  };
  for (const index of json.scenes[json.scene ?? 0].nodes) visit(index, new Matrix4().makeRotationX(Math.PI / 2));
  return box;
}

const out = process.env.DRAWING_OUT ?? join(import.meta.dir, "🗑️generated", "section-models");
mkdirSync(out, { recursive: true });
const built = await Bun.build({ entrypoints: [join(import.meta.dir, "drawing-browser-entry.ts")], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production") } });
if (!built.success) throw new AggregateError(built.logs, "build renderer port");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === "/entry.js") return new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } });
    const model = models[path.slice(1, -4)];
    return model ? new Response(Bun.file(join(root, model))) : new Response("<!doctype html><meta charset=utf-8>", { headers: { "content-type": "text/html" } });
  },
});
const only = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(root);
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
try {
  const page = await browser.newPage();
  page.on("pageerror", (error) => console.log("page error", error.message));
  await page.goto(server.url.href);
  for (const [name, path] of Object.entries(models)) {
    const box = bounds(path);
    const centre = box.getCenter(new Vector3()).toArray();
    console.log(name, "bounds", box.min.toArray().map((v) => +v.toFixed(2)), box.max.toArray().map((v) => +v.toFixed(2)));
    const height = box.min.z + Math.min(1.2, (box.max.z - box.min.z) / 2);
    const views = {
      plan: { camera: { position: [0, 0, 100], target: [0, 0, 0], up: [0, 1, 0] }, section: { origin: [0, 0, height], normal: [0, 0, 1], hatch: "solid" } },
      "plan-hatched": { camera: { position: [0, 0, 100], target: [0, 0, 0], up: [0, 1, 0] }, section: { origin: [0, 0, height], normal: [0, 0, 1], hatch: "lines" } },
      elevation: { camera: { position: [0, -100, 0], target: [0, 0, 0], up: [0, 0, 1] }, section: { origin: centre, normal: [0, -1, 0], hatch: "solid" } },
      isometric: { camera: { position: [60, -60, 50], target: [0, 0, 0], up: [0, 0, 1] }, section: { origin: [0, 0, height], normal: [0, 0, 1], hatch: "cross" } },
    };
    for (const [view, { camera, section }] of Object.entries(views)) {
      if (only.length && !only.includes(name) && !only.includes(view)) continue;
      for (const format of ["svg", "png"]) {
        const result = await page.evaluate(async ({ name, camera, section, format }) => {
          const { iconRenderPort } = await import("/entry.js");
          const start = performance.now();
          try {
            const { dataUrl, svgMarkup } = await iconRenderPort.render({
              assetUrl: `/${name}.glb`, format, width: 1200, height: 900, fit: { enabled: true, padding: 1.02 }, background: "#ffffff", section,
              camera: { ...camera, zoom: 1, projection: "orthographic" },
              lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 0.8, sunColor: "#ffffff" },
              drawing: { background: true, fill: true, visibleLines: true, hiddenLines: false, outlineLines: true, visibleColor: "#111111", outlineColor: "#000000", visibleWidth: 0.75, outlineWidth: 1.5, fillStyle: "tones" },
            });
            return { dataUrl, svgMarkup, milliseconds: Math.round(performance.now() - start) };
          } catch (error) {
            return { error: String(error?.stack ?? error), milliseconds: Math.round(performance.now() - start) };
          }
        }, { name, camera, section, format });
        if (result.error) { console.log(name, view, format, result.error.slice(0, 600)); continue; }
        const base = join(out, `${name}-${view}`);
        if (format === "png") writeFileSync(`${base}.png`, Buffer.from(result.dataUrl.split(",")[1], "base64"));
        else {
          writeFileSync(`${base}.svg`, result.svgMarkup);
          const viewBox = result.svgMarkup.match(/viewBox="[^"]*?(\d+) (\d+)"/);
          await sharp(Buffer.from(result.svgMarkup.replace(/width="[\d.]+mm" height="[\d.]+mm"/, `width="${viewBox[1]}" height="${viewBox[2]}"`))).png().toFile(`${base}-svg.png`);
        }
        console.log(name, view, format, `${result.milliseconds} ms`, format === "svg" ? `${Math.round(result.svgMarkup.length / 1024)} KiB` : "");
      }
    }
  }
} finally {
  await browser.close();
  await server.stop(true);
}
