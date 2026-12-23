/** 🖋️ The shared clean-drawing fixture, order independence, smooth and tessellated solids and a sharp raster oracle for the React exporter. */
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import polygonClipping from "polygon-clipping";
import sharp from "sharp";
import { expect, test } from "bun:test";
import { BoxGeometry, BufferGeometry, Color, DoubleSide, Float32BufferAttribute, FrontSide, Group, InstancedMesh, Matrix4, Mesh, MeshBasicMaterial, MeshStandardMaterial, Raycaster, Scene, Vector2, type Camera, type OrthographicCamera } from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { buildIconCamera, clipIconSvgMarkupToEllipse, iconRenderPort } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { drawIconSvg, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, type IconDrawingOptions } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { pixelSized } from "../🧫️fixtures/📐️pixel-sized/🟦️";

interface Primitive { layer: string; color: string; opacity: number; doubleSided: boolean; positions: number[][]; indices: number[] }
interface Entry { layer: string; color?: string; stroke?: string; opacity?: number; area?: number; loops?: number; length?: number; width?: number; dashed?: boolean; polylines?: number; closed?: number }
interface Case {
  name: string;
  mesh: string;
  request: Omit<IconRenderRequest, "assetUrl" | "format">;
  expected: { groups: string[]; lines?: Record<string, Entry[]>; fills?: Entry[]; fillOrder?: string[]; layers?: string[]; clip?: boolean; backings?: number };
}

const fixture: { meshes: Record<string, { primitives?: Primitive[]; generator?: string; segments: number; rings: number; radius: number; color: string }>; cases: Case[] } =
  JSON.parse(readFileSync(new URL("../🧫️fixtures/🖋️clean-drawing/🔣️.json", import.meta.url), "utf8"));
const DOMParser = new JSDOM("").window.DOMParser;
const parse = (markup: string) => new DOMParser().parseFromString(markup, "image/svg+xml").documentElement;
const rgb = (css: string) => new Color(css).getStyle();

function uvSphere(segments: number, rings: number, radius: number, color: string): Primitive {
  const positions = [[0, 0, radius]], indices: number[] = [];
  for (let k = 1; k < rings; k++) for (let j = 0; j < segments; j++) {
    const t = (Math.PI * k) / rings, p = (2 * Math.PI * j) / segments;
    positions.push([radius * Math.sin(t) * Math.cos(p), radius * Math.sin(t) * Math.sin(p), radius * Math.cos(t)]);
  }
  positions.push([0, 0, -radius]);
  const ring = (k: number, j: number) => 1 + (k - 1) * segments + (j % segments);
  for (let j = 0; j < segments; j++) {
    indices.push(0, ring(1, j), ring(1, j + 1));
    for (let k = 1; k < rings - 1; k++) indices.push(ring(k, j), ring(k + 1, j), ring(k + 1, j + 1), ring(k, j), ring(k + 1, j + 1), ring(k, j + 1));
    indices.push(ring(rings - 1, j), positions.length - 1, ring(rings - 1, j + 1));
  }
  return { layer: "", color, opacity: 1, doubleSided: false, positions, indices };
}

function primitivesOf(name: string): Primitive[] {
  const mesh = fixture.meshes[name]!;
  return mesh.primitives ?? [uvSphere(mesh.segments, mesh.rings, mesh.radius, mesh.color)];
}

function sceneOf(primitives: readonly Primitive[], node?: number): Scene {
  const scene = new Scene();
  const group = new Group();
  for (const primitive of primitives) {
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(primitive.positions.flat(), 3));
    geometry.setIndex(primitive.indices);
    const material = new MeshStandardMaterial({ color: primitive.color, opacity: primitive.opacity, transparent: primitive.opacity < 1, side: primitive.doubleSided ? DoubleSide : FrontSide });
    const mesh = new Mesh(geometry, material);
    mesh.userData[ICON_SOURCE_LAYER] = primitive.layer;
    if (node !== undefined) mesh.userData[ICON_SOURCE_NODE] = node;
    group.add(mesh);
  }
  scene.add(group);
  return scene;
}

