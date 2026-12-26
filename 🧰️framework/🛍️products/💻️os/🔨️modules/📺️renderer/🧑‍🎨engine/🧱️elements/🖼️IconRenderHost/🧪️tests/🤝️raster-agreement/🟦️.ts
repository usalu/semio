/** 🤝️ The shaded PNG and the rasterized SVG of one scene show the same surfaces, also where surfaces are coplanar. */
import { describe, expect, test } from "bun:test";
import { join } from "node:path";
import sharp from "sharp";
import { findWorkspaceRoot } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";
import fixture from "../🧫️fixtures/🤝️raster-agreement/🔣️.json";
import sections from "../🧫️fixtures/🔪️section-cut/🔣️.json";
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
function glb(): Uint8Array {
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
  const meshes = fixture.quads.map(({ min, max, height, cells }, material) => {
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
  const materials = fixture.quads.map(({ name, color }) => ({ name, pbrMetallicRoughness: { baseColorFactor: [...color, 1], metallicFactor: 0 } }));
  const json = JSON.stringify({ asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: meshes.map((_, index) => index) }], nodes: meshes.map((_, mesh) => ({ mesh })), meshes, materials, accessors, bufferViews: views, buffers: [{ byteLength: offset }] });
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
      if (path === "/entry.js") return new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } });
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
    return { images, rasters };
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
});
