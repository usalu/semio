/** 📐️ Compares real Chromium renderer output from mesh and BRep GLBs against analytic screen geometry. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { pixelSized } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/📐️pixel-sized/🟦️.ts";
import { PerspectiveCamera, Vector3 } from "three";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const { projectionCases: reference } = await Bun.file(join(findWorkspaceRoot(), '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/📤️svg-export/🔣️.json')).json();
const out = join(import.meta.dir, "🗑️generated", "occlusion-render-port");
mkdirSync(out, { recursive: true });
const built = await Bun.build({
  entrypoints: [join(import.meta.dir, "drawing-browser-entry.ts")],
  target: "browser",
  external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"],
  define: { "process.env.NODE_ENV": JSON.stringify("production") },
});
if (!built.success) throw new AggregateError(built.logs, "build renderer port");
const bundle = built.outputs[0];
const files = Object.fromEntries(["mesh", "brep", "depth", "wire", "large", "perspective", "reflected"].map(name => ["/" + name + ".glb", Bun.file(join(import.meta.dir, "🗑️generated", "occlusion", name + ".glb"))]));
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === "/entry.js") return new Response(bundle, { headers: { "content-type": "text/javascript" } });
    if (path in files) return new Response(files[path], { headers: { "content-type": "model/gltf-binary" } });
    return new Response("<!doctype html><meta charset=utf-8>", { headers: { "content-type": "text/html" } });
  },
});
let browser;
try {
  const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
  browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
  const page = await browser.newPage();
  await page.goto(server.url.href);
  const close = (actual, expected) => Math.abs(actual - expected) < 0.06;
  const contains = (list, target) => list.some(span => target.every((value, i) => close(span[i], value)) || target.every((value, i) => close(span[(i + 2) % 4], value)));
  const report = {};
  for (const asset of ["mesh", "brep", "depth", "wire", "large", "perspective", "reflected"]) {
    const { visibleEnd: end, hiddenEnd, camera: override } = reference[asset === "large" ? "brep" : asset];
    const camera = { ...reference.camera, ...override };
    if (asset === "perspective") {
      const oracle = new PerspectiveCamera(camera.fov, 1, 0.01, 1000);
      oracle.position.set(...camera.position);
      oracle.up.set(...camera.up);
      oracle.lookAt(...camera.target);
      oracle.updateMatrixWorld(true);
      const projectX = point => new Vector3(...point).project(oracle).x * 64;
      assert.ok(close(projectX([6, 1, 0]), end), "Three projects the rear endpoint to the expected position");
      assert.ok(close(projectX([1, 0, 0]), hiddenEnd), "Three projects the independent front-edge intersection");
    }
    const model = files["/" + asset + ".glb"];
    const data = "data:model/gltf-binary;base64," + Buffer.from(await model.arrayBuffer()).toString("base64");
    const result = await page.evaluate(async ({ asset, data, camera }) => {
      const { iconRenderPort, mountIconPreview } = await import("/entry.js");
      const request = { assetUrl: "/" + asset + ".glb", format: "svg", width: 128, height: 128, camera, autoFit: false,
        lights: { ambientIntensity: 1, ambientColor: "#ffffff", sunAzimuth: 0, sunElevation: 90, sunIntensity: 0, sunColor: "#ffffff" },
        drawing: { fill: false, visibleLines: true, hiddenLines: true, visibleColor: "#2c70e0", hiddenColor: "#ca3a9d" } };
      const render = async change => (await iconRenderPort.render({ ...request, ...change })).svgMarkup;
      const progress = [];
      const full = (await iconRenderPort.render(request, undefined, (completed, total) => progress.push([completed, total]))).svgMarkup;
      const cancellation = new AbortController();
      const cancelled = await iconRenderPort.render(request, cancellation.signal, completed => {
        if (completed === 2) cancellation.abort();
      }).then(() => null, error => error.name);
      const imported = await render({ assetUrl: data });
      const offset = 33_554_432;
      const translatedRequest = {
        camera: { ...camera, position: [offset, ...camera.position.slice(1)], target: [offset, ...camera.target.slice(1)] },
        transform: { position: [offset, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] },
      };
      const translated = await render(translatedRequest);
      const fit = asset === "wire" ? await render({ autoFit: true }) : null;
      const translatedFit = asset === "wire" ? await render({ ...translatedRequest, autoFit: true }) : null;
      const visibleOnly = await render({ drawing: { ...request.drawing, hiddenLines: false } });
      const hiddenOnly = await render({ drawing: { ...request.drawing, visibleLines: false } });
      const fillOnly = await render({ drawing: { fill: true, visibleLines: false, hiddenLines: false } });
      const parser = new DOMParser();
      const segments = data => data.split("M").filter(Boolean).flatMap(chain => {
        const points = [...chain.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map(match => [Number(match[1]), Number(match[2])]);
        if (chain.endsWith("Z")) points.push(points[0]);
        return points.slice(1).map((end, index) => [...points[index], ...end]);
      });
      const decode = svg => {
        const document = parser.parseFromString(svg, "image/svg+xml");
        return Object.fromEntries(["visible-lines", "hidden-lines"].map(id => [id, [...document.querySelectorAll("#" + id + " path")].flatMap(element => segments(element.getAttribute("d")))]));
      };
      let mounted;
      if (asset === "large") {
        const container = document.body.appendChild(document.createElement("section"));
        const preview = await mountIconPreview(container, { ...request, assetUrl: data });
        const image = async previous => {
          const deadline = performance.now() + 10000;
          for (;;) {
            const src = container.querySelector("img")?.src;
            if (src && src !== previous) return { src, markup: await (await fetch(src)).text() };
            if (performance.now() > deadline) throw new Error("Icon preview did not publish: " + container.textContent);
            await new Promise(resolve => requestAnimationFrame(resolve));
          }
        };
        try {
          const before = await image();
          preview.update({ ...request, assetUrl: data, drawing: { ...request.drawing, hiddenLines: false } });
          const after = await image(before.src);
          mounted = { before: decode(before.markup), after: decode(after.markup) };
        } finally {
          preview.close();
          container.remove();
        }
      }
      return { full, imported, visibleOnly, fillOnly, progress, cancelled, split: decode(full), translated: decode(translated), fit: fit && decode(fit), translatedFit: translatedFit && decode(translatedFit), visible: decode(visibleOnly), hidden: decode(hiddenOnly), mounted };
    }, { asset, data, camera });
    assert.deepEqual(result.progress, [[0,4], [1,4], [2,4], [3,4], [4,4]]);
    assert.equal(result.cancelled, "AbortError");
    assert.equal(result.imported, result.full, "host fetch and picker data URL preserve authored geometry");
    if (asset === "wire") {
      assert.deepEqual(result.split["hidden-lines"], []);
      assert.ok(contains(result.split["visible-lines"], [-end, 0, end, 0]));
      assert.equal(result.fit["visible-lines"].length, 1);
      assert.equal(result.translatedFit["visible-lines"].length, 1);
      assert.ok(contains(result.translatedFit["visible-lines"], result.fit["visible-lines"][0]), "automatic fit preserves translated wire");

    } else if (asset === "depth") {
      const extents = spans => [Math.min(...spans.flatMap(span => [span[0], span[2]])), Math.max(...spans.flatMap(span => [span[0], span[2]]))];
      const hidden = extents(result.split["hidden-lines"]);
      assert.ok(close(hidden[0], -hiddenEnd) && close(hidden[1], hiddenEnd), JSON.stringify(hidden));
      const visible = extents(result.split["visible-lines"]);
      assert.ok(close(visible[0], -end) && close(visible[1], end), JSON.stringify(visible));
    } else {
      assert.ok(contains(result.split["visible-lines"], [-end, 0, -hiddenEnd, 0]), JSON.stringify(result.split));
      assert.ok(contains(result.split["visible-lines"], [hiddenEnd, 0, end, 0]), JSON.stringify(result.split));
      assert.ok(contains(result.split["hidden-lines"], [-hiddenEnd, 0, hiddenEnd, 0]), JSON.stringify(result.split));
    }
    for (const layer of ["visible-lines", "hidden-lines"]) {
      assert.equal(result.translated[layer].length, result.split[layer].length, layer);
      for (const segment of result.split[layer]) assert.ok(contains(result.translated[layer], segment), "subject and camera translation preserves " + layer);
    }
    assert.deepEqual(result.visible["hidden-lines"], []);
    assert.deepEqual(result.visible["visible-lines"], result.split["visible-lines"]);
    assert.deepEqual(result.hidden["visible-lines"], []);
    assert.deepEqual(result.hidden["hidden-lines"], result.split["hidden-lines"]);
    if (asset === "large") {
      assert.deepEqual(result.mounted.before, result.split, "mounted React preview preserves both drawing layers");
      assert.deepEqual(result.mounted.after, result.visible, "mounted React preview responds to the hidden layer control");
    }
    if (asset === "brep" || asset === "large") {
      const arc = result.split["visible-lines"].filter(([x0,y0,x1,y1]) => [x0,x1].every(x => x < 0) && [y0,y1].every(y => y < -22));
      assert.ok(arc.length >= 4, "projected analytic arc has bounded subdivisions");
      for (const [x0,y0,x1,y1] of arc) {
        const midpoint = [(x0+x1)/2, (y0+y1)/2];
        assert.ok(Math.abs(Math.hypot(midpoint[0]+32, midpoint[1]+24)-8) <= 0.1251, JSON.stringify(midpoint));
      }
    }
    const fill = await sharp(Buffer.from(pixelSized(result.fillOnly))).ensureAlpha().raw().toBuffer();
    if (asset === "wire") assert.ok(fill.every(channel => channel === 0), "wire-only fill export is blank");
    else assert.ok(fill[(69 * 128 + 64) * 4 + 3] > 200, "front face takes the fill layer");
    assert.equal(fill[(64 * 128 + 29) * 4 + 3], 0, "line outside the occluder cannot leak into face fills");
    for (const key of ["full", "visibleOnly", "fillOnly"]) writeFileSync(join(out, asset + "-" + key + ".svg"), result[key]);
    report[asset] = result.split;
  }
  writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
  console.log("Chromium verified authored mesh lines, BRep trims, projected arc geometry and hidden-layer isolation.");
} finally {
  await browser?.close();
  await server.stop(true);
}