const lights = { ambientIntensity: 0.3, ambientColor: "#ffffff", sunAzimuth: -60, sunElevation: 40, sunIntensity: 0.8, sunColor: "#ffffff" };

function requestOf(partial: Partial<IconRenderRequest>): IconRenderRequest {
  return { assetUrl: "fixture.glb", format: "svg", width: 240, height: 200, camera: { projection: "orthographic", position: [4, -5, 3], target: [0, 0, 0], up: [0, 0, 1], zoom: 60 }, lights, ...partial };
}

async function draw(scene: Scene, request: IconRenderRequest, options: Partial<IconDrawingOptions> = {}): Promise<string> {
  return drawIconSvg(scene, buildIconCamera(request), request, { stroke: "#000000", ...options });
}

const loops = (data: string) => data.split("Z").filter(Boolean).map((loop) => [...loop.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((point) => [Number(point[1]), Number(point[2])] as [number, number]));
const chains = (data: string) => data.split("M").filter(Boolean).map((chain) => {
  const points = [...chain.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((point) => [Number(point[1]), Number(point[2])] as [number, number]);
  if (chain.endsWith("Z")) points.push(points[0]!);
  return { points, closed: chain.endsWith("Z"), length: points.slice(1).reduce((sum, point, index) => sum + Math.hypot(point[0] - points[index]![0], point[1] - points[index]![1]), 0) };
});

function area(data: string): number {
  const [first, ...rest] = loops(data).map((loop) => [[...loop, loop[0]!]]);
  return polygonClipping.xor(first!, ...rest).reduce((sum, polygon) => sum + polygon.reduce((total, ring, hole) => {
    const value = Math.abs(ring.slice(1).reduce((twice, point, index) => twice + ring[index]![0] * point[1] - point[0] * ring[index]![1], 0)) / 2;
    return total + (hole ? -value : value);
  }, 0), 0);
}

const children = (element: Element, selector: string) => [...element.querySelectorAll(selector)].filter((found) => found.getAttribute("data-role") !== "backing");
const layerOf = (path: Element) => path.parentElement!.getAttribute("data-layer") ?? "";
const near = (actual: number, expected: number, label: string) => expect(Math.abs(actual - expected), `${label}: ${actual} against ${expected}`).toBeLessThanOrEqual(Math.max(1, expected * 0.01));

function fills(svg: Element) {
  return children(svg, "#fills path").map((path) => ({ layer: layerOf(path), color: rgb(path.getAttribute("fill")!), opacity: Number(path.getAttribute("fill-opacity") ?? 1), area: area(path.getAttribute("d")!), loops: loops(path.getAttribute("d")!).length }));
}

function lines(svg: Element, lineClass: string): Entry[] {
  return children(svg, `#${lineClass}-lines path`).map((path) => {
    const inherited = (name: string) => path.parentElement!.getAttribute(name) ?? svg.querySelector(`#${lineClass}-lines`)!.getAttribute(name);
    const list = chains(path.getAttribute("d")!);
    return { layer: layerOf(path), stroke: rgb(inherited("stroke")!), width: Number(inherited("stroke-width")), dashed: inherited("stroke-dasharray") !== null, polylines: list.length, closed: list.filter((chain) => chain.closed).length, length: list.reduce((sum, chain) => sum + chain.length, 0) };
  });
}

for (const entry of fixture.cases) {
  test(`fixture: ${entry.name}`, async () => {
    const request = requestOf(entry.request as Partial<IconRenderRequest>);
    let markup = await draw(sceneOf(primitivesOf(entry.mesh), 0), request);
    if (request.shape === "ellipse") markup = clipIconSvgMarkupToEllipse(markup, request.width, request.height);
    const svg = parse(markup);
    const top = entry.expected.clip ? children(svg, ":scope > g[clip-path] > g") : children(svg, ":scope > g");
    expect(top.map((group) => group.getAttribute("id"))).toEqual(entry.expected.groups);
    if (entry.expected.clip) expect(svg.querySelector("clipPath ellipse")).not.toBeNull();
    if (entry.expected.layers) expect([...new Set(children(svg, "[data-layer]").map((group) => group.getAttribute("data-layer")))].sort()).toEqual([...entry.expected.layers].sort());
    else expect(children(svg, "[data-layer]")).toHaveLength(0);
    for (const [lineClass, expected] of Object.entries(entry.expected.lines ?? {})) {
      const actual = lines(svg, lineClass);
      expect(actual.map((line) => line.layer), lineClass).toEqual(expected.map((line) => line.layer));
      for (const [index, line] of expected.entries()) {
        const found = actual[index]!;
        expect([found.stroke, found.width, found.dashed], lineClass).toEqual([rgb(line.stroke!), line.width, line.dashed]);
        near(found.length!, line.length!, `${lineClass} length`);
        if (line.polylines !== undefined) expect([found.polylines, found.closed], `${lineClass} chains`).toEqual([line.polylines, line.closed]);
      }
    }
    if (entry.expected.backings !== undefined) expect(svg.querySelectorAll('#fills path[data-role="backing"]')).toHaveLength(entry.expected.backings);
    if (entry.expected.fills) {
      const actual = fills(svg);
      const key = (fill: { layer: string; color?: string }) => `${fill.layer}|${rgb(fill.color!)}`;
      expect(actual.map(key).sort()).toEqual(entry.expected.fills.map(key).sort());
      for (const fill of entry.expected.fills) {
        const found = actual.find((candidate) => key(candidate) === key(fill))!;
        expect(found.opacity).toBe(fill.opacity!);
        near(found.area, fill.area!, `area ${key(fill)}`);
        if (fill.loops !== undefined) expect(found.loops, `loops ${key(fill)}`).toBe(fill.loops);
      }
      if (entry.expected.fillOrder) expect(actual.map((fill) => fill.color)).toEqual(entry.expected.fillOrder.map(rgb));
    }
  });
}

function permuted(primitives: readonly Primitive[]): Primitive[] {
  return primitives.map((primitive) => {
    const triangles = Array.from({ length: primitive.indices.length / 3 }, (_, face) => primitive.indices.slice(face * 3, face * 3 + 3));
    const shuffled = triangles.map((_, index) => triangles[(index * 7 + 3) % triangles.length]!).map(([a, b, c], index) => (index % 3 === 0 ? [b!, c!, a!] : index % 3 === 1 ? [c!, a!, b!] : [a!, b!, c!]));
    expect(new Set(shuffled.map((triangle) => [...triangle].sort().join())).size).toBe(triangles.length);
    return { ...primitive, indices: shuffled.flat() };
  });
}

for (const entry of fixture.cases.filter((entry) => !fixture.meshes[entry.mesh]!.generator)) {
  test(`permuted triangles draw identically: ${entry.name}`, async () => {
    const request = requestOf({ ...(entry.request as Partial<IconRenderRequest>), drawing: { ...entry.request.drawing, hiddenLines: true, outlineLines: true } });
    const primitives = primitivesOf(entry.mesh);
    expect(await draw(sceneOf(permuted(primitives), 0), request)).toBe(await draw(sceneOf(primitives, 0), request));
  });
}

test("primitives of one node weld into one surface without seam lines", async () => {
  const whole = primitivesOf("box")[0]!;
  const split = [{ ...whole, indices: whole.indices.slice(0, 15) }, { ...whole, indices: whole.indices.slice(15) }];
  const request = requestOf({ drawing: { outlineLines: true, creaseAngle: 180 } });
  expect(await draw(sceneOf(split, 4), request)).toBe(await draw(sceneOf([whole], 4), request));
  expect(await draw(sceneOf(split), request)).not.toBe(await draw(sceneOf([whole]), request));
});

test("a 5k triangle sphere is one outline chain without inner lines in perspective", async () => {
  const sphere = uvSphere(50, 51, 1.5, "#808080");
  expect(sphere.indices.length / 3).toBe(5000);
  const svg = parse(await draw(sceneOf([sphere]), requestOf({ camera: { projection: "perspective", position: [4, -5, 3], target: [0, 0, 0], up: [0, 0, 1], zoom: 1, fov: 35 }, drawing: { outlineLines: true, hiddenLines: true, background: false } })));
  expect(children(svg, ":scope > g").map((group) => group.getAttribute("id"))).toEqual(["fills", "outline-lines"]);
  expect(lines(svg, "outline").map((line) => [line.polylines, line.closed])).toEqual([[1, 1]]);
});

test("a tessellated cylinder has no facet lines at a 30 degree crease angle", async () => {
  const length = async (creaseAngle: number) => lines(parse(await draw(sceneOf(primitivesOf("cylinder")), requestOf({ drawing: { fill: false, background: false, outlineLines: true, creaseAngle } }))), "visible")[0]!.length!;
  const rim = await length(30);
  expect(rim).toBeLessThan(Math.PI * 60 * 1.05);
  expect(await length(1)).toBeGreaterThan(rim + 800);
});

test("front, back and double sided materials decide paint and occlusion", async () => {
  const square: Primitive = { layer: "", color: "#4080c0", opacity: 1, doubleSided: false, positions: [[-1, -1, 0], [1, -1, 0], [1, 1, 0], [-1, 1, 0]], indices: [0, 1, 2, 0, 2, 3] };
  const request = requestOf({ camera: { projection: "orthographic", position: [0, 0, -5], target: [0, 0, 0], up: [0, 1, 0], zoom: 60 }, drawing: { visibleLines: false, fillStyle: "flat" } });
  expect(fills(parse(await draw(sceneOf([square]), request)))).toEqual([]);
  expect(fills(parse(await draw(sceneOf([{ ...square, doubleSided: true }]), request)))).toHaveLength(1);
});

test("instances and reflections draw the solids they place", async () => {
  const box = new BoxGeometry(1, 1, 1);
  const material = new MeshStandardMaterial({ color: "#c08040" });
  const instanced = new InstancedMesh(box, material, 2);
  instanced.setMatrixAt(0, new Matrix4().makeTranslation(-1.5, 0, 0));
  instanced.setMatrixAt(1, new Matrix4().makeTranslation(1.5, 0, 0).multiply(new Matrix4().makeScale(-1, 1, 1)));
  const placed = new Scene();
  for (const x of [-1.5, 1.5]) {
    const mesh = new Mesh(box, material);
    mesh.position.x = x;
    placed.add(mesh);
  }
  const request = requestOf({ drawing: { outlineLines: true, hiddenLines: true } });
  expect(await draw(new Scene().add(instanced) as Scene, request)).toBe(await draw(placed, request));
});

test("a camera change reuses the baked model and keeps the drawing of a fresh one", async () => {
  const scene = sceneOf(primitivesOf("intersecting-boxes"));
  const cache = { model: {}, pose: "" };
  const first = requestOf({ drawing: { hiddenLines: true } });
  const second = requestOf({ camera: { projection: "orthographic", position: [-3, -5, 2], target: [0, 0, 0], up: [0, 0, 1], zoom: 60 }, drawing: { hiddenLines: true } });
  await draw(scene, first, { cache });
  expect(await draw(scene, second, { cache })).toBe(await draw(scene, second));
});

test("sections, progress and cancellation follow the request", async () => {
  const scene = sceneOf(primitivesOf("box"));
  const request = requestOf({ background: "#102030", drawing: { outlineLines: true } });
  const only = async (sections: IconDrawingOptions["sections"]) => children(parse(await draw(scene, request, { sections })), ":scope > g").map((group) => group.getAttribute("id"));
  expect(await only(undefined)).toEqual(["background", "fills", "visible-lines", "outline-lines"]);
  expect(await only(["visible-lines", "outline-lines"])).toEqual(["visible-lines", "outline-lines"]);
  expect(await only(["fills"])).toEqual(["fills"]);
  const stages: string[] = [];
  await draw(scene, request, { progress: (stage) => stages.push(stage) });
  expect(stages).toEqual(["model", "lines"]);
  const controller = new AbortController();
  await expect(draw(scene, request, { signal: controller.signal, progress: () => controller.abort() })).rejects.toThrow();
});

/** 🎯️ The nearest mesh colour under a pixel position, or nothing: a ray caster as z-buffer reference. */
function reference(scene: Scene, camera: Camera, width: number, height: number) {
  const caster = new Raycaster();
  return (x: number, y: number) => {
    caster.setFromCamera(new Vector2((x / width) * 2 - 1, 1 - (y / height) * 2), camera as OrthographicCamera);
    const hit = caster.intersectObjects(scene.children, true)[0];
    return hit ? [...Buffer.from(((hit.object as Mesh).material as MeshBasicMaterial).color.getHexString(), "hex")] : undefined;
  };
}

for (const name of ["box", "intersecting-boxes", "layers", "cylinder"]) {
  test(`sharp pixels of the fills equal a z-buffer without hairlines: ${name}`, async () => {
    const scene = sceneOf(primitivesOf(name));
    const request = requestOf({ drawing: { fillStyle: "flat", visibleLines: false, background: false } });
    const camera = buildIconCamera(request);
    camera.updateMatrixWorld(true);
    scene.updateMatrixWorld(true);
    const markup = await draw(scene, request);
    const pixels = await sharp(Buffer.from(pixelSized(markup))).ensureAlpha().raw().toBuffer();
    const at = reference(scene, camera, request.width, request.height);
    let inner = 0, seams = 0, wrong = 0;
    for (let y = 1; y < request.height - 1; y++) for (let x = 1; x < request.width - 1; x++) {
      const samples = [0.02, 0.5, 0.98].flatMap((dx) => [0.02, 0.5, 0.98].map((dy) => at(x + dx, y + dy)));
      const offset = (y * request.width + x) * 4;
      if (samples.some((sample) => !sample)) continue;
      if (pixels[offset + 3]! < 180) seams++;
      if (!samples.every((sample) => sample!.join() === samples[0]!.join())) continue;
      inner++;
      if (pixels[offset + 3]! < 254 || samples[0]!.some((channel, axis) => Math.abs(channel - pixels[offset + axis]!) > 2)) wrong++;
    }
    expect(inner).toBeGreaterThan(5000);
    expect([seams, wrong]).toEqual([0, 0]);
  });
}

/** 📦️ A binary glTF of one triangle mesh in two primitives whose longest edge is also an analytic edge. */
function glb(positions: number[], indices: number[][], edges: object): Buffer {
  const binary: Buffer[] = [Buffer.from(Float32Array.from(positions).buffer), ...indices.map((list) => Buffer.from(Uint32Array.from(list).buffer)), Buffer.from(JSON.stringify(edges))];
  const offsets = binary.map((_, index) => binary.slice(0, index).reduce((sum, part) => sum + part.length, 0));
  const length = binary.reduce((sum, part) => sum + part.length, 0);
  const json = {
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0, name: "part" }],
    meshes: [{ primitives: indices.map((_, index) => ({ attributes: { POSITION: 0 }, indices: index + 1 })) }],
    buffers: [{ byteLength: length }],
    bufferViews: binary.map((part, index) => ({ buffer: 0, byteOffset: offsets[index], byteLength: part.length })),
    accessors: [
      { bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min: [-3, -2, 0], max: [3, 2, 0] },
      ...indices.map((list, index) => ({ bufferView: index + 1, componentType: 5125, count: list.length, type: "SCALAR" })),
    ],
    extensionsUsed: ["SEMIO_brep"], extensions: { SEMIO_brep: { bufferView: binary.length - 1 } },
  };
  const pad = (bytes: Buffer, fill: number) => Buffer.concat([bytes, Buffer.alloc((4 - (bytes.length % 4)) % 4, fill)]);
  const text = pad(Buffer.from(JSON.stringify(json)), 0x20), data = pad(Buffer.concat(binary), 0);
  const header = (words: number[]) => Buffer.from(Uint32Array.from(words).buffer);
  return Buffer.concat([header([0x46546c67, 2, 28 + text.length + data.length, text.length, 0x4e4f534a]), text, header([data.length, 0x004e4942]), data]);
}

