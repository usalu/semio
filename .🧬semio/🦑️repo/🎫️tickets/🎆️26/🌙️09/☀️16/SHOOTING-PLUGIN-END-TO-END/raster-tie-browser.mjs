/** 🧫️ Counts how often the second of two tilted coplanar quads shows through the first, per depth rank distance. */
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const built = await Bun.build({ entrypoints: [join(import.meta.dir, "raster-tie-entry.ts")], target: "browser" });
if (!built.success) throw new AggregateError(built.logs, "build");
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: (request) => new URL(request.url).pathname === "/entry.js" ? new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } }) : new Response("<!doctype html>", { headers: { "content-type": "text/html" } }) });
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ channel: process.env.CHANNEL ?? "chromium", args: process.argv.slice(2) });
try {
  const page = await browser.newPage();
  await page.goto(server.url.href);
  console.log(await page.evaluate(async () => {
    const { THREE, renderIconSurfaces, fitIconDepth } = await import("/entry.js");
    const rows = [];
    for (const between of [0, 1, 16, 200]) {
      const scene = new THREE.Scene();
      const plane = (color, width, height, segments) => new THREE.Mesh(new THREE.PlaneGeometry(width, height, segments, segments).rotateY(0.7).rotateX(0.4), new THREE.MeshStandardMaterial({ color }));
      scene.add(plane("#ff0000", 6, 6, 1));
      for (let index = 0; index < between; index++) scene.add(new THREE.Mesh(new THREE.PlaneGeometry(1e-3, 1e-3).translate(100, 0, 0), new THREE.MeshStandardMaterial()));
      scene.add(plane("#00ff00", 7, 5, 5), new THREE.AmbientLight("#ffffff", 1));
      const camera = new THREE.OrthographicCamera(-200, 200, 150, -150, 0.1, 10000);
      camera.zoom = 54; camera.position.set(0, 0, 55); camera.updateProjectionMatrix();
      const gl = document.createElement("canvas").getContext("webgl2");
      const info = gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info").UNMASKED_RENDERER_WEBGL);
      const canvas = renderIconSurfaces(scene, camera, 400, 300, false);
      const data = canvas.getContext("2d").getImageData(0, 0, 400, 300).data;
      let red = 0, green = 0;
      for (let offset = 0; offset < data.length; offset += 4) { if (data[offset] > 200 && data[offset + 1] < 50) red++; if (data[offset + 1] > 200 && data[offset] < 50) green++; }
      rows.push(`between ${between}: red ${red} green ${green} ${info}`);
    }
    return rows;
  }));
} finally {
  await browser.close();
  await server.stop(true);
}
