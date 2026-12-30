/** 🤝️ The shaded PNG and the rasterized SVG of one scene show the same surfaces, also where surfaces are coplanar. */
import { describe, expect, test } from "bun:test";
import { join } from "node:path";
import sharp from "sharp";
import { ConeGeometry, CylinderGeometry, SphereGeometry, TorusGeometry } from "three";
import { findWorkspaceRoot } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";
import fixture from "../🧫️fixtures/🤝️raster-agreement/🔣️.json";
import polyhedronCut from "../🧫️fixtures/🤝️raster-agreement/polyhedron-cutter.json";
import sphereSection from "../🧫️fixtures/🤝️raster-agreement/sphere-section.json";
import torusSection from "../🧫️fixtures/🤝️raster-agreement/torus-section.json";
import steepConeSection from "../🧫️fixtures/🤝️raster-agreement/steep-cone-section.json";
import sections from "../🧫️fixtures/🔪️section-cut/🔣️.json";
import exactTorus from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-torus.json";
import sphereCutter from "../🧫️fixtures/🤝️raster-agreement/sphere-cutter.json";
import exactSphere from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";
import cameraDepth from "../🧫️fixtures/🤝️raster-agreement/camera-depth.json";
import exactTetrahedron from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-tetrahedron.json";
import exactCone from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import exactCylinder from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json";
import exactSolid from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import { pixelSized } from "../🧫️fixtures/📐️pixel-sized/🟦️";

type Vector = [number, number, number];
type Image = { data: Buffer; width: number; height: number };

const root = findWorkspaceRoot();

/** 🔄️ Turns a point about the fixture axis (Rodrigues). */
function turned(point: Vector): Vector {
  const { axis, angle } = fixture.rotation;
  const length = Math.hypot(...axis);
  const [x, y, z] = axis.map((value) => value / length) as Vector;
  const dot = x * point[0] + y * point[1] + z * point[2];
  const cross = [y * point[2] - z * point[1], z * point[0] - x * point[2], x * point[1] - y * point[0]];
  return point.map((value, index) => value * Math.cos(angle) + cross[index]! * Math.sin(angle) + [x, y, z][index]! * dot * (1 - Math.cos(angle))) as Vector;
}

/** 🧊️ A GLB with one node, mesh and material per fixture quad, in fixture order. */
function glb(alpha?: number): Uint8Array {
  const quads = alpha === undefined ? fixture.quads : fixture.quads.slice(0, 1);
  const views: { buffer: 0; byteOffset: number; byteLength: number }[] = [];
  const accessors: object[] = [];
  const chunks: Uint8Array[] = [];
  let offset = 0;
  const accessor = (data: Float32Array | Uint16Array, type: "VEC3" | "SCALAR", bounds: object = {}) => {
    const bytes = new Uint8Array(Math.ceil(data.byteLength / 4) * 4);
    bytes.set(new Uint8Array(data.buffer));
    views.push({ buffer: 0, byteOffset: offset, byteLength: data.byteLength });
    chunks.push(bytes);
    offset += bytes.byteLength;
    accessors.push({ bufferView: views.length - 1, componentType: data instanceof Float32Array ? 5126 : 5123, count: data.length / (type === "VEC3" ? 3 : 1), type, ...bounds });
    return accessors.length - 1;
  };
  const meshes = quads.map(({ min, max, height, cells }, material) => {
    const points = Array.from({ length: (cells + 1) ** 2 }, (_, index) => turned([min[0]! + (max[0]! - min[0]!) * ((index % (cells + 1)) / cells), min[1]! + (max[1]! - min[1]!) * (Math.floor(index / (cells + 1)) / cells), height]));
    const indices = Array.from({ length: cells ** 2 }, (_, cell) => {
      const corner = (cell % cells) + Math.floor(cell / cells) * (cells + 1);
      return [corner, corner + 1, corner + cells + 2, corner, corner + cells + 2, corner + cells + 1];
    }).flat();
    const positions = new Float32Array(points.flat());
    const axis = (index: number) => points.map((_, point) => positions[point * 3 + index]!);
    const bounds = { min: [0, 1, 2].map((index) => Math.min(...axis(index))), max: [0, 1, 2].map((index) => Math.max(...axis(index))) };
    return { primitives: [{ attributes: { POSITION: accessor(positions, "VEC3", bounds) }, indices: accessor(new Uint16Array(indices), "SCALAR"), material }] };
  });
  const materials = quads.map(({ name, color }) => ({ name, alphaMode: alpha === undefined ? "OPAQUE" : "BLEND", pbrMetallicRoughness: { baseColorFactor: [...color, alpha ?? 1], metallicFactor: 0 } }));
  return packGlb({ asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: meshes.map((_, index) => index) }], nodes: meshes.map((_, mesh) => ({ mesh })), meshes, materials, accessors, bufferViews: views, buffers: [{ byteLength: offset }] }, chunks, offset);
}

function packGlb(document: object, chunks: readonly Uint8Array[], offset: number): Uint8Array {
  const json = JSON.stringify(document);
  const header = new TextEncoder().encode(json.padEnd(Math.ceil(json.length / 4) * 4, " "));
  const bytes = new Uint8Array(28 + header.length + offset);
  const view = new DataView(bytes.buffer);
  [0x46546c67, 2, bytes.length, header.length, 0x4e4f534a].forEach((value, index) => view.setUint32(index * 4, value, true));
  bytes.set(header, 20);
  view.setUint32(20 + header.length, offset, true);
  view.setUint32(24 + header.length, 0x004e4942, true);
  chunks.reduce((at, chunk) => (bytes.set(chunk, at), at + chunk.length), 28 + header.length);
  return bytes;
}

