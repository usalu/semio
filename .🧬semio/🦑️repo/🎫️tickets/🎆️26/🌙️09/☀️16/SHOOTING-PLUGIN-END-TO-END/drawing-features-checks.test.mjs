/** 🧪️ Every drawing check passes on real exports and fails on a broken copy; needs the outputs of `real-model-drawings.mjs` and `section-real-models.mjs`. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { analyseSvg, checkFillRegions, checkLayerGroups, checkLineOverlap, checkPhysicalSize, checkPng, checkScaledExtent, checkSectionCut, modelFacts, parsePath, pixelSized, readPng } from "./drawing-features-checks.mjs";

const generated = join(import.meta.dir, "🗑️generated");
const real = name => readFileSync(join(generated, "real-models", name));
const section = name => readFileSync(join(generated, "section-models", name), "utf8");
const gltf = join(findWorkspaceRoot(), "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf");
const layers = { house: ["Ground", "First", "Roof"], components: ["Ground", "First"] };
const sheet = { width: 1200, height: 900, resolution: 96 };
const results = [];
const check = (name, passing, failing) => {
  results.push({ name, real: passing, broken: failing.length });
  assert.deepEqual(passing, [], `${name} passes on the real export`);
  assert.ok(failing.length > 0, `${name} fails on the broken copy`);
};

assert.deepEqual(modelFacts(readFileSync(join(gltf, "🏠️house/🏠️house.glb"))).layers.sort(), [...layers.house].sort());
assert.deepEqual(modelFacts(readFileSync(join(gltf, "🪑️components/🪑️components.glb"))).layers.sort(), [...layers.components].sort());
assert.deepEqual(parsePath("M0,0L2,0V3h-2z").segments, [[0, 0, 2, 0], [2, 0, 2, 3], [2, 3, 0, 3], [0, 3, 0, 0]]);
assert.deepEqual(parsePath("m1,1 l1,0 c0,1 1,1 1,2").segments, [[1, 1, 2, 1]]);

for (const [model, names] of Object.entries(layers)) for (const style of ["shaded", "tones", "flat"]) {
  const text = real(`${model}-${style}.svg`).toString("utf8"), drawing = analyseSvg(text), id = `${model}-${style}`;
  check(`${id} layers`, checkLayerGroups(drawing, names), checkLayerGroups(analyseSvg(text.replace(`inkscape:label="${names[0]}"`, "inkscape:label=\"Other\"")), names));
  check(`${id} missing layer`, [], checkLayerGroups(drawing, [...names, "Basement"]));
  check(`${id} repeated id`, [], checkLayerGroups(analyseSvg(text.replace("id=\"fills-layer-1\"", "id=\"fills-layer-0\"")), names));
  const fill = text.match(/<g id="fills-layer-0"[^>]*>(?:<path[^>]*data-role="backing"[^>]*\/>)*(<path(?![^>]*data-role)[^>]*\/>)/)[1];
  check(`${id} fill regions`, checkFillRegions(drawing), checkFillRegions(analyseSvg(text.replace(fill, fill + fill))));
  const line = drawing.sections["visible-lines"].paths[0].segments.find(([x0, y0, x1, y1]) => Math.hypot(x1 - x0, y1 - y0) > 2);
  const [x0, y0, x1, y1] = line, middle = `${(x0 + x1) / 2},${(y0 + y1) / 2}`;
  const overlapping = data => analyseSvg(text.replace(/(<g id="visible-lines-layer-0"[^>]*>)/, `$1<path d="${data}"/>`));
  check(`${id} line overlap`, checkLineOverlap(drawing), checkLineOverlap(overlapping(`M${x0},${y0}L${x1},${y1}`)));
  check(`${id} partial overlap`, [], checkLineOverlap(overlapping(`M${middle}L${2 * x1 - x0},${2 * y1 - y0}`)));
  check(`${id} size`, checkPhysicalSize(drawing, sheet), checkPhysicalSize(analyseSvg(text.replace("width=\"317.5mm\"", "width=\"1200\"")), sheet));
  check(`${id} resolution`, [], checkPhysicalSize(drawing, { ...sheet, resolution: 150 }));
  check(`${id} viewBox`, [], checkPhysicalSize(analyseSvg(text.replace("viewBox=\"-600 -450 1200 900\"", "viewBox=\"0 0 1200 900\"")), sheet));

  const bytes = real(`${model}-${style}.png`), rgba = await sharp(bytes).ensureAlpha().raw().toBuffer();
  assert.equal(Math.round(readPng(bytes).density.x * 0.0254), Math.round((await sharp(bytes).metadata()).density), "sharp agrees on pHYs");
  const blank = await sharp({ create: { width: 1200, height: 900, channels: 4, background: "#ffffff" } }).raw().toBuffer();
  check(`${id} png`, checkPng(bytes, rgba, sheet), checkPng(bytes, blank, sheet));
  check(`${id} png size`, [], checkPng(bytes, rgba, { ...sheet, width: 1201 }));
  check(`${id} png pHYs`, [], checkPng(bytes, rgba, { ...sheet, resolution: 150 }));
}

for (const model of ["house", "components"]) {
  const solid = section(`${model}-plan.svg`), hatched = section(`${model}-plan-hatched.svg`);
  const ink = analyseSvg(solid).sections["section-fills"].paths.find(path => path.fill !== "#ffffff").fill;
  const hatchInk = analyseSvg(hatched).sections["section-hatch"].paths[0].stroke;
  const hatchInks = new Set(analyseSvg(hatched).sections["section-hatch"].paths.map(path => path.stroke));
  const oneInk = hatched.replace(/(<path[^>]*?)stroke="#[0-9a-f]{6}"/gi, `$1stroke="${hatchInk}"`);
  results.push({ name: `${model} hatch inks`, inks: [...hatchInks] });
  check(`${model} solid cut`, checkSectionCut(analyseSvg(solid), { hatch: "solid", ink }), checkSectionCut(analyseSvg(solid), { hatch: "solid", ink: "#123456" }));
  check(`${model} hatch`, checkSectionCut(analyseSvg(oneInk), { hatch: "lines", ink: hatchInk }), checkSectionCut(analyseSvg(hatched.replace(/<g id="section-hatch"[\s\S]*?(?=<g id="(?:visible|outline|hidden|section)-lines")/, "")), { hatch: "lines", ink: hatchInk }));
  check(`${model} hatch angle`, [], checkSectionCut(analyseSvg(oneInk.replace(/(<g id="section-hatch-layer-0"[^>]*>)/, `$1<path d="M0,0L10,0" stroke="${hatchInk}"/>`)), { hatch: "lines", ink: hatchInk }));
  check(`${model} outline removed`, [], checkSectionCut(analyseSvg(solid.replace(/<g id="section-lines"[\s\S]*(?=<\/svg>)/, "")), { hatch: "solid", ink }));
  check(`${model} cut overlap`, checkLineOverlap(analyseSvg(solid)), []
    .concat(checkLineOverlap(analyseSvg(solid.replace(/(<g id="visible-lines-layer-0"[^>]*>)/, "$1<path d=\"M0,0L50,0M10,0L60,0\"/>")))));
}

const built = await Bun.build({ entrypoints: [join(import.meta.dir, "drawing-browser-entry.ts")], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production") } });
if (!built.success) throw new AggregateError(built.logs, "build renderer port");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === "/entry.js") return new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } });
    if (path === "/house.glb") return new Response(Bun.file(join(gltf, "🏠️house/🏠️house.glb")));
    return new Response("<!doctype html><meta charset=utf-8>", { headers: { "content-type": "text/html" } });
  },
});
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
try {
  const page = await browser.newPage();
  await page.goto(server.url.href);
  const house = modelFacts(readFileSync(join(gltf, "🏠️house/🏠️house.glb")));
  const size = { width: 1754, height: 1240, resolution: 150 }, scale = 100;
  const render = (format, extra = {}, drawing = {}) => page.evaluate(async ({ format, size, scale, extra, drawing }) => {
    const { iconRenderPort } = await import("/entry.js");
    const { dataUrl, svgMarkup } = await iconRenderPort.render({
      assetUrl: "/house.glb", format, ...size, scale, fit: { enabled: true, padding: 1.25 }, background: "#ffffff",
      camera: { position: [0, -100, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 1, fov: 50, projection: "orthographic" },
      lights: { ambientIntensity: 1.15, ambientColor: "#ffffff", sunAzimuth: 45, sunElevation: 35, sunIntensity: 0, sunColor: "#ffffff" },
      drawing: { background: true, fill: true, fillStyle: "flat", visibleLines: true, hiddenLines: true, outlineLines: true, visibleColor: "#d01010", hiddenColor: "#808080", outlineColor: "#000000", visibleWidth: 1.5, hiddenWidth: 1, outlineWidth: 2.5, ...drawing },
      ...extra,
    });
    return format === "png" ? dataUrl.split(",")[1] : svgMarkup;
  }, { format, size, scale, extra, drawing });
  const plain = await render("svg"), sheeted = analyseSvg(plain);
  check("port layers", checkLayerGroups(sheeted, layers.house), checkLayerGroups(sheeted, ["Ground"]));
  check("port fill regions", checkFillRegions(sheeted), checkFillRegions(analyseSvg(plain.replace(/<g id="fills">[\s\S]*?(?=<g id="hidden-lines")/, ""))));
  check("port line overlap", checkLineOverlap(sheeted), checkLineOverlap(analyseSvg(plain.replace(/<g id="(?:hidden|visible|outline)-lines"[\s\S]*(?=<\/svg>)/, ""))));
  check("port size", checkPhysicalSize(sheeted, size), checkPhysicalSize(sheeted, { ...size, resolution: 96 }));
  check("port scaled extent", checkScaledExtent(sheeted, { metres: [house.size[0], house.size[2]], scale, resolution: 150 }), checkScaledExtent(sheeted, { metres: [house.size[0], house.size[2]], scale: 90, resolution: 150 }));
  assert.equal(sheeted.sections["visible-lines"].paths[0]["stroke-width"], String(1.5 * 150 / 96), "line widths scale with the resolution");
  const bytes = Buffer.from(await render("png"), "base64");
  const rgba = await sharp(bytes).ensureAlpha().raw().toBuffer();
  check("port png", checkPng(bytes, rgba, size), checkPng(bytes, rgba, { ...size, resolution: 96 }));
  const layerMappings = [{ source: "Roof", target: "Cover", visible: true }, { source: "Ground", color: "#0055ff", visible: true }, { source: "First", target: "Ground", visible: true }];
  const mapped = analyseSvg(await render("svg", {}, { layerMappings }));
  check("port mapping", checkLayerGroups(mapped, ["Ground", "Cover"]), checkLayerGroups(sheeted, ["Ground", "Cover"]));
  results.push({ name: "mapped line paint", strokes: [...new Set(mapped.sections["visible-lines"].paths.map(path => `${path.layer} ${path.stroke}`))] });
  assert.equal(await render("svg", {}, { layerMappings: [] }), plain, "an empty mapping restores the drawing byte for byte");
  for (const hatch of ["solid", "lines"]) {
    const cut = analyseSvg(await render("svg", { section: { origin: [0, 0, 409.25], normal: [0, 0, 1], hatch, fill: "#c08040" }, camera: { position: [0, 0, 100], target: [0, 0, 0], up: [0, 1, 0], zoom: 1, fov: 50, projection: "orthographic" } }));
    check(`port ${hatch} cut`, checkSectionCut(cut, { hatch, ink: "#c08040" }), checkSectionCut(sheeted, { hatch, ink: "#c08040" }));
  }
  for (const name of ["house-flat.svg", "components-shaded.svg"]) {
    const text = real(name).toString("utf8"), own = analyseSvg(text);
    const oracle = await page.evaluate(source => {
      const svg = new DOMParser().parseFromString(source, "image/svg+xml");
      return Object.fromEntries([...svg.documentElement.children].filter(node => node.id).map(node => [node.id, {
        paths: [...node.querySelectorAll("path")].map(path => path.getAttribute("d")),
        layers: [...node.querySelectorAll("g[data-layer]")].map(group => group.getAttribute("data-layer")),
        length: [...node.querySelectorAll("path")].reduce((sum, path) => sum + path.getTotalLength(), 0),
      }]));
    }, text);
    for (const [id, value] of Object.entries(oracle)) {
      assert.deepEqual(own.sections[id].paths.map(path => path.d), value.paths, `${name} ${id} paths match DOMParser`);
      assert.deepEqual(own.sections[id].groups.map(group => group.layer), value.layers, `${name} ${id} layers match DOMParser`);
      if (id.endsWith("lines")) {
        const length = own.sections[id].paths.flatMap(path => path.segments).reduce((sum, [x0, y0, x1, y1]) => sum + Math.hypot(x1 - x0, y1 - y0), 0);
        assert.ok(Math.abs(length - value.length) <= value.length * 0.001 + 0.5, `${name} ${id} length ${length} matches the browser's ${value.length}`);
      }
    }
    const unsized = await sharp(Buffer.from(text)).metadata(), sized = await sharp(Buffer.from(pixelSized(text))).metadata();
    assert.notDeepEqual([unsized.width, unsized.height], [1200, 900], "sharp alone rasterizes millimetres at 72 dpi");
    assert.deepEqual([sized.width, sized.height], [1200, 900]);
  }
} finally {
  await browser.close();
  await server.stop(true);
}
console.log(JSON.stringify({ passed: results.filter(row => row.broken).length, observed: results.filter(row => row.inks || row.strokes) }, null, 1));
