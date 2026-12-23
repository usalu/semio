/** 🏛️ Draws real GLB models through the React render port as SVG and PNG, for inspection and as a structure report. `DRAWING_OUT` changes the output folder. */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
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
const out = process.env.DRAWING_OUT ?? join(import.meta.dir, "🗑️generated", "real-models");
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
const styles = { shaded: {}, tones: { fillStyle: "tones", fillTones: 3 }, flat: { fillStyle: "flat", hiddenLines: true, hiddenColor: "#b0b0b0", hiddenWidth: 0.5 } };
const { chromium } = await loadPlaywrightV1(root);
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
try {
  const page = await browser.newPage();
  page.on("pageerror", (error) => console.log("page error", error.message));
  await page.goto(server.url.href);
  for (const name of Object.keys(models)) {
    for (const [style, drawing] of Object.entries(styles)) {
      for (const format of ["svg", "png"]) {
        const result = await page.evaluate(async ({ name, drawing, format }) => {
          const { iconRenderPort } = await import("/entry.js");
          const start = performance.now();
          try {
            const { dataUrl, svgMarkup } = await iconRenderPort.render({
              assetUrl: `/${name}.glb`, format, width: 1200, height: 900, fit: { enabled: true, padding: 1.02 }, background: "#ffffff",
              camera: { position: [30, 25, 40], target: [0, 0, 0], up: [0, 1, 0], zoom: 1, projection: "orthographic" },
              lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 0.8, sunColor: "#ffffff" },
              drawing: { background: true, fill: true, visibleLines: true, hiddenLines: false, outlineLines: true, visibleColor: "#111111", outlineColor: "#000000", visibleWidth: 0.75, outlineWidth: 1.5, ...drawing },
            });
            return { dataUrl, svgMarkup, milliseconds: Math.round(performance.now() - start) };
          } catch (error) {
            return { error: String(error?.stack ?? error), milliseconds: Math.round(performance.now() - start) };
          }
        }, { name, drawing, format });
        if (result.error) { console.log(name, style, format, result.error.slice(0, 400)); continue; }
        const base = join(out, `${name}-${style}`);
        if (format === "png") {
          const bytes = Buffer.from(result.dataUrl.split(",")[1], "base64");
          writeFileSync(`${base}.png`, bytes);
          const { width, height } = await sharp(bytes).metadata();
          console.log(name, style, "png", `${width}x${height}`, `${result.milliseconds} ms`);
        } else {
          writeFileSync(`${base}.svg`, result.svgMarkup);
          await sharp(Buffer.from(result.svgMarkup)).png().toFile(`${base}-svg.png`);
          const layers = [...result.svgMarkup.matchAll(/inkscape:label="([^"]*)"/g)].map((match) => match[1]);
          console.log(name, style, "svg", `${Math.round(result.svgMarkup.length / 1024)} KiB`, `paths ${result.svgMarkup.split("<path").length - 1}`, `${result.milliseconds} ms`, JSON.stringify(layers));
        }
      }
    }
  }
} finally {
  await browser.close();
  await server.stop(true);
}