function boxGlb(half: Vector, exact = false, horizontalScale = 1): Uint8Array {
  const [x, y, z] = half;
  const corners = exact
    ? exactSolid.vertices.flatMap(({ position: [x, y, z] }) => [x! * horizontalScale, y!, z!])
    : [-x,-y,-z, x,-y,-z, x,y,-z, -x,y,-z, -x,-y,z, x,-y,z, x,y,z, -x,y,z];
  const triangles = [0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,3,7,6,3,6,2,0,4,7,0,7,3,1,2,6,1,6,5];
  const positions = Float32Array.from(triangles.flatMap((index) => corners.slice(3 * index, 3 * index + 3)));
  return triangleGlb(positions, exact ? [0,0,0] : [-x,-y,-z], exact ? [horizontalScale,1,1] : half, exact ? exactSolid : undefined);
}

function triangleGlb(positions: Float32Array, min: Vector, max: Vector, exact?: object, look?: { layer: string; color: number[] }): Uint8Array {
  const payload = exact ? new TextEncoder().encode(JSON.stringify(exact)) : new Uint8Array();
  const views = [{ buffer: 0, byteLength: positions.byteLength }, ...(exact ? [{ buffer: 0, byteOffset: positions.byteLength, byteLength: payload.length }] : [])];
  const length = positions.byteLength + payload.length;
  const padded = Math.ceil(length / 4) * 4;
  return packGlb({
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0, ...(look ? { extras: { layer: look.layer } } : {}) }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, ...(look ? { material: 0 } : {}) }] }],
    ...(look ? { materials: [{ pbrMetallicRoughness: { baseColorFactor: look.color, metallicFactor: 0, roughnessFactor: 1 } }] } : {}),
    accessors: [{ bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min, max }],
    bufferViews: views, buffers: [{ byteLength: length }],
    ...(exact ? { extensionsUsed: ["SEMIO_brep"], extensions: { SEMIO_brep: { bufferView: 1 } } } : {}),
  }, [new Uint8Array(positions.buffer), payload, new Uint8Array(padded - length)], padded);
}

function cylinderGlb(): Uint8Array {
  const indexed = new CylinderGeometry(1, 1, 2, 8).rotateX(Math.PI / 2).translate(0, 0, 1);
  const triangles = indexed.toNonIndexed();
  const positions = Float32Array.from(triangles.getAttribute("position").array);
  indexed.dispose();
  triangles.dispose();
  return triangleGlb(positions, [-1,-1,0], [1,1,2], exactCylinder);
}

function coneGlb(exact = true): Uint8Array {
  const indexed = new ConeGeometry(1, 2, 8).rotateX(Math.PI / 2).translate(0, 0, 1);
  const triangles = indexed.toNonIndexed();
  const positions = Float32Array.from(triangles.getAttribute("position").array);
  indexed.dispose();
  triangles.dispose();
  return triangleGlb(positions, [-1,-1,0], [1,1,2], exact ? exactCone : undefined);
}

function torusGlb(exact = true): Uint8Array {
  const indexed = new TorusGeometry(2, 0.5, 12, 8), triangles = indexed.toNonIndexed();
  const positions = Float32Array.from(triangles.getAttribute("position").array);
  indexed.dispose();
  triangles.dispose();
  return triangleGlb(positions, [-2.5,-2.5,-0.5], [2.5,2.5,0.5], exact ? exactTorus : undefined);
}

function sphereGlb(exact = true, look?: { layer: string; color: number[] }): Uint8Array {
  const indexed = new SphereGeometry(1, 8, 4), triangles = indexed.toNonIndexed();
  const positions = Float32Array.from(triangles.getAttribute("position").array);
  indexed.dispose();
  triangles.dispose();
  return triangleGlb(positions, [-1,-1,-1], [1,1,1], exact ? exactSphere : undefined, look);
}

function tetrahedronGlb(perturbed = false): Uint8Array {
  const mesh = exactTetrahedron.faces.flatMap(({ outer }) => exactTetrahedron.loops[outer]!.coedges.flatMap(({ edge, forward }) => {
    const { start, end } = exactTetrahedron.edges[edge]!;
    const index = forward ? start : end;
    const [x, y, z] = exactTetrahedron.vertices[index]!.position;
    return [perturbed && x === 3 ? 2.98 : x!, y!, z!];
  }));
  return triangleGlb(Float32Array.from(mesh), [0, 0, 0], [perturbed ? 2.98 : 3, 2, 2], exactTetrahedron);
}

/** 🔪️ The section cases of the shared fixture, each on the first fixture model. */
const cuts = new Map(sections.agreement.map((cut) => [`section-${cut.name}`, cut]));