test("analytic edges coincide with the mesh edges of the same glTF coordinates", async () => {
  const edges = { version: 1, edges: [{ id: "base", curve: { kind: "line", origin: [-3, -2, 0], direction: [6, 0, 0], range: [0, 1] }, layer: "Trim" }] };
  const bytes = glb([-3, -2, 0, 3, -2, 0, 0, 2, 0, -3, -2, 0], [[0, 1, 2], []], edges);
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const { svgMarkup } = await iconRenderPort.render(requestOf({
      assetUrl: `data:model/gltf-binary;base64,${bytes.toString("base64")}`,
      camera: { projection: "orthographic", position: [0, -5, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
      drawing: { fill: false, background: false, layerMappings: [{ source: "Trim", color: "#ff0000" }] },
    }));
    const svg = parse(svgMarkup!);
    const trim = svg.querySelector('#visible-lines [data-layer="Trim"] path');
    expect(chains(trim!.getAttribute("d")!).map((chain) => chain.points.sort((a, b) => a[0] - b[0]))).toEqual([[[-60, 40], [60, 40]]]);
    expect(lines(svg, "visible").reduce((sum, line) => sum + line.length!, 0)).toBeLessThan(120 + 1);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

/** 🔬️ Pixels of the fills whose colour leaves the range of the facet colours around them, and the pixels looked at. */
async function strayPixels(markup: string, scale: number) {
  const sharp2d = async (text: string, factor: number) => sharp(Buffer.from(pixelSized(text)), { density: 72 * factor }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const samples = 8;
  const { data: facets, info: fine } = await sharp2d(markup.replace(/<path [^>]*data-role="backing"[^>]*\/>/g, "").replace("<svg ", '<svg shape-rendering="crispEdges" '), scale * samples);
  const { data, info } = await sharp2d(markup, scale);
  expect([fine.width, fine.height]).toEqual([info.width * samples, info.height * samples]);
  let inside = 0, stray = 0;
  for (let y = 1; y + 1 < info.height; y++) for (let x = 1; x + 1 < info.width; x++) {
    const low = [255, 255, 255], high = [0, 0, 0];
    let painted = true;
    for (let row = (y - 1) * samples; painted && row < (y + 2) * samples; row++) for (let column = (x - 1) * samples; column < (x + 2) * samples; column++) {
      const offset = (row * fine.width + column) * 4;
      if (facets[offset + 3]! < 255) {
        painted = false;
        break;
      }
      for (let channel = 0; channel < 3; channel++) {
        low[channel] = Math.min(low[channel]!, facets[offset + channel]!);
        high[channel] = Math.max(high[channel]!, facets[offset + channel]!);
      }
    }
    if (!painted) continue;
    inside++;
    const offset = (y * info.width + x) * 4;
    if (data[offset + 3]! < 253 || low.some((value, channel) => data[offset + channel]! < value - 2 || data[offset + channel]! > high[channel]! + 2)) stray++;
  }
  return { inside, stray };
}

test("sharp pixels of shaded touching fills stay between their facet colours at 1x and 2x", async () => {
  const markup = await draw(sceneOf(primitivesOf("cylinder")), requestOf({ drawing: { visibleLines: false, background: false } }));
  const bare = markup.replace(/<path [^>]*data-role="backing"[^>]*\/>/g, "");
  for (const scale of [1, 2]) {
    const backed = await strayPixels(markup, scale);
    expect(backed.inside).toBeGreaterThan(5000 * scale * scale);
    expect(backed.stray).toBe(0);
    expect((await strayPixels(bare, scale)).stray).toBeGreaterThan(50);
  }
}, 60_000);