/** 🖼️ Shaded SVG and PNG of every scene and section through the React render port in Chromium. */
async function render() {
  const built = await Bun.build({ entrypoints: [join(import.meta.dir, "🌐️entry.ts")], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production") } });
  if (!built.success) throw new AggregateError(built.logs, "build renderer port");
  const scenes = new Map<string, Uint8Array | Blob>([["quads", glb()], ...fixture.models.map((path, index): [string, Blob] => [`model-${index}`, Bun.file(join(root, path))])]);
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const path = new URL(request.url).pathname;
      if (path === "/bounds.glb") {
        const triangle = [-1, 0, -1, 1, 0, -1, 0, 0, 1];
        const positions = Float32Array.from({ length: cameraDepth.boundsVertices * 3 }, (_, index) => triangle[index % triangle.length]!);
        return new Response(triangleGlb(positions, [-1, 0, -1], [1, 0, 1]));
      }
      if (path === "/entry.js") return new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } });
      if (path === "/tetrahedron.glb") return new Response(tetrahedronGlb());
      if (path === "/invalid-tetrahedron.glb") return new Response(tetrahedronGlb(true));
      if (path === "/sphere.glb") return new Response(sphereGlb());
      if (path === "/sphere-stock.glb") return new Response(sphereGlb(true, { layer: "Sphere stock", color: sphereCutter.stockColor }));
      if (path === "/sphere-cutter.glb") return new Response(sphereGlb(true, { layer: "Sphere cutter", color: sphereCutter.cutterColor }));
      if (path === "/faceted-sphere.glb") return new Response(sphereGlb(false));
      if (path === "/torus.glb") return new Response(torusGlb());
      if (path === "/faceted-torus.glb") return new Response(torusGlb(false));
      if (path === "/cone.glb") return new Response(coneGlb());
      if (path === "/faceted-cone.glb") return new Response(coneGlb(false));
      if (path === "/cylinder.glb") return new Response(cylinderGlb());
      if (path === "/exact.glb") return new Response(boxGlb([0.5, 0.5, 0.5], true));
      if (path === "/inconsistent-box.glb") return new Response(boxGlb([0.5, 0.5, 0.5], true, 0.7));
      if (path === "/stock.glb") return new Response(boxGlb(fixture.throughCut.stock as Vector));
      if (path === "/tool.glb") return new Response(boxGlb(fixture.throughCut.tool as Vector));
      if (path === "/glass.glb") return new Response(glb(fixture.authoredTransparency.alpha));
      const scene = scenes.get(path.slice(1, -4));
      return scene ? new Response(scene) : new Response("<!doctype html><meta charset=utf-8>", { headers: { "content-type": "text/html" } });
    },
  });
  const browser = await launchChromium({});
  try {
    const page = await browser.newPage();
    await page.goto(server.url.href);
    const images = new Map<string, { svg: Image; png: Image }>();
    for (const name of [...scenes.keys(), ...cuts.keys()]) {
      const shot: Partial<{ svg: Image; png: Image }> = {};
      for (const format of ["svg", "png"] as const) {
        const result = await page.evaluate(async ({ name, format, cut }) => {
          const { iconRenderPort } = await import("/entry.js" as string);
          return iconRenderPort.render({
            assetUrl: cut ? "/model-0.glb" : `/${name}.glb`, section: cut?.section, format, width: 800, height: 600, fit: { enabled: true, padding: 1.02 }, background: "#ffffff",
            camera: { position: cut?.position ?? (name === "quads" ? [0, -40, 0] : [30, 25, 40]), target: [0, 0, 0], up: cut?.up ?? (name === "quads" ? [0, 0, 1] : [0, 1, 0]), zoom: 1, projection: "orthographic" },
            lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 0.8, sunColor: "#ffffff" },
            drawing: { background: true, fill: true, visibleLines: false, hiddenLines: false, outlineLines: false },
          });
        }, { name, format, cut: cuts.get(name) });
        const bytes = format === "png" ? Buffer.from(result.dataUrl.split(",")[1], "base64") : Buffer.from(pixelSized(result.svgMarkup));
        const { data, info } = await sharp(bytes).flatten({ background: "#ffffff" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
        shot[format] = { data, width: info.width, height: info.height };
      }
      images.set(name, shot as { svg: Image; png: Image });
    }
    const rasters = await page.evaluate(async ({ shot }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        assetUrl: "/quads.glb", format: "png" as const, width: shot[0]!, height: shot[1]!,
        camera: { position: [0, -40, 0] as const, target: [0, 0, 0] as const, zoom: 1, projection: "orthographic" as const },
        fit: { enabled: true }, background: "#ffffff",
      };
      const full = await iconRenderPort.render(request);
      const preview = await iconRenderPort.render(request, undefined, undefined, { rasterPreview: true });
      return { full: full.dataUrl, preview: preview.dataUrl };
    }, fixture.rasterPreview);
    const glass = await page.evaluate(async (finish) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      return (await iconRenderPort.render({
        assetUrl: "/glass.glb", format: "png", width: 96, height: 96, fit: { enabled: true },
        material: { color: finish },
        camera: { position: [0, -40, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 1, projection: "orthographic" },
        drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
      })).dataUrl;
    }, fixture.authoredTransparency.finish);
    const cut = await page.evaluate(async ([width, height]) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        sources: [{ id: "stock", assetUrl: "/stock.glb" }, { id: "tool", assetUrl: "/tool.glb", role: "cutter" }],
        width, height, format: "png",
        camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
        drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
      };
      const full = await iconRenderPort.render(request);
      const preview = await iconRenderPort.render(request, undefined, undefined, { rasterPreview: true });
      return [full.dataUrl, preview.dataUrl];
    }, fixture.throughCut.shot);
    const pocket = await page.evaluate(async ({ shot: [width, height], translation, stockOpacity, cutterOpacities }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const outputs: { svg: string; png: string; preview: string }[] = [];
      for (const opacity of cutterOpacities) {
        const request = {
          sources: [
            { id: "stock", assetUrl: "/stock.glb", opacity: stockOpacity },
            { id: "tool", assetUrl: "/tool.glb", role: "cutter", opacity,
              transform: { position: translation, rotation: [0, 0, 0, 1], scale: [1, 1, 1] } },
          ],
          width, height,
          camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
          drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
        };
        const svg = await iconRenderPort.render({ ...request, format: "svg" });
        const png = await iconRenderPort.render({ ...request, format: "png" });
        const preview = await iconRenderPort.render({ ...request, format: "png" }, undefined, undefined, { rasterPreview: true });
        outputs.push({ svg: svg.svgMarkup, png: png.dataUrl, preview: preview.dataUrl });
      }
      return outputs;
    }, { shot: fixture.throughCut.shot, ...fixture.cutterOpacity });
    const exact = await page.evaluate(async () => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        assetUrl: "/exact.glb", width: 120, height: 100, fit: { enabled: true },
        camera: { projection: "orthographic", position: [3, -5, 3], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
        drawing: { background: false, hiddenLines: true },
      };
      const svg = await iconRenderPort.render({ ...request, format: "svg" });
      const png = await iconRenderPort.render({ ...request, format: "png" }, undefined, undefined, { rasterPreview: true });
      const art = new DOMParser().parseFromString(svg.svgMarkup, "image/svg+xml");
      return { png: png.dataUrl, edges: art.querySelectorAll("#visible-lines path, #hidden-lines path").length };
    });
    const analytic = await page.evaluate(async ({ shot: [width, height], offset, zoom }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        assetUrl: "/cylinder.glb", width, height, format: "png",
        camera: { projection: "orthographic", position: [10, -1, 0], target: [0, -1, 0], up: [0, 0, 1], zoom },
        section: { origin: [offset, 0, 0], normal: [1, 0, 0], hatch: "solid" },
        drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
      };
      const full = await iconRenderPort.render(request);
      const preview = await iconRenderPort.render(request, undefined, undefined, { rasterPreview: true });
      return [full.dataUrl, preview.dataUrl];
    }, fixture.analyticSection);
    const boxCut = await page.evaluate(async ({ shot: [width, height], translation, scale, zoom, analyticCutter, curveBroadPhase }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        width, height,
        camera: { projection: "orthographic", position: [0.5, -12, 0.5], target: translation, up: [0, 0, 1], zoom },
        drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
      };
      const withStock = (assetUrl: string) => [
        { id: "stock", assetUrl },
        { id: "tool", assetUrl: "/tool.glb", role: "cutter", transform: { position: translation, rotation: [0, 0, 0, 1], scale } },
      ];
      const sources = withStock("/exact.glb");
      const svg = await iconRenderPort.render({ ...request, sources, format: "svg" });
      const dual = await iconRenderPort.render({
        ...request, format: "svg", sources: [
          sources[0],
          { id: "tool", assetUrl: "/exact.glb", role: "cutter", transform: { ...analyticCutter, rotation: [0, 0, 0, 1] } },
        ],
      });
      const full = await iconRenderPort.render({ ...request, sources, format: "png" });
      const preview = await iconRenderPort.render({ ...request, sources, format: "png" }, undefined, undefined, { rasterPreview: true });
      const refusal = async (sources: ReturnType<typeof withStock>) => {
        try {
          await iconRenderPort.render({ ...request, sources, format: "svg" });
          return "";
        } catch (error) {
          return String(error);
        }
      };
      const { turn, toolScale, toolX } = curveBroadPhase;
      const rotated = (x: number) => refusal([
        { id: "stock", assetUrl: "/cylinder.glb", transform: { position: [0, 0, 0], rotation: [0, Math.sin(turn / 2), 0, Math.cos(turn / 2)], scale: [1, 1, 1] } },
        { id: "tool", assetUrl: "/tool.glb", role: "cutter", transform: { position: [x, -1, 0], rotation: [0, 0, 0, 1], scale: toolScale } },
      ]);
      return {
        svg: [svg.svgMarkup, dual.svgMarkup], png: [full.dataUrl, preview.dataUrl],
        invalid: await refusal(withStock("/inconsistent-box.glb")), curved: await refusal(withStock("/cylinder.glb")),
        silhouette: await rotated(toolX[0]!), separated: await rotated(toolX[1]!),
      };
    }, { ...fixture.analyticBoxCut, curveBroadPhase: fixture.curveBroadPhase });
    const coneCap = await page.evaluate(async ({ shot: [width, height], zoom, steep }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        assetUrl: "/cone.glb", width, height, format: "png",
        camera: { projection: "orthographic", position: [0, 10, 0], target: [0, -1, 0], up: [0, 0, 1], zoom },
        section: { origin: [0, -1, 0], normal: [0, 1, 0], hatch: "solid" },
        drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false, sectionWidth: 0.1 },
      };
      const steepRequest = {
        ...request,
        camera: { ...request.camera, position: [10, -1, 0], target: [steep.offset, -1, 0] },
        section: { ...request.section, origin: [steep.offset, 0, 0], normal: [1, 0, 0] },
        drawing: { ...request.drawing, fill: false },
      };
      return {
        full: (await iconRenderPort.render(request)).dataUrl,
        preview: (await iconRenderPort.render(request, undefined, undefined, { rasterPreview: true })).dataUrl,
        separated: (await iconRenderPort.render({
          ...request, assetUrl: undefined, sources: [
            { id: "cone", assetUrl: request.assetUrl },
            { id: "remote-tool", assetUrl: "/tool.glb", role: "cutter", transform: { position: [10, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] } },
          ],
        })).dataUrl,
        steep: (await iconRenderPort.render(steepRequest)).dataUrl,
        steepPreview: (await iconRenderPort.render(steepRequest, undefined, undefined, { rasterPreview: true })).dataUrl,
        steepFaceted: (await iconRenderPort.render({ ...steepRequest, assetUrl: "/faceted-cone.glb" })).dataUrl,
        faceted: (await iconRenderPort.render({ ...request, assetUrl: "/faceted-cone.glb" })).dataUrl,
      };
    }, { ...fixture.analyticConeSection, steep: steepConeSection });
    const torusCap = await page.evaluate(async ({ shot: [width, height], zoom, connected: { offset }, oblique }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        assetUrl: "/torus.glb", width, height, format: "png",
        camera: { projection: "orthographic", position: [0, 10, 0], target: [0, 0, 0], up: [0, 0, 1], zoom },
        section: { origin: [0, 0, 0], normal: [0, 1, 0], hatch: "solid" },
        drawing: { background: false, fill: false, visibleLines: false, hiddenLines: false, outlineLines: false, sectionWidth: 0.1 },
      };
      const meridian = { ...request, camera: { ...request.camera, position: [10, 0, 0] }, section: { ...request.section, normal: [1, 0, 0] } };
      const joined = { ...meridian, camera: { ...meridian.camera, target: [offset, 0, 0] }, section: { ...meridian.section, origin: [offset, 0, 0] } };
      const { radial, axial, angle } = oblique;
      const normal = [radial * Math.cos(angle), -axial, radial * Math.sin(angle)];
      const tilted = {
        ...request,
        camera: { ...request.camera, position: normal.map(at => at * 10), up: [-Math.sin(angle), 0, Math.cos(angle)] },
        section: { ...request.section, normal },
      };
      return {
        full: (await iconRenderPort.render(request)).dataUrl,
        preview: (await iconRenderPort.render(request, undefined, undefined, { rasterPreview: true })).dataUrl,
        faceted: (await iconRenderPort.render({ ...request, assetUrl: "/faceted-torus.glb" })).dataUrl,
        meridian: (await iconRenderPort.render(meridian)).dataUrl,
        meridianPreview: (await iconRenderPort.render(meridian, undefined, undefined, { rasterPreview: true })).dataUrl,
        connected: (await iconRenderPort.render(joined)).dataUrl,
        connectedPreview: (await iconRenderPort.render(joined, undefined, undefined, { rasterPreview: true })).dataUrl,
        connectedFaceted: (await iconRenderPort.render({ ...joined, assetUrl: "/faceted-torus.glb" })).dataUrl,
        tilted: (await iconRenderPort.render(tilted)).dataUrl,
        tiltedPreview: (await iconRenderPort.render(tilted, undefined, undefined, { rasterPreview: true })).dataUrl,
        tiltedFaceted: (await iconRenderPort.render({ ...tilted, assetUrl: "/faceted-torus.glb" })).dataUrl,
        separated: (await iconRenderPort.render({
          ...request, assetUrl: undefined,
          sources: [
            { id: "torus", assetUrl: request.assetUrl },
            { id: "remote-tool", assetUrl: "/tool.glb", role: "cutter", transform: { position: [12, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] } },
          ],
        })).dataUrl,
      };
    }, torusSection);
    const sphereCap = await page.evaluate(async ({ shot: [width, height], zoom }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        assetUrl: "/sphere.glb", width, height, format: "png",
        camera: { projection: "orthographic", position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], zoom },
        section: { origin: [0, 0, 0], normal: [0, 0, 1], hatch: "solid" },
        drawing: { background: false, fill: false, visibleLines: false, hiddenLines: false, outlineLines: false, sectionWidth: 0.1 },
      };
      return {
        full: (await iconRenderPort.render(request)).dataUrl,
        preview: (await iconRenderPort.render(request, undefined, undefined, { rasterPreview: true })).dataUrl,
        faceted: (await iconRenderPort.render({ ...request, assetUrl: "/faceted-sphere.glb" })).dataUrl,
      };
    }, sphereSection);
    const convex = await page.evaluate(async ({ shot: [width, height], zoom, sectionOrigin, sectionNormal }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const request = {
        width, height,
        camera: { projection: "orthographic", position: [1, -10, 0.8], target: [1, 0, 0.8], up: [0, 0, 1], zoom },
        drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
      };
      const transform = (position: number[], scale: number[]) => ({ position, scale, rotation: [0, 0, 0, 1] });
      const subject = (assetUrl: string) => [
        { id: "tetrahedron", assetUrl },
        { id: "box", assetUrl: "/stock.glb", role: "cutter", transform: transform([2.5, -1, 1], [0.5, 2, 2]) },
      ];
      const cutter = [
        { id: "stock", assetUrl: "/stock.glb", transform: transform([1, -0.6, 0.8], [1, 0.1, 1]) },
        { id: "tetrahedron", assetUrl: "/tetrahedron.glb", role: "cutter" },
      ];
      const subjectSvg = await iconRenderPort.render({ ...request, sources: subject("/tetrahedron.glb"), format: "svg" });
      const subjectPng = await iconRenderPort.render({ ...request, sources: subject("/tetrahedron.glb"), format: "png" }, undefined, undefined, { rasterPreview: true });
      const cutterSvg = await iconRenderPort.render({ ...request, sources: cutter, format: "svg" });
      const cutterPng = await iconRenderPort.render({ ...request, sources: cutter, format: "png" });
      const section = {
        ...request, assetUrl: "/tetrahedron.glb",
        camera: { ...request.camera, position: [1, -0.75, 10], target: [1, -0.75, 0], up: [0, 1, 0] },
        section: { origin: sectionOrigin, normal: sectionNormal, hatch: "solid" },
        drawing: { ...request.drawing, fill: false, sectionWidth: 0.1 },
      };
      const sectionSvg = await iconRenderPort.render({ ...section, format: "svg" });
      const sectionPng = await iconRenderPort.render({ ...section, format: "png" }, undefined, undefined, { rasterPreview: true });
      let invalid = "";
      try {
        await iconRenderPort.render({ ...request, sources: subject("/invalid-tetrahedron.glb"), format: "svg" });
      } catch (error) {
        invalid = String(error);
      }
      return { subject: [subjectSvg.svgMarkup, subjectPng.dataUrl], cutter: [cutterSvg.svgMarkup, cutterPng.dataUrl], section: [sectionSvg.svgMarkup, sectionPng.dataUrl], invalid };
    }, polyhedronCut);
    const range = await page.evaluate(async ({ shot: [width, height], depths }) => {
      const { iconRenderPort, TestMesh } = await import("/entry.js" as string);
      const samples: { url: string; scans: number }[] = [];
      const prototype = TestMesh.prototype as typeof import("three").Mesh.prototype;
      const original = prototype.getVertexPosition;
      let scans = 0;
      prototype.getVertexPosition = function (index, target) {
        scans++;
        return original.call(this, index, target);
      };
      try {
        for (const projection of ["orthographic", "perspective"]) for (const depth of depths) {
          const scale = projection === "perspective" ? depth / depths[0]! : 1;
          const request = {
            width, height, format: "png", assetUrl: "/stock.glb",
            camera: { projection, position: [0, -depth, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: projection === "orthographic" ? 20 : 1, fov: 50 },
            transform: { position: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [scale, scale, scale] },
            drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
          };
          scans = 0;
          const { dataUrl: url } = await iconRenderPort.render(request, undefined, undefined, { rasterPreview: true });
          samples.push({ url, scans });
        }
      } finally {
        prototype.getVertexPosition = original;
      }
      return samples;
    }, cameraDepth);
    const boundsCancellation = await page.evaluate(async (formats) => {
      const { iconRenderPort, TestMesh } = await import("/entry.js" as string);
      const prototype = TestMesh.prototype as typeof import("three").Mesh.prototype;
      const original = prototype.getVertexPosition;
      const outcomes: { visits: number; aborted: boolean; retried: number }[] = [];
      for (const format of formats) {
        const cancel = new AbortController();
        const request = {
          assetUrl: `/bounds.glb?format=${format}`, width: 128, height: 128, format,
          fit: { enabled: format === "svg" },
          camera: { projection: "orthographic", position: [0, -10, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
          drawing: { background: false, fill: format === "png", visibleLines: false, hiddenLines: false, outlineLines: false },
        };
        let visits = 0, aborted = false, retried = 0;
        prototype.getVertexPosition = function (index, target) {
          if (++visits === 1) {
            setTimeout(() => cancel.abort(), 0);
            const ready = performance.now() + 8;
            while (performance.now() < ready) {}
          }
          return original.call(this, index, target);
        };
        try {
          try {
            await iconRenderPort.render(request, cancel.signal);
          } catch (error) {
            if (error !== cancel.signal.reason) throw error;
            aborted = true;
          }
          prototype.getVertexPosition = function (index, target) {
            retried++;
            return original.call(this, index, target);
          };
          await iconRenderPort.render(request);
          outcomes.push({ visits, aborted, retried });
        } finally {
          prototype.getVertexPosition = original;
        }
      }
      return outcomes;
    }, cameraDepth.boundsFormats);
    const sphereCut = await page.evaluate(async ({ shot: [width, height], stockCenter, cutterCenter, separatedCenter, zoom }) => {
      const { iconRenderPort } = await import("/entry.js" as string);
      const transform = (position: number[]) => ({ position, scale: [1, 1, 1], rotation: [0, 0, 0, 1] });
      const request = {
        width, height,
        sources: [
          { id: "stock", assetUrl: "/sphere-stock.glb", transform: transform(stockCenter) },
          { id: "tool", assetUrl: "/sphere-cutter.glb", transform: transform(cutterCenter), role: "cutter" },
        ],
        camera: { projection: "orthographic", position: [10, 0, 0], target: [0, 0, 0], up: [0, 0, 1], zoom },
        drawing: { background: false, visibleLines: false, hiddenLines: false, outlineLines: false },
      };
      const linework = await iconRenderPort.render({
        ...request, format: "svg", drawing: { ...request.drawing, fill: false, visibleLines: true, visibleColor: "#111111" },
      });
      const element = document.createElement("div");
      element.innerHTML = linework.svgMarkup;
      document.body.append(element);
      const rim = Array.from(element.querySelectorAll<SVGPathElement>('#visible-lines [data-layer="Sphere cutter"] path'), path => {
        const { x, y, width, height } = path.getBBox();
        return [x, y, x + width, y + height];
      });
      element.remove();
      const svg = async (sources = request.sources) => (await iconRenderPort.render({ ...request, format: "svg", sources })).svgMarkup;
      const at = (position: number[]) => [request.sources[0]!, { ...request.sources[1]!, transform: transform(position) }];
      const sectioned = {
        ...request, format: "svg",
        camera: { ...request.camera, position: [0, 0, 10], up: [0, 1, 0] },
        section: { origin: [0, 0, 0], normal: [0, 0, 1], hatch: "solid" },
        drawing: { ...request.drawing, fill: false, sectionWidth: 0.1 },
      };
      return {
        rim,
        png: (await iconRenderPort.render({ ...request, format: "png" }, undefined, undefined, { rasterPreview: true })).dataUrl,
        perspective: await iconRenderPort.render({ ...request, format: "png", camera: { ...request.camera, projection: "perspective", zoom: 2, fov: 40 } }, undefined, undefined, { rasterPreview: true }),
        svg: await svg(),
        section: (await iconRenderPort.render(sectioned)).svgMarkup,
        stock: await svg(request.sources.slice(0, 1)),
        separated: await svg(at(separatedCenter)),
        coincident: await svg(at(stockCenter)),
      };
    }, sphereCutter);
    return { images, rasters, glass, cut, pocket, exact, analytic, boxCut, coneCap, torusCap, sphereCap, convex, range, boundsCancellation, sphereCut };
  } finally {
    await browser.close();
    await server.stop(true);
  }
}

const pixel = ({ data, width }: Image, x: number, y: number) => [0, 1, 2].map((channel) => data[(y * width + x) * 3 + channel]!);

/** 🔬️ Share of painted pixels inside flat areas of both images, so away from edges, whose colours differ. */
function differingShare(svg: Image, png: Image): { compared: number; share: number } {
  const flat = (image: Image, x: number, y: number) => {
    const centre = pixel(image, x, y);
    return [-2, -1, 0, 1, 2].every((dy) => [-2, -1, 0, 1, 2].every((dx) => pixel(image, x + dx, y + dy).every((value, channel) => Math.abs(value - centre[channel]!) <= 3)));
  };
  let compared = 0, differing = 0;
  for (let y = 2; y < svg.height - 2; y++) {
    for (let x = 2; x < svg.width - 2; x++) {
      if (pixel(svg, x, y).every((value) => value === 255) || !flat(svg, x, y) || !flat(png, x, y)) continue;
      compared++;
      const other = pixel(png, x, y);
      if (pixel(svg, x, y).some((value, channel) => Math.abs(value - other[channel]!) > fixture.channelTolerance)) differing++;
    }
  }
  return { compared, share: differing / compared };
}

/** 📊️ Share of the painted pixels per quad, told apart by the dominant channel. */
function visibleShares(image: Image): Record<string, number> {
  const counts = fixture.quads.map(() => 0);
  for (let y = 0; y < image.height; y++) {
    for (let x = 0; x < image.width; x++) {
      const colour = pixel(image, x, y);
      const quad = fixture.quads.findIndex(({ color }) => colour.every((value, channel) => (color[channel] ? value > 60 : value < 40)));
      if (quad >= 0) counts[quad]!++;
    }
  }
  const total = counts.reduce((sum, count) => sum + count, 0);
  return Object.fromEntries(fixture.quads.map(({ name }, index) => [name, counts[index]! / total]));
}

describe("shaded PNG and SVG agreement", () => {
  const shots = render();

  test("surfaces of equal depth show in document order in both, and a thin nearer layer stays in front", async () => {
    const { svg, png } = (await shots).images.get("quads")!;
    for (const image of [svg, png]) {
      const shares = visibleShares(image);
      for (const [name, expected] of Object.entries(fixture.visibleShares)) expect(Math.abs(shares[name]! - expected), name).toBeLessThan(fixture.shareTolerance);
    }
  }, 180_000);

  test("flat areas of PNG and SVG agree for the coplanar quads, the house and its sections", async () => {
    for (const [name, { svg, png }] of (await shots).images) {
      const { compared, share } = differingShare(svg, png);
      expect(compared, name).toBeGreaterThan(5_000);
      expect(share, name).toBeLessThan(fixture.differingShare);
    }
  }, 180_000);

  test("raster previews preserve the shot framing and exports retain their requested size", async () => {
    const { rasters } = await shots;
    const decode = (url: string) => sharp(Buffer.from(url.slice(url.indexOf(",") + 1), "base64"));
    const full = decode(rasters.full);
    const preview = decode(rasters.preview);
    const dimensions = async (image: ReturnType<typeof sharp>) => {
      const { width, height } = await image.metadata();
      return [width, height];
    };
    expect(await dimensions(full)).toEqual(fixture.rasterPreview.shot);
    expect(await dimensions(preview)).toEqual(fixture.rasterPreview.preview);
    const [width, height] = fixture.rasterPreview.preview as [number, number];
    const [reference, actual] = await Promise.all([full.resize(width, height), preview].map(image => image.removeAlpha().raw().toBuffer()));
    const { compared, share } = differingShare({ data: reference, width, height }, { data: actual, width, height });
    expect(compared).toBeGreaterThan(5_000);
    expect(share).toBeLessThan(fixture.differingShare);
  }, 180_000);

  test("a finish override preserves authored glTF transparency in the WebGL export", async () => {
    const { glass } = await shots;
    const png = Buffer.from(glass.slice(glass.indexOf(",") + 1), "base64");
    const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect(data[3]).toBe(0);
    const centre = (Math.floor(info.height / 2) * info.width + Math.floor(info.width / 2)) * info.channels;
    expect(Math.abs(data[centre + 3]! - fixture.authoredTransparency.alphaByte)).toBeLessThanOrEqual(1);
  }, 180_000);

  test("WebGL preview and export agree on a through-cut", async () => {
    for (const url of (await shots).cut) {
      const png = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
      const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual(fixture.throughCut.shot);
      for (const [x, y, expected] of fixture.throughCut.samples) {
        expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(expected);
      }
    }
  }, 180_000);

  test("a pocket inherits cutter and stock opacity after a cached cut is restyled", async () => {
    const { cutterOpacities, stockOpacity, pocketSample, stockSample } = fixture.cutterOpacity;
    for (const [{ svg, png, preview }, cutterOpacity] of (await shots).pocket.map((image, index) => [image, cutterOpacities[index]!] as const)) {
      for (const bytes of [Buffer.from(pixelSized(svg)), ...[png, preview].map(url => Buffer.from(url.split(",")[1]!, "base64"))]) {
        const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
        const alpha = ([x, y]: readonly number[]) => data[(y! * info.width + x!) * info.channels + 3]!;
        expect(Math.abs(alpha(pocketSample) - Math.round(stockOpacity * cutterOpacity * 255))).toBeLessThanOrEqual(1);
        expect(Math.abs(alpha(stockSample) - Math.round(stockOpacity * 255))).toBeLessThanOrEqual(1);
      }
    }
  }, 180_000);

  test("Chromium previews an analytic solid GLB in vector and WebGL modes", async () => {
    const { exact } = await shots;
    expect(exact.edges).toBeGreaterThan(1);
    const png = Buffer.from(exact.png.slice(exact.png.indexOf(",") + 1), "base64");
    const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height]).toEqual([120, 100]);
    expect(data[(50 * info.width + 60) * info.channels + 3]).toBe(255);
    expect(data[3]).toBe(0);
  }, 180_000);

  test("a verified analytic box cuts through SVG and WebGL preview and export", async () => {
    const { boxCut } = await shots;
    for (const bytes of [...boxCut.svg.map(markup => Buffer.from(pixelSized(markup))), ...boxCut.png.map(url => Buffer.from(url.split(",")[1]!, "base64"))]) {
      const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual(fixture.analyticBoxCut.shot);
      for (const [x, y, expected] of fixture.analyticBoxCut.samples) {
        expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(expected);
      }
    }
    expect(boxCut.invalid).toContain("match its analytic box");
    expect(boxCut.curved).toContain("require native solid topology");
    expect(boxCut.silhouette).toContain("require native solid topology");
    expect(boxCut.separated).toBe("");
  }, 180_000);

  test("cold auto-fit and raster depth bounds can be cancelled and retried", async () => {
    const { boundsCancellation } = await shots;
    expect(boundsCancellation).toHaveLength(cameraDepth.boundsFormats.length);
    for (const { aborted, visits, retried } of boundsCancellation) {
      expect(aborted).toBe(true);
      expect(visits).toBeGreaterThan(0);
      expect(visits).toBeLessThan(cameraDepth.boundsVertices);
      expect(retried).toBe(cameraDepth.boundsVertices);
    }
  }, 180_000);

  test("manual orthographic and perspective previews reach the authored camera target", async () => {
    const { range } = await shots;
    expect(range).toHaveLength(4);
    expect(range[0]!.scans).toBeGreaterThan(0);
    expect(range[1]!.scans).toBe(0);
    expect(range[2]!.scans).toBe(0);
    expect(range[3]!.scans).toBeGreaterThan(0);
    for (const { url } of range) {
      const bytes = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
      const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual(cameraDepth.shot);
      for (const [x, y, alpha] of cameraDepth.alpha) expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(alpha);
    }
  }, 180_000);

  test("verified overlapping spheres show the cutter material on the inward curved cavity", async () => {
    const { sphereCut } = await shots;
    expect(sphereCut.svg).toContain('data-layer="Sphere cutter"');
    expect(sphereCut.rim.length).toBeGreaterThan(0);
    expect(sphereCut.separated).toBe(sphereCut.stock);
    expect(sphereCut.coincident).not.toContain('id="fills"');
    expect(sphereCut.section).toContain('id="section-fills"');
    const section = await sharp(Buffer.from(pixelSized(sphereCut.section!))).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    for (const [x, y, alpha] of sphereCutter.sectionSamples) {
      expect(section.data[(y! * section.info.width + x!) * section.info.channels + 3]).toBe(alpha);
    }
    const perspective = await sharp(Buffer.from(sphereCut.perspective.dataUrl.split(",")[1]!, "base64")).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const [x, y] = sphereCutter.cavity;
    const center = (y! * perspective.info.width + x!) * perspective.info.channels;
    expect(perspective.data[center + 3]).toBe(255);
    expect(perspective.data[center]!).toBeGreaterThan(perspective.data[center + 1]!);
    const reach = sphereCutter.zoom * Math.sqrt(sphereCutter.rimRadiusSquared);
    const extent = [-1, -1, 1, 1].map((sign, axis) => Math.max(...sphereCut.rim.map(box => sign * box[axis]!)));
    for (const bound of extent) expect(Math.abs(bound - reach)).toBeLessThan(0.25);
    for (const bytes of [Buffer.from(pixelSized(sphereCut.svg!)), Buffer.from(sphereCut.png.split(",")[1]!, "base64")]) {
      const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      const at = ([x, y]: number[]) => (y! * info.width + x!) * info.channels;
      const cavity = at(sphereCutter.cavity), stock = at(sphereCutter.stock), outside = at(sphereCutter.outside);
      expect(data[cavity + 3]).toBe(255);
      expect(data[cavity]!).toBeGreaterThan(data[cavity + 1]!);
      expect(data[stock + 3]).toBe(255);
      expect(data[stock + 1]!).toBeGreaterThan(data[stock]!);
      expect(data[outside + 3]).toBe(0);
    }
  }, 180_000);

  test("a verified tetrahedron supports stock, cutters and sections in SVG and WebGL", async () => {
    const { convex } = await shots;
    for (const [[svg, png], samples] of [[convex.subject, polyhedronCut.subjectSamples], [convex.cutter, polyhedronCut.cutterSamples], [convex.section, polyhedronCut.sectionSamples]] as const) {
      for (const bytes of [Buffer.from(pixelSized(svg!)), Buffer.from(png!.split(",")[1]!, "base64")]) {
        const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
        expect([info.width, info.height]).toEqual(polyhedronCut.shot);
        for (const [x, y, alpha] of samples) expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(alpha);
      }
    }
    expect(convex.invalid).toContain("match its analytic polyhedron");
  }, 180_000);

  test("Chromium paints the spherical section from its native pole topology", async () => {
    const { full, preview, faceted } = (await shots).sphereCap;
    for (const [url, meshOnly] of [[full, false], [preview, false], [faceted, true]] as const) {
      const png = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
      const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual(sphereSection.shot);
      for (const [x, y, expected, meshExpected] of sphereSection.samples) {
        expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(meshOnly ? meshExpected : expected);
      }
    }
  }, 180_000);

  test("Chromium preserves the torus hole and the topology of axis-parallel caps in preview and PNG", async () => {
    const { full, preview, faceted, meridian, meridianPreview, separated, connected, connectedPreview, connectedFaceted, tilted, tiltedPreview, tiltedFaceted } = (await shots).torusCap;
    const cases = torusSection;
    for (const [url, samples, facetedOnly] of [
      [full, cases.annulus, false], [preview, cases.annulus, false], [faceted, cases.annulus, true], [separated, cases.annulus, false],
      [meridian, cases.meridian, false], [meridianPreview, cases.meridian, false],
      [connected, cases.connected.samples, false], [connectedPreview, cases.connected.samples, false], [connectedFaceted, cases.connected.samples, true],
      [tilted, cases.oblique.samples, false], [tiltedPreview, cases.oblique.samples, false], [tiltedFaceted, cases.oblique.samples, true],
    ] as const) {
      const png = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
      const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual(cases.shot);
      for (const [x, y, expected, meshExpected] of samples) {
        expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(facetedOnly ? meshExpected : expected);
      }
    }
  }, 180_000);

  test("Chromium paints the cone cap beyond the faceted silhouette in preview and PNG", async () => {
    const { full, preview, faceted, separated, steep, steepPreview, steepFaceted } = (await shots).coneCap;
    const { samples } = fixture.analyticConeSection;
    for (const [url, analytic, pixels] of [
      [full, true, samples], [preview, true, samples], [faceted, false, samples], [separated, true, samples],
      [steep, true, steepConeSection.samples], [steepPreview, true, steepConeSection.samples], [steepFaceted, false, steepConeSection.samples],
    ] as const) {
      const png = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
      const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual(fixture.analyticConeSection.shot);
      for (const [x, y, expected, meshExpected] of pixels) {
        expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(analytic ? expected : meshExpected);
      }
    }
  }, 180_000);

  test("WebGL preview and export paint the analytic cap beyond the faceted silhouette", async () => {
    for (const url of (await shots).analytic) {
      const png = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
      const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual(fixture.analyticSection.shot);
      for (const [x, y, expected] of fixture.analyticSection.samples) {
        expect(data[(y! * info.width + x!) * info.channels + 3]).toBe(expected);
      }
    }
  }, 180_000);
});
