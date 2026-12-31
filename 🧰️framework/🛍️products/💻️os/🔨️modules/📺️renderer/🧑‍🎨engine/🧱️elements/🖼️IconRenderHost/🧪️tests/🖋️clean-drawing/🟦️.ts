import Ajv2020 from "ajv/dist/2020.js";
import iconDiagnosticSchema from "../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🌓️theme/🧊️icon-render/🧬️diagnostic.schema.json";
/** 🖋️ The shared clean-drawing fixture, order independence, smooth and tessellated solids and a sharp raster oracle for the React exporter. */
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import polygonClipping from "polygon-clipping";
import sharp from "sharp";
import { expect, test } from "bun:test";
import { Box3, BoxGeometry, ConeGeometry, CylinderGeometry, EllipseCurve, Line3, Plane, BufferGeometry, Color, DoubleSide, Float32BufferAttribute, FrontSide, Group, InstancedMesh, Matrix4, Mesh, MeshBasicMaterial, MeshStandardMaterial, Raycaster, Scene, ShapeUtils, SphereGeometry, TorusGeometry, Vector2, Vector3, Vector4, type Camera, type OrthographicCamera } from "three";
import { NURBSCurve } from "three/addons/curves/NURBSCurve.js";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { buildIconCamera, clipIconSvgMarkupToEllipse, iconRenderPort } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { drawIconSvg, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, type IconDrawingOptions } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import type { IconBrepLinework } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🔭️view/🟦️.ts";
import { certifiedEdgeBounds } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🔭️view/🎞️fit/🟦️.ts";
import { Slices } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/⏱️slices/🟦️.ts";
import { decodePayload, evaluate } from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";
import exactTorus from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-torus.json";
import exactSphere from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";
import exactCone from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import exactCylinder from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json";
import exactSolid from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import { writeMeshPartsV1 } from "../../../🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🟦️.ts";
import { pixelSized } from "../🧫️fixtures/📐️pixel-sized/🟦️";

interface Primitive { layer: string; color: string; opacity: number; doubleSided: boolean; positions: number[][]; indices: number[] }
interface Entry { layer: string; color?: string; stroke?: string; opacity?: number; area?: number; loops?: number; length?: number; width?: number; dashed?: boolean; polylines?: number; closed?: number }
interface Case {
  name: string;
  mesh: string;
  request: Omit<IconRenderRequest, "assetUrl" | "format">;
  expected: { groups: string[]; lines?: Record<string, Entry[]>; fills?: Entry[]; fillOrder?: string[]; layers?: string[]; clip?: boolean; backings?: number };
}

type AnalyticCurve = IconBrepLinework["payload"]["edges"][number]["curve"];
const fixture: { analyticSphereCap: { radius: number; height: number; zoom: number; maxAreaError: number; scale: [number, number, number] }; analyticTorusCap: { major: number; minor: number; tubeFacets: number; ringFacets: number; zoom: number; maxAreaError: number; offset: number; scale: [number, number, number]; meridianAzimuths: number[]; parallelOffsets: number[]; bodyOffsets: number[]; tilted: { radial: number; offset: number; components: number; loops: number }[]; tiltedPerspective: { radial: number; offset: number; zoom: number; scale: [number, number, number] } }; analyticConeCap: { facets: number; radius: number; height: number; zoom: number; maxAreaError: number; cuts: { height: number; tilt: number; axial?: number; offset?: number; scale?: [number, number, number]; perspective?: boolean; empty?: boolean }[] }; analyticCap: { facets: number; radius: number; height: number; tilt: number; zoom: number; maxAreaError: number; endCuts: { height: number; tilt: number }[] }; analyticHalfSpace: { range: [number, number]; planeX: number; zoom: number }; clippedFace: { width: number; height: number; zoom: number; positions: number[]; outline: number[][] }; modelCache: { assetCount: number; recentIndex: number }; analyticCurves: { arc: Extract<AnalyticCurve, { kind: "ellipse" }>; spline: Extract<AnalyticCurve, { kind: "nurbs" }> }; analyticFit: { positions: number[]; origin: [number, number, number]; direction: [number, number, number]; range: [number, number]; minimumLength: number }; meshes: Record<string, { primitives?: Primitive[]; generator?: string; segments: number; rings: number; radius: number; color: string }>; cases: Case[] } =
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

function requestOf(partial: Partial<Extract<IconRenderRequest, { assetUrl: string }>>): Extract<IconRenderRequest, { assetUrl: string }> {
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

test("source layer opacity multiplies material opacity while retaining lines", async () => {
  const primitive = { ...primitivesOf("layers")[0]!, opacity: 0.5 };
  const request = requestOf({ drawing: { visibleLines: true, layerMappings: [{ source: primitive.layer, opacity: 0.5 }] } });
  const svg = parse(await draw(sceneOf([primitive]), request));
  const painted = fills(svg).filter((fill) => fill.layer === primitive.layer);
  expect(painted.length).toBeGreaterThan(0);
  expect(painted.map((fill) => fill.opacity)).toEqual(painted.map(() => 0.25));
  expect(lines(svg, "visible").length).toBeGreaterThan(0);
});

for (const entry of fixture.cases) {
  test(`fixture: ${entry.name}`, async () => {
    const request = requestOf(entry.request as Partial<Extract<IconRenderRequest, { assetUrl: string }>>);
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
    const request = requestOf({ ...(entry.request as Partial<Extract<IconRenderRequest, { assetUrl: string }>>), drawing: { ...entry.request.drawing, hiddenLines: true, outlineLines: true } });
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
function glb(positions: number[], indices: number[][], edges?: object | Uint8Array, layer?: string, color?: [number, number, number, number], topology?: object): Buffer {
  const binary: Buffer[] = [Buffer.from(Float32Array.from(positions).buffer), ...indices.map((list) => Buffer.from(Uint32Array.from(list).buffer))];
  const extensions: Record<string, { bufferView: number }> = {};
  if (edges) {
    extensions.SEMIO_brep = { bufferView: binary.length };
    binary.push(edges instanceof Uint8Array ? Buffer.from(edges) : Buffer.from(JSON.stringify(edges)));
  }
  if (topology) {
    extensions.SEMIO_brep_topology = { bufferView: binary.length };
    binary.push(Buffer.from(JSON.stringify(topology)));
  }
  const limits = (which: typeof Math.min) => [0, 1, 2].map((axis) => which(...positions.filter((_, position) => position % 3 === axis)));
  const offsets = binary.map((_, index) => binary.slice(0, index).reduce((sum, part) => sum + part.length, 0));
  const length = binary.reduce((sum, part) => sum + part.length, 0);
  const json = {
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0, name: "part", extras: layer ? { layer } : undefined }],
    meshes: [{ primitives: indices.map((_, index) => ({ attributes: { POSITION: 0 }, indices: index + 1, ...(color ? { material: 0 } : {}) })) }],
    ...(color ? { materials: [{ pbrMetallicRoughness: { baseColorFactor: color, metallicFactor: 0 } }] } : {}),
    buffers: [{ byteLength: length }],
    bufferViews: binary.map((part, index) => ({ buffer: 0, byteOffset: offsets[index], byteLength: part.length })),
    accessors: [
      { bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min: limits(Math.min), max: limits(Math.max) },
      ...indices.map((list, index) => ({ bufferView: index + 1, componentType: 5125, count: list.length, type: "SCALAR" })),
    ],
    ...(Object.keys(extensions).length ? { extensionsUsed: Object.keys(extensions), extensions } : {}),
  };
  const pad = (bytes: Buffer, fill: number) => Buffer.concat([bytes, Buffer.alloc((4 - (bytes.length % 4)) % 4, fill)]);
  const text = pad(Buffer.from(JSON.stringify(json)), 0x20), data = pad(Buffer.concat(binary), 0);
  const header = (words: number[]) => Buffer.from(Uint32Array.from(words).buffer);
  return Buffer.concat([header([0x46546c67, 2, 28 + text.length + data.length, text.length, 0x4e4f534a]), text, header([data.length, 0x004e4942]), data]);
}

function reviseGlbDocument(bytes: Buffer, revise: (document: any) => void): Buffer {
  const jsonLength = bytes.readUInt32LE(12);
  const document = JSON.parse(bytes.toString("utf8", 20, 20 + jsonLength));
  revise(document);
  const text = Buffer.from(JSON.stringify(document));
  const padded = Buffer.concat([text, Buffer.alloc((4 - text.byteLength % 4) % 4, 0x20)]);
  const binary = bytes.subarray(20 + jsonLength);
  const header = Buffer.from(bytes.subarray(0, 20));
  header.writeUInt32LE(header.byteLength + padded.byteLength + binary.byteLength, 8);
  header.writeUInt32LE(padded.byteLength, 12);
  return Buffer.concat([header, padded, binary]);
}

async function nativeBrepCarrier(): Promise<Buffer> {
  const packed = Buffer.from(await Bun.file(new URL("../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio", import.meta.url)).arrayBuffer());
  const sourceId = Buffer.from("source-cube");
  const header = Buffer.alloc(13);
  header.write("SBRP");
  header.set([1, 2, 2], 4);
  header.writeUInt16LE(sourceId.byteLength, 7);
  header.writeUInt32LE(packed.byteLength, 9);
  return Buffer.concat([header, sourceId, packed]);
}

test("a GLB with the original binary BRep source still renders its tessellated drawing", async () => {
  const bytes = await nativeBrepCarrier();
  const positions = [-3, -2, 0, 3, -2, 0, 0, 2, 0];
  const glbUrl = (metadata?: Uint8Array) =>
    `data:model/gltf-binary;base64,${glb(positions, [[0, 1, 2]], metadata).toString("base64")}`;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const mesh = await iconRenderPort.render(requestOf({ assetUrl: glbUrl() }));
    const withSource = await iconRenderPort.render(requestOf({ assetUrl: glbUrl(bytes) }));
    expect(withSource.svgMarkup).toEqual(mesh.svgMarkup);
    expect(parse(withSource.svgMarkup!).querySelector("path")).toBeTruthy();
    await expect(iconRenderPort.render(requestOf({ assetUrl: glbUrl(bytes.subarray(0, -1)) }))).rejects.toThrow();
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("source-backed mesh cuts report approximation without changing ordinary drawing results", async () => {
  const carrier = await nativeBrepCarrier();
  const positions = exactSolid.vertices.flatMap(({ position }) => position);
  const faces = [0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,3,7,6,3,6,2,0,4,7,0,7,3,1,2,6,1,6,5];
  const url = (source?: Uint8Array) => "data:model/gltf-binary;base64," + glb(positions, [faces], source).toString("base64");
  const scene = (assetUrl: string): IconRenderRequest => ({
    sources: [{ id: "stock", assetUrl }, { id: "tool", assetUrl, role: "cutter", transform: { position: [0.5, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] } }],
    width: 160, height: 160, format: "svg", camera: { projection: "orthographic", position: [2, -4, 2], target: [0, 0, 0], up: [0, 0, 1], zoom: 30 },
    drawing: { background: false },
  });
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const ordinary = await iconRenderPort.render(scene(url()));
    const sourced = await iconRenderPort.render(scene(url(carrier)));
    expect(ordinary.diagnostics).toBeUndefined();
    expect(sourced.diagnostics).toEqual([{ code: "source-mesh-approximation" }]);
    const validate = new Ajv2020().compile(iconDiagnosticSchema);
    expect(validate(sourced.diagnostics![0])).toBe(true);
    expect(validate({ code: "unknown" })).toBe(false);
    expect(sourced.svgMarkup).toEqual(ordinary.svgMarkup);
    const untouched = await iconRenderPort.render(requestOf({ assetUrl: url(carrier) }));
    expect(untouched.diagnostics).toBeUndefined();
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("separate BRep drawing topology is used while the original Pack remains attached", async () => {
  const carrier = await nativeBrepCarrier();
  const positions = [-3, -2, 0, 3, -2, 0, 0, 2, 0];
  const topology = { version: 1, edges: [{ id: "base", curve: { kind: "line", origin: [-3, -2, 0], direction: [6, 0, 0], range: [0, 1] }, layer: "Authored trim" }] };
  const attached = glb(positions, [[0, 1, 2]], carrier, undefined, undefined, topology);
  const bytesOnly = glb(positions, [[0, 1, 2]], carrier);
  const displayOnly = glb(positions, [[0, 1, 2]], undefined, undefined, undefined, topology);
  const jsonLength = attached.readUInt32LE(12);
  const document = JSON.parse(attached.toString("utf8", 20, 20 + jsonLength));
  const schema = await Bun.file(new URL("../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-topology-attachment.schema.json", import.meta.url)).json();
  const schemaValidator = new Ajv2020().compile(schema);
  const { SEMIO_brep, SEMIO_brep_topology } = document.extensions;
  expect(schemaValidator(SEMIO_brep_topology)).toBe(true);
  expect(schemaValidator({ bufferView: -1 })).toBe(false);
  expect(schemaValidator({ bufferView: 1, alternate: 0 })).toBe(false);
  expect(SEMIO_brep.bufferView).not.toBe(SEMIO_brep_topology.bufferView);
  const originalView = document.bufferViews[SEMIO_brep.bufferView];
  const start = 28 + jsonLength + originalView.byteOffset;
  expect(attached.subarray(start, start + originalView.byteLength)).toEqual(carrier);
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const draw = (bytes: Buffer) => iconRenderPort.render(requestOf({ assetUrl: `data:model/gltf-binary;base64,${bytes.toString("base64")}` }));
    const paired = await draw(attached);
    expect(paired.svgMarkup).toEqual((await draw(displayOnly)).svgMarkup);
    expect(paired.svgMarkup).not.toEqual((await draw(bytesOnly)).svgMarkup);
    const conflicting = glb(positions, [[0, 1, 2]], topology, undefined, undefined, topology);
    await expect(draw(conflicting)).rejects.toThrow("conflicting drawing topology attachments");
    const overlapping = reviseGlbDocument(attached, (doc) => {
      doc.bufferViews[SEMIO_brep_topology.bufferView].byteOffset = originalView.byteOffset + 4;
    });
    await expect(draw(overlapping)).rejects.toThrow("disjoint buffer views");
    const compressedSource = reviseGlbDocument(attached, (doc) => {
      doc.bufferViews[SEMIO_brep.bufferView].extensions = { EXT_meshopt_compression: { buffer: 0 } };
    });
    await expect(draw(compressedSource)).rejects.toThrow("unstrided byte credits");
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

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

test("an admitted full B-rep GLB projects the same analytic edges as its edge representation", async () => {
  const positions = exactSolid.vertices.flatMap(({ position }) => position);
  const indices = [0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,3,7,6,3,6,2,0,4,7,0,7,3,1,2,6,1,6,5];
  const request = requestOf({
    fit: { enabled: true },
    camera: { projection: "orthographic", position: [3, -5, 2], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
    drawing: { background: false, hiddenLines: true },
  });
  const url = (payload: object) => `data:model/gltf-binary;base64,${glb(positions, [indices], payload).toString("base64")}`;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const parallelEdges = exactSolid.edges.map(({ label, start, end }) => {
      const a = new Vector3().fromArray(exactSolid.vertices[start]!.position);
      const b = new Vector3().fromArray(exactSolid.vertices[end]!.position);
      return { id: label, curve: { kind: "line", range: [0, 1], origin: a.toArray(), direction: b.sub(a).toArray() } };
    });
    const projected = await iconRenderPort.render({ ...request, assetUrl: url(exactSolid) });
    expect(parse(projected.svgMarkup!).querySelectorAll("#visible-lines path").length).toBeGreaterThan(0);
    const reference = await iconRenderPort.render({ ...request, assetUrl: url({ version: 1, edges: parallelEdges }) });
    expect(projected.svgMarkup).toBe(reference.svgMarkup);
    const disconnected = structuredClone(exactSolid);
    disconnected.edges[0]!.curve = 4096;
    await expect(iconRenderPort.render({ ...request, assetUrl: url(disconnected) })).rejects.toThrow("reference");
    const inconsistent = structuredClone(exactSolid);
    inconsistent.curves3[0]!.origin[0] = 15;
    await expect(iconRenderPort.render({ ...request, assetUrl: url(inconsistent) })).rejects.toThrow("edge endpoints");
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("a full cylindrical B-rep projects analytic circles under perspective", async () => {
  const payload = decodePayload(new TextEncoder().encode(JSON.stringify(exactCylinder)));
  expect(payload.edges.map(({ curve }) => curve.kind)).toEqual(["ellipse", "ellipse", "line"]);
  const oracle = new EllipseCurve(0, 0, 1, 1, 0, 2 * Math.PI);
  for (const [index, { curve }] of payload.edges.slice(0, 2).entries()) {
    for (const fraction of [0, 0.125, 0.25, 0.75, 1]) {
      const point = evaluate(curve, fraction * 2 * Math.PI)!;
      const expected = oracle.getPoint(fraction);
      expect(new Vector3(...point).distanceTo(new Vector3(expected.x, expected.y, index * 2))).toBeLessThan(1e-12);
    }
  }
  const mesh = new CylinderGeometry(1, 1, 2, 24).rotateX(Math.PI / 2).translate(0, 0, 1);
  const assetUrl = `data:model/gltf-binary;base64,${glb(Array.from(mesh.getAttribute("position").array), [Array.from(mesh.getIndex()!.array)], exactCylinder).toString("base64")}`;
  mesh.dispose();
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const drawing = await iconRenderPort.render(requestOf({
      assetUrl, fit: { enabled: true },
      camera: { projection: "perspective", position: [3, -5, 2], target: [0, 0, 0], up: [0, 0, 1], zoom: 1 },
      drawing: { background: false, hiddenLines: true },
    }));
    const svg = parse(drawing.svgMarkup!);
    const sampled = [...svg.querySelectorAll("#visible-lines path, #hidden-lines path")].flatMap((path) => chains(path.getAttribute("d")!));
    expect(sampled.reduce((total, chain) => total + chain.points.length, 0)).toBeGreaterThan(36);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("a complete spherical B-rep admits pole singularities and projects its exact section ellipse", async () => {
  const { radius, height, zoom, maxAreaError, scale } = fixture.analyticSphereCap;
  const payload = decodePayload(new TextEncoder().encode(JSON.stringify(exactSphere)));
  expect(payload.edges).toHaveLength(1);
  const mesh = new SphereGeometry(radius, 12, 8);
  const bytes = glb(Array.from(mesh.getAttribute("position").array), [Array.from(mesh.index!.array)], exactSphere);
  mesh.dispose();
  const assetUrl = `data:model/gltf-binary;base64,${bytes.toString("base64")}`;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const [sx, sy, sz] = scale, target: [number, number, number] = [0, -height * sy, 0];
    const request = requestOf({
      assetUrl, transform: { position: [0, 0, 0], rotation: [0, 0, 0, 1], scale },
      camera: { projection: "orthographic", position: [0, 10, 0], target, up: [0, 0, 1], zoom },
      drawing: { background: false, fill: false, visibleLines: false },
      section: { origin: target, normal: [0, 1, 0], hatch: "solid" },
    });
    const effective = Math.sqrt((radius - height) * (radius + height));
    const oracle = new EllipseCurve(0, 0, effective * sx * zoom, effective * sz * zoom).getPoints(4096);
    const path = parse((await iconRenderPort.render(request)).svgMarkup!).querySelector("#section-fills path")?.getAttribute("d");
    expect(path).toBeTruthy();
    expect(Math.abs(area(path!) - Math.abs(ShapeUtils.area(oracle)))).toBeLessThan(maxAreaError);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("the registered placed bore produces a circular section through cached render clones", async () => {
  const box = new BoxGeometry(1, 1, 1).translate(0.5, 0.5, 0.5);
  const band = decodePayload(new TextEncoder().encode(JSON.stringify(exactCylinder))).cylinder!;
  const { x, y, z, origin } = band.frame;
  const axis = new Vector3(...z);
  const local = new Matrix4().makeBasis(new Vector3(...x), axis, new Vector3(...y).negate())
    .setPosition(new Vector3(...origin).addScaledVector(axis, (band.lower + band.upper) / 2));
  const bore = new CylinderGeometry(band.radius, band.radius, band.upper - band.lower, 16).applyMatrix4(local);
  const asset = (geometry: BufferGeometry, payload: object) => {
    const bytes = glb(Array.from(geometry.getAttribute("position").array), [Array.from(geometry.index!.array)], payload);
    return "data:model/gltf-binary;base64," + bytes.toString("base64");
  };
  const zoom = 200, radius = 0.25;
  const request: IconRenderRequest = {
    sources: [
      { id: "stock", assetUrl: asset(box, exactSolid) },
      { id: "bore", assetUrl: asset(bore, exactCylinder), role: "cutter",
        transform: { position: [0.5, 0.5, 0.5], rotation: [0, 0, 0, 1], scale: [radius, 1, radius] } },
    ],
    width: 240, height: 240, format: "svg",
    camera: { projection: "orthographic", position: [0.5, 12, 0.5], target: [0.5, -0.5, 0.5], up: [0, 0, 1], zoom },
    drawing: { background: false, fill: false, visibleLines: false },
    section: { origin: [0, -0.5, 0], normal: [0, 1, 0], hatch: "solid" },
  };
  box.dispose();
  bore.dispose();
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    let first: string | undefined;
    for (let render = 0; render < 2; render++) {
      const styled = render === 0 ? request : { ...request, material: { color: "#2050c0" } };
      const result = await iconRenderPort.render(styled);
      const path = parse(result.svgMarkup!).querySelector("#section-fills path")?.getAttribute("d");
      expect(path).toBeTruthy();
      if (first === undefined) first = path!;
      else expect(path).toBe(first);
      const boundaries = loops(path!);
      expect(boundaries).toHaveLength(2);
      expect(boundaries.some(points => points.every(([px, py]) => Math.abs(Math.hypot(px, py) - radius * zoom) < 0.08))).toBe(true);
      near(area(path!), (1 - Math.PI * radius ** 2) * zoom ** 2, "box section less the bore");
    }
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("the registered cut preview draws two off-center spherical cavity holes", async () => {
  const mesh = new SphereGeometry(1, 16, 12);
  const bytes = glb(Array.from(mesh.getAttribute("position").array), [Array.from(mesh.index!.array)], exactSphere);
  mesh.dispose();
  const assetUrl = "data:model/gltf-binary;base64," + bytes.toString("base64");
  const zoom = 100;
  const request: IconRenderRequest = {
    sources: [
      { id: "stock", assetUrl },
      { id: "left", assetUrl, role: "cutter", transform: { position: [-0.39, 0, 0.1], rotation: [0, 0, 0, 1], scale: [0.22, 0.22, 0.22] } },
      { id: "right", assetUrl, role: "cutter", transform: { position: [0.38, 0.1, -0.16], rotation: [0, 0, 0, 1], scale: [0.27, 0.27, 0.27] } },
    ],
    width: 240, height: 240, format: "svg",
    camera: { projection: "orthographic", position: [0, 12, 0], target: [0, 0, 0], up: [0, 0, 1], zoom },
    drawing: { background: false, fill: false, visibleLines: false },
    section: { origin: [0, 0, 0], normal: [0, 1, 0], hatch: "solid" },
  };
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const result = await iconRenderPort.render(request);
    const path = parse(result.svgMarkup!).querySelector("#section-fills path")?.getAttribute("d");
    expect(path).toBeTruthy();
    const boundaries = loops(path!);
    expect(boundaries).toHaveLength(3);
    const circles = [[0, 0, zoom], [39, -10, 22], [-38, 16, zoom * Math.sqrt(0.27 ** 2 - 0.1 ** 2)]];
    for (const [x, y, radius] of circles) {
      expect(boundaries.some(points => points.every(([px, py]) => Math.abs(Math.hypot(px - x!, py - y!) - radius!) < 0.08))).toBe(true);
    }
    const oracle = Math.PI * zoom ** 2 * (1 - 0.22 ** 2 - (0.27 ** 2 - 0.1 ** 2));
    expect(Math.abs(area(path!) - oracle)).toBeLessThan(38);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("the registered cut preview combines a spherical recess and a separate cavity", async () => {
  const mesh = new SphereGeometry(1, 16, 12);
  const bytes = glb(Array.from(mesh.getAttribute("position").array), [Array.from(mesh.index!.array)], exactSphere);
  mesh.dispose();
  const assetUrl = "data:model/gltf-binary;base64," + bytes.toString("base64");
  const distance = 0.84, cutter = 0.5, cavity = 0.21, zoom = 100;
  const request: IconRenderRequest = {
    sources: [
      { id: "stock", assetUrl },
      { id: "open", assetUrl, role: "cutter", transform: { position: [distance, 0, 0], rotation: [0, 0, 0, 1], scale: [cutter, cutter, cutter] } },
      { id: "closed", assetUrl, role: "cutter", transform: { position: [-0.38, 0, 0.12], rotation: [0, 0, 0, 1], scale: [cavity, cavity, cavity] } },
    ],
    width: 240, height: 240, format: "svg",
    camera: { projection: "orthographic", position: [0, 12, 0], target: [0, 0, 0], up: [0, 0, 1], zoom },
    drawing: { background: false, fill: false, visibleLines: false },
    section: { origin: [0, 0, 0], normal: [0, 1, 0], hatch: "solid" },
  };
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const result = await iconRenderPort.render(request);
    const path = parse(result.svgMarkup!).querySelector("#section-fills path")?.getAttribute("d");
    expect(path).toBeTruthy();
    expect(loops(path!)).toHaveLength(2);
    const radical = (distance ** 2 + 1 - cutter ** 2) / (2 * distance);
    const height = Math.sqrt(1 - radical ** 2);
    const overlap = Math.acos(radical) + cutter ** 2 * Math.acos((distance - radical) / cutter) - distance * height;
    const expected = (Math.PI - overlap - Math.PI * cavity ** 2) * zoom ** 2;
    expect(Math.abs(area(path!) - expected)).toBeLessThan(80);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("a complete toroidal B-rep preserves the annular hole and both meridional components", async () => {
  const { major, minor, tubeFacets, ringFacets, zoom, maxAreaError, offset, scale, meridianAzimuths, parallelOffsets, bodyOffsets, tilted, tiltedPerspective } = fixture.analyticTorusCap;
  const mesh = new TorusGeometry(major, minor, tubeFacets, ringFacets);
  const positions = Array.from(mesh.getAttribute("position").array), indices = Array.from(mesh.index!.array);
  const bytes = glb(positions, [indices], exactTorus);
  const faceted = `data:model/gltf-binary;base64,${glb(positions, [indices]).toString("base64")}`;
  mesh.dispose();
  const assetUrl = `data:model/gltf-binary;base64,${bytes.toString("base64")}`;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  const ellipseArea = (xRadius: number, yRadius: number) => Math.abs(ShapeUtils.area(new EllipseCurve(0, 0, xRadius * zoom, yRadius * zoom).getPoints(4096)));
  const measure = async (target: Vector3, normal: Vector3, stretch: [number, number, number], asset = assetUrl) => {
    const shot = requestOf({
      assetUrl: asset, transform: { position: [0, 0, 0], rotation: [0, 0, 0, 1], scale: stretch },
      camera: { projection: "orthographic", position: target.clone().addScaledVector(normal, 10).toArray(), target: target.toArray(), up: [0, 0, 1], zoom },
      drawing: { background: false, fill: false, visibleLines: false },
      section: { origin: target.toArray(), normal: normal.toArray(), hatch: "solid" },
    });
    const markup = parse((await iconRenderPort.render(shot)).svgMarkup!);
    const paths = [...markup.querySelectorAll("#section-fills path")].map(path => path.getAttribute("d")!);
    return { area: paths.reduce((sum, path) => sum + area(path), 0), loops: paths.flatMap(loops).length, components: paths.length };
  };
  try {
    for (const height of [0, offset]) {
      const tube = Math.sqrt(minor * minor - height * height);
      const annulus = await measure(new Vector3(0, -height, 0), new Vector3(0, 1, 0), [1, 1, 1]);
      expect([annulus.components, annulus.loops]).toEqual([1, 2]);
      expect(Math.abs(annulus.area - ellipseArea(major + tube, major + tube) + ellipseArea(major - tube, major - tube))).toBeLessThan(maxAreaError);
    }
    for (const azimuth of meridianAzimuths) {
      const normal = new Vector3(Math.cos(azimuth), 0, Math.sin(azimuth));
      const [sx, sy, sz] = scale;
      const stretch = sx * sz / Math.hypot(sx * normal.x, sz * normal.z);
      const meridian = await measure(new Vector3(), normal, scale);
      expect([meridian.components, meridian.loops]).toEqual([2, 2]);
      expect(Math.abs(meridian.area - 2 * ellipseArea(minor * sy, minor * stretch)), String(azimuth)).toBeLessThan(maxAreaError);
    }
    for (const distance of parallelOffsets) {
      const curve = new EllipseCurve(major, 0, minor, minor).getPoints(4096);
      const points = curve.map(({ x: radius, y: height }) => new Vector2(Math.sqrt(radius * radius - distance * distance) * zoom, height * zoom));
      const parallel = await measure(new Vector3(distance, 0, 0), new Vector3(1, 0, 0), [1, 1, 1]);
      expect([parallel.components, parallel.loops]).toEqual([2, 2]);
      expect(Math.abs(parallel.area - 2 * Math.abs(ShapeUtils.area(points))), String(distance)).toBeLessThan(maxAreaError);
    }
    for (const distance of bodyOffsets) {
      const extent = Math.sqrt((major + minor) ** 2 - distance ** 2);
      const upper = Array.from({ length: 4097 }, (_, index) => {
        const x = extent * (2 * index / 4096 - 1);
        const radial = Math.hypot(distance, x);
        return new Vector2(x * zoom, Math.sqrt(Math.max(0, minor ** 2 - (radial - major) ** 2)) * zoom);
      });
      const expected = Math.abs(ShapeUtils.area([...upper, ...[...upper].reverse().map(({ x, y }) => new Vector2(x, -y))]));
      const connected = await measure(new Vector3(distance, 0, 0), new Vector3(1, 0, 0), [1, 1, 1]);
      expect([connected.components, connected.loops]).toEqual([1, 1]);
      expect(Math.abs(connected.area - expected), String(distance)).toBeLessThan(maxAreaError);
    }
    for (const sample of tilted) {
      const axial = Math.sqrt(1 - sample.radial ** 2);
      const normal = new Vector3(sample.radial, -axial, 0), target = normal.clone().multiplyScalar(sample.offset);
      const section = await measure(target, normal, [1, 1, 1]);
      expect([section.components, section.loops]).toEqual([sample.components, sample.loops]);
      let expected = 0;
      const count = 16384, step = 2 * minor / count;
      for (let index = 0; index < count; index++) {
        const height = -minor + (index + 0.5) * step;
        const x = (sample.offset - axial * height) / sample.radial;
        const tube = Math.sqrt(minor ** 2 - height ** 2), outer = major + tube, inner = major - tube;
        if (Math.abs(x) >= outer) continue;
        const far = Math.sqrt(outer ** 2 - x ** 2), near = Math.abs(x) < inner ? Math.sqrt(inner ** 2 - x ** 2) : 0;
        expected += 2 * (far - near) * step * zoom ** 2 / sample.radial;
      }
      expect(Math.abs(section.area - expected), JSON.stringify(sample)).toBeLessThan(maxAreaError);
    }
    const tiltedShot = tilted[0]!, tiltedAxial = Math.sqrt(1 - tiltedShot.radial ** 2);
    const tiltedNormal = new Vector3(tiltedShot.radial, -tiltedAxial, 0), tiltedTarget = tiltedNormal.clone().multiplyScalar(tiltedShot.offset);
    const smooth = await measure(tiltedTarget, tiltedNormal, [1, 1, 1]);
    const meshOnly = await measure(tiltedTarget, tiltedNormal, [1, 1, 1], faceted);
    expect(Math.abs(smooth.area - meshOnly.area)).toBeGreaterThan(maxAreaError);

    const scaled = tiltedPerspective, [sx, sy, sz] = scaled.scale;
    const c = Math.sqrt(1 - scaled.radial ** 2);
    const scaledNormal = new Vector3(scaled.radial / sx, -c / sy, 0);
    const scaledTarget = scaledNormal.clone().multiplyScalar(scaled.offset / scaledNormal.lengthSq());
    scaledNormal.normalize();
    const request = requestOf({
      assetUrl, transform: { position: [0, 0, 0], rotation: [0, 0, 0, 1], scale: scaled.scale },
      camera: { projection: "perspective", position: scaledTarget.clone().addScaledVector(scaledNormal, 10).toArray(), target: scaledTarget.toArray(), up: [0, 0, 1], zoom: scaled.zoom },
      drawing: { background: false, fill: false, visibleLines: false },
      section: { origin: scaledTarget.toArray(), normal: scaledNormal.toArray(), hatch: "solid" },
    });
    const camera = buildIconCamera(request);
    camera.updateMatrixWorld(true);
    const project = (height: number, along: number) => {
      const x = (scaled.offset - c * height) / scaled.radial;
      const ndc = new Vector3(sx * x, -sy * height, sz * along).project(camera);
      return new Vector2(ndc.x * request.width / 2, ndc.y * request.height / 2);
    };
    let projectedArea = 0;
    for (let index = 0; index < 4096; index++) {
      const a = -minor + 2 * minor * index / 4096, b = -minor + 2 * minor * (index + 1) / 4096;
      const mid = (a + b) / 2, x = (scaled.offset - c * mid) / scaled.radial;
      const tube = Math.sqrt(minor ** 2 - mid ** 2);
      const far = Math.sqrt(Math.max(0, (major + tube) ** 2 - x ** 2)), near = Math.sqrt(Math.max(0, (major - tube) ** 2 - x ** 2));
      for (const [left, right] of [[-far, -near], [near, far]] as const) {
        projectedArea += Math.abs(ShapeUtils.area([project(a, left), project(a, right), project(b, right), project(b, left)]));
      }
    }
    const capPaths = [...parse((await iconRenderPort.render(request)).svgMarkup!).querySelectorAll("#section-fills path")];
    const svgArea = capPaths.reduce((sum, path) => sum + area(path.getAttribute("d")!), 0);
    expect(Math.abs(svgArea - projectedArea)).toBeLessThan(maxAreaError);

  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("a complete conical B-rep makes smooth caps and preserves the base chord", async () => {
  const { facets, radius, height, zoom, cuts, maxAreaError } = fixture.analyticConeCap;
  const mesh = new ConeGeometry(radius, height, facets, 1).rotateX(Math.PI / 2).translate(0, 0, height / 2);
  const bytes = glb(Array.from(mesh.getAttribute("position").array), [Array.from(mesh.index!.array)], exactCone);
  mesh.dispose();
  const assetUrl = `data:model/gltf-binary;base64,${bytes.toString("base64")}`;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    for (const cut of cuts) {
      const [sx, sy, sz] = cut.scale ?? [1, 1, 1];
      const apex = new Vector3(0, -height * sy, 0);
      const target = new Vector3(cut.offset ?? 0, -cut.height * sy, 0), normal = new Vector3(cut.tilt, -(cut.axial ?? 1), 0).normalize();
      const plane = new Plane().setFromNormalAndCoplanarPoint(normal, target);
      const shot = requestOf({
        assetUrl,
        transform: { position: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [sx, sy, sz] },
        camera: { projection: cut.perspective ? "perspective" : "orthographic", position: target.clone().addScaledVector(normal, 10).toArray(), target: target.toArray(), up: [0, 0, 1], zoom: cut.perspective ? 1.5 : zoom },
        drawing: { background: false, fill: false, visibleLines: false },
        section: { origin: target.toArray(), normal: normal.toArray(), hatch: "solid" },
      });
      const camera = buildIconCamera(shot);
      camera.updateMatrixWorld(true);
      const points: Vector2[] = [];
      const record = (at: Vector3 | null) => {
        if (!at) return;
        const { x, y } = at.project(camera);
        points.push(new Vector2(x * shot.width / 2, y * shot.height / 2));
      };
      const rim = new EllipseCurve(0, 0, radius, radius).getPoints(4096).map(({ x, y }) => new Vector3(x * sx, 0, y * sz));
      const throughApex = Math.abs(plane.distanceToPoint(apex)) < 1e-10;
      if (throughApex) record(apex);
      for (let index = 0; index + 1 < rim.length; index++) {
        const first = rim[index]!, next = rim[index + 1]!;
        if (!throughApex) record(plane.intersectLine(new Line3(apex, first), new Vector3()));
        record(plane.intersectLine(new Line3(first, next), new Vector3()));
      }
      const expected = Math.abs(ShapeUtils.area(points));
      const svg = parse((await iconRenderPort.render(shot)).svgMarkup!);
      const path = svg.querySelector("#section-fills path")?.getAttribute("d");
      if (cut.empty) {
        expect(expected).toBe(0);
        expect(path).toBeUndefined();
        continue;
      }
      expect(path).toBeTruthy();
      if (cut.perspective) expect(chains(path!)[0]!.points.length).toBeGreaterThan(facets + 4);
      expect(Math.abs(area(path!) - expected), JSON.stringify(cut)).toBeLessThan(maxAreaError);
    }
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("an admitted cylindrical B-rep makes a smooth oblique cap over a coarse fallback", async () => {
  const { facets, radius, height, tilt, zoom, maxAreaError } = fixture.analyticCap;
  const mesh = new CylinderGeometry(radius, radius, height, facets, 1).rotateX(Math.PI / 2).translate(0, 0, height / 2);
  const positions = Array.from(mesh.getAttribute("position").array), indices = Array.from(mesh.getIndex()!.array);
  mesh.dispose();
  const origin: [number, number, number] = [0, -height / 2, 0];
  const planeNormal: [number, number, number] = [tilt, -1, 0];
  const eye = new Vector3(...origin).addScaledVector(new Vector3(...planeNormal), 10).toArray();
  const request = requestOf({
    camera: { projection: "orthographic", position: eye, target: origin, up: [0, 0, 1], zoom },
    drawing: { background: false, fill: false, visibleLines: false },
    section: { origin, normal: planeNormal, hatch: "solid" },
  });
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  async function area(payload: object, shot = request): Promise<number> {
    const assetUrl = `data:model/gltf-binary;base64,${glb(positions, [indices], payload).toString("base64")}`;
    const drawing = await iconRenderPort.render({ ...shot, assetUrl });
    const shape = parse(drawing.svgMarkup!).querySelector("#section-fills path");
    expect(shape).not.toBeNull();
    const path = chains(shape!.getAttribute("d")!)[0]!.points;
    return Math.abs(path.reduce((sum, point, index) => {
      const next = path[(index + 1) % path.length]!;
      return sum + point[0] * next[1] - next[0] * point[1];
    }, 0)) / 2;
  }
  try {
    const oracle = (a: number, b: number) => ShapeUtils.area(new EllipseCurve(0, 0, a, b).getPoints(4096));
    const expected = oracle(radius * Math.hypot(1, tilt) * zoom, radius * zoom);
    expect(Math.abs(await area(exactCylinder) - expected)).toBeLessThan(maxAreaError);
    const mismatchedTrim = structuredClone(exactCylinder);
    Object.assign(mismatchedTrim.curves2[1]!, { direction: [1.5, 0] });
    const faceted = facets / 2 * radius * radius * Math.sin(2 * Math.PI / facets) * Math.hypot(1, tilt) * zoom * zoom;
    expect(Math.abs(await area(mismatchedTrim) - faceted)).toBeLessThan(3);
    const position: [number, number, number] = [4, -2, 3];
    const scale: [number, number, number] = [1.5, 0.8, 1.2];
    const centre: [number, number, number] = [position[0], position[1] - height * scale[1] / 2, position[2]];
    const placed = requestOf({
      ...request,
      transform: { position, scale, rotation: [0, 0, 0, 1] },
      camera: { ...request.camera, position: [centre[0], centre[1] - 10, centre[2]], target: centre, zoom: 48 },
      section: { origin: centre, normal: [0, -1, 0], hatch: "solid" },
    });
    expect(Math.abs(await area(exactCylinder, placed) - oracle(radius * scale[0] * 48, radius * scale[2] * 48))).toBeLessThan(maxAreaError);
    for (const cut of fixture.analyticCap.endCuts) {
      const target: [number, number, number] = [0, -cut.height, 0];
      const normal: [number, number, number] = [cut.tilt, -1, 0];
      const sectioned = requestOf({
        ...request,
        camera: { ...request.camera, position: new Vector3(...target).addScaledVector(new Vector3(...normal), 10).toArray(), target },
        section: { origin: target, normal, hatch: "solid" },
      });
      const disk = new EllipseCurve(0, 0, 1, 1).getPoints(2048).map(({ x, y }): [number, number] => [x, y]);
      const minimum = (cut.height - height) / (radius * cut.tilt), maximum = cut.height / (radius * cut.tilt);
      const strip = [[minimum, -2], [maximum, -2], [maximum, 2], [minimum, 2], [minimum, -2]] as [number, number][];
      const [reference] = polygonClipping.intersection([disk], [strip]);
      const region = ShapeUtils.area(reference![0]!.map(([x, y]) => new Vector2(x, y)));
      const expected = Math.abs(region) * radius * radius * Math.hypot(1, cut.tilt) * zoom * zoom;
      expect(Math.abs(await area(exactCylinder, sectioned) - expected)).toBeLessThan(maxAreaError);
    }
    const offset = 0.35;
    for (const lean of [0, 0.00001]) {
      const target: [number, number, number] = [offset + lean * height / 2, -height / 2, 0];
      const normal: [number, number, number] = [1, lean, 0];
      const parallel = requestOf({
        ...request,
        camera: { ...request.camera, position: new Vector3(...target).addScaledVector(new Vector3(...normal), 10).toArray(), target },
        section: { origin: [offset, 0, 0], normal, hatch: "solid" },
      });
      const side = Array.from({ length: 129 }, (_, index) => {
        const h = index * height / 128;
        return new Vector2(h * Math.hypot(1, lean) * zoom, Math.sqrt(radius * radius - (offset + lean * h) ** 2) * zoom);
      });
      const matching = [...side].reverse().map(({ x, y }) => new Vector2(x, -y));
      const expected = Math.abs(ShapeUtils.area([...side, ...matching]));
      expect(Math.abs(await area(exactCylinder, parallel) - expected)).toBeLessThan(3);
    }
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("a nearly tangent section keeps analytic linework between two removed endpoints", async () => {
  const { range, planeX, zoom } = fixture.analyticHalfSpace;
  const curve = { kind: "ellipse", center: [0, 0, 0], majorAxis: [1, 0, 0], minorAxis: [0, 1, 0], range };
  const payload = { version: 1, edges: [{ id: "rim", layer: "Rim", curve }] };
  const bytes = glb([-2,-1,0, -1,-1,0, -1,1,0], [[0, 1, 2]], payload);
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const drawing = await iconRenderPort.render(requestOf({
      assetUrl: `data:model/gltf-binary;base64,${bytes.toString("base64")}`,
      camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom },
      drawing: { background: false, fill: false, visibleWidth: 0.1 },
      section: { origin: [planeX, 0, 0], normal: [-1, 0, 0], hatch: "none" },
    }));
    const visible = parse(drawing.svgMarkup!).querySelector('#visible-lines [data-layer="Rim"] path');
    expect(visible).not.toBeNull();
    const points = chains(visible!.getAttribute("d")!).flatMap(({ points }) => points).sort((a, b) => a[1] - b[1]);
    const oracle = new EllipseCurve(0, 0, 1, 1, 0, Math.acos(planeX));
    expect(points[0]![0]).toBeCloseTo(oracle.getPoint(1).x * zoom, 3);
    expect(points[0]![1]).toBeCloseTo(-oracle.getPoint(1).y * zoom, 3);
    expect(points.at(-1)![1]).toBeCloseTo(oracle.getPoint(1).y * zoom, 3);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("ordered duplicate GLB instances keep independent poses, alpha and certified edges", async () => {
  const edges = { version: 1, edges: [{ id: "base", curve: { kind: "line", origin: [-3, -2, 0], direction: [6, 0, 0], range: [0, 1] }, layer: "Trim" }] };
  const bytes = glb([-3, -2, 0, 3, -2, 0, 0, 2, 0], [[0, 1, 2]], edges);
  const assetUrl = `data:model/gltf-binary;base64,${bytes.toString("base64")}`;
  const request: IconRenderRequest = {
    sources: [-6, 6].map((x, index) => ({ id: `part-${index}`, assetUrl, opacity: index ? 1 : 0.4,
      transform: { position: [x, 0, 0], scale: [1, 1, 1], rotation: [0, 0, 0, 1] } })),
    width: 240, height: 200, format: "svg",
    camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 10 },
    drawing: { background: false },
  };
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const progress: [number, number][] = [];
    const { svgMarkup } = await iconRenderPort.render(request, undefined, (completed, total) => progress.push([completed, total]));
    const svg = parse(svgMarkup!);
    const trims = [...svg.querySelectorAll('#visible-lines [data-layer="Trim"] path')].flatMap((path) => chains(path.getAttribute("d")!));
    expect(trims.map((chain) => chain.points.sort((a, b) => a[0] - b[0])).sort((a, b) => a[0]![0] - b[0]![0])).toEqual([
      [[-90, 20], [-30, 20]], [[30, 20], [90, 20]],
    ]);
    expect(svg.querySelectorAll('#fills path[fill-opacity="0.4"]')).toHaveLength(1);
    expect(progress).toEqual([[0, 5], [2, 5], [3, 5], [4, 5], [5, 5]]);
    const blank = await iconRenderPort.render({ ...request, sources: [] });
    expect(parse(blank.svgMarkup!).querySelectorAll("path")).toHaveLength(0);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("the exported GLB applies each BRep drawing in its own placed frame", async () => {
  const carrier = await nativeBrepCarrier();
  const topology = { version: 1, edges: [{ id: "base", curve: { kind: "line", origin: [-3, -2, 0], direction: [6, 0, 0], range: [0, 1] }, layer: "Placed trim" }] };
  const input = glb([-3, -2, 0, 3, -2, 0, 0, 2, 0], [[0, 1, 2]], carrier, undefined, undefined, topology);
  const url = (bytes: Buffer) => "data:model/gltf-binary;base64," + bytes.toString("base64");
  const assetUrl = url(input);
  const request: IconRenderRequest = {
    sources: [-6, 6].map((x, index) => ({ id: "placed-" + index, assetUrl,
      transform: { position: [x, 0, 0], scale: [1, 1, 1], rotation: [0, 0, 0, 1] } })),
    width: 240, height: 200, format: "svg",
    camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 10 },
    drawing: { background: false },
  };
  const parts = request.sources!.map(({ id, transform }) => ({ name: id, url: assetUrl,
    translation: transform!.position as [number, number, number], rotation: [0, 0, 0, 1] as [number, number, number, number], scale: [1, 1, 1] as [number, number, number] }));
  const exported = await writeMeshPartsV1({ format: "glb", parts }, { signal: new AbortController().signal, read: async () => input, progress: () => {} });
  const output = Buffer.from(await exported.arrayBuffer());
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const readTrim = (svg: string) => [...parse(svg).querySelectorAll('#visible-lines [data-layer="Placed trim"] path')]
      .flatMap((path) => chains(path.getAttribute("d")!))
      .map((chain) => chain.points.sort((a, b) => a[0] - b[0])).sort((a, b) => a[0]![0] - b[0]![0]);
    const separate = await iconRenderPort.render(request);
    const combined = await iconRenderPort.render({ ...request, sources: undefined, assetUrl: url(output) });
    expect(readTrim(separate.svgMarkup!)).toEqual([[[-90, 20], [-30, 20]], [[30, 20], [90, 20]]]);
    expect(readTrim(combined.svgMarkup!)).toEqual(readTrim(separate.svgMarkup!));
    const rejected = async (revise: Parameters<typeof reviseGlbDocument>[1], error: string) => {
      const badUrl = url(reviseGlbDocument(output, revise));
      await expect(iconRenderPort.render({ ...request, sources: undefined, assetUrl: badUrl })).rejects.toThrow(error);
    };
    await rejected(({ extensions, bufferViews }) => {
      const [first, second] = extensions.SEMIO_brep_assembly.parts;
      bufferViews[second.topologyBufferView].byteOffset = bufferViews[first.topologyBufferView].byteOffset;
    }, "disjoint buffer views");
    await rejected(({ extensions, nodes }) => {
      const [{ node }] = extensions.SEMIO_brep_assembly.parts;
      nodes[node].children.push(node);
    }, "scene ownership is invalid");
    await rejected(({ extensions }) => {
      const [{ sourceBufferView }] = extensions.SEMIO_brep_assembly.parts;
      extensions.SEMIO_brep = { bufferView: sourceBufferView };
    }, "conflicts with whole-model attachments");
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("fitting includes visible certified edges beyond the tessellated mesh", async () => {
  const { positions, minimumLength, ...line } = fixture.analyticFit;
  const edges = { version: 1, edges: [{ id: "outside", curve: { kind: "line", ...line }, layer: "Trim" }] };
  const url = (payload?: object) => `data:model/gltf-binary;base64,${glb(positions, [[0, 1, 2]], payload).toString("base64")}`;
  const request = requestOf({
    fit: { enabled: true, padding: 1.15 },
    camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
    drawing: { background: false },
  });
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const { svgMarkup } = await iconRenderPort.render({ ...request, assetUrl: url(edges) });
    const trim = parse(svgMarkup!).querySelector('#visible-lines [data-layer="Trim"] path');
    expect(trim).not.toBeNull();
    const actual = chains(trim!.getAttribute("d")!).flatMap(({ points }) => points).sort((a, b) => a[0] - b[0]);
    const size = new Vector3(11, 0, 2).length() / 2;
    const reference = buildIconCamera(request, { ...request.camera, position: [4.5, -20, 0], target: [4.5, 0, 0], zoom: Math.min(request.width, request.height) / (2 * size * 1.15) });
    reference.updateMatrixWorld();
    const projected = line.range.map((parameter) => new Vector3(...line.origin).addScaledVector(new Vector3(...line.direction), parameter).project(reference).x * request.width / 2);
    expect(actual[0]![0]).toBeCloseTo(projected[0]!, 3);
    expect(actual.at(-1)![0]).toBeCloseTo(projected[1]!, 3);
    expect(actual.at(-1)![0] - actual[0]![0]).toBeGreaterThan(minimumLength);
    const hidden = await iconRenderPort.render({ ...request, assetUrl: url(edges), drawing: { ...request.drawing, layerMappings: [{ source: "Trim", visible: false }] } });
    const bare = await iconRenderPort.render({ ...request, assetUrl: url() });
    const hiddenDrawing = parse(hidden.svgMarkup!);
    expect(hiddenDrawing.querySelector('[data-layer="Trim"]')).toBeNull();
    expect(hiddenDrawing.querySelector("#fills path")?.getAttribute("d")).toBe(parse(bare.svgMarkup!).querySelector("#fills path")?.getAttribute("d"));
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("certified bounds enclose affine ellipse extrema and the active spline trim", async () => {
  const { arc, spline } = fixture.analyticCurves;
  const world = new Matrix4().makeRotationZ(0.35).scale(new Vector3(1.25, 0.9, 2)).setPosition(5, 6, 9);
  const bounds = (curve: AnalyticCurve, matrix = world) => certifiedEdgeBounds([
    { source: new Group(), matrixWorld: () => matrix.elements, payload: { version: 1, edges: [{ id: "trim", curve }] } },
  ], new Set(), new Slices());
  const fittedArc = await bounds(arc);
  const oracle = new EllipseCurve(arc.center[0], arc.center[1], arc.majorAxis[0], arc.minorAxis[1], arc.range[1], arc.range[0]);
  const sampled = new Box3().setFromPoints(oracle.getPoints(4096).map(({ x, y }) => new Vector3(x, y, arc.center[2]).applyMatrix4(world)));
  expect(fittedArc.min.distanceTo(sampled.min)).toBeLessThan(1e-6);
  expect(fittedArc.max.distanceTo(sampled.max)).toBeLessThan(1e-6);
  const fittedSpline = await bounds(spline, new Matrix4());
  const splineOracle = new NURBSCurve(spline.degree, spline.knots, spline.controlPoints.map(([x, y, z], index) => new Vector4(x, y, z, spline.weights[index]!)));
  for (let index = 0; index <= 64; index++) {
    const parameter = (spline.range[0] + (spline.range[1] - spline.range[0]) * index / 64) / 3;
    expect(fittedSpline.containsPoint(splineOracle.getPoint(parameter))).toBe(true);
  }
  expect(fittedSpline.min.toArray()).toEqual([0, 0, 0]);
  expect(fittedSpline.max.toArray()).toEqual([4, 2, 0]);
});

test("drawing order controls the painted winner for shared coplanar source faces", async () => {
  const positions = [-2, -2, 0, 2, -2, 0, 0, 2, 0];
  const asset = (id: string, color: [number, number, number, number]) => ({
    id,
    assetUrl: `data:model/gltf-binary;base64,${glb(positions, [[0, 1, 2]], undefined, id, color).toString("base64")}`,
  });
  const red = asset("Red", [1, 0, 0, 1]);
  const green = asset("Green", [0, 1, 0, 1]);
  const context = requestOf({
    camera: { projection: "orthographic", position: [0, -5, 0], target: [0, 0, 0], zoom: 30, up: [0, 0, 1] },
    drawing: { background: false, fillStyle: "flat", visibleLines: false, outlineLines: false },
  });
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    for (const [sources, expected] of [[[red, green], [255, 0, 0, 255]], [[green, red], [0, 255, 0, 255]]] as const) {
      const { svgMarkup } = await iconRenderPort.render({ ...context, assetUrl: undefined, transform: undefined, sources });
      const { data, info } = await sharp(Buffer.from(pixelSized(svgMarkup!))).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      const offset = (Math.floor(info.height / 2) * info.width + Math.floor(info.width / 2)) * info.channels;
      expect([...data.subarray(offset, offset + 4)]).toEqual([...expected]);
      expect(parse(svgMarkup!).querySelector("#fills g")?.getAttribute("data-layer")).toBe(sources[0].id);
    }
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("frustum clipping writes a five-corner outline beyond the original triangle capacity", async () => {
  const { width, height, zoom, positions, outline } = fixture.clippedFace;
  const assetUrl = `data:model/gltf-binary;base64,${glb(positions, [[0, 1, 2]]).toString("base64")}`;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const request = requestOf({
      assetUrl, width, height,
      camera: { projection: "orthographic", position: [0, -5, 0], target: [0, 0, 0], up: [0, 0, 1], zoom },
      drawing: { background: false, visibleLines: false, outlineLines: false },
    });
    const { svgMarkup } = await iconRenderPort.render(request);
    const polygon = parse(svgMarkup!).querySelector("#fills path");
    const corners = chains(polygon!.getAttribute("d")!).flatMap(({ points }) => points.slice(0, -1)).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    expect(corners).toEqual(outline.map(([x, y]): [number, number] => [x!, y!]));
    const { data, info } = await sharp(Buffer.from(pixelSized(svgMarkup!))).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect(data[(70 * info.width + 40) * 4 + 3]).toBe(255);
    expect(data[(12 * info.width + 3) * 4 + 3]).toBe(0);
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("the decoded model cache evicts old imports and keeps a large working assembly ready", async () => {
  const { assetCount, recentIndex } = fixture.modelCache;
  const assets = Array.from({ length: assetCount }, (_, index) => ({ id: `${index}`, assetUrl: `/decoded-cache/${index}.glb` }));
  const bytes = glb([-1,-1,0, 1,-1,0, 0,1,0], [[0, 1, 2]]);
  const requests = new Map<string, number>();
  const documentBefore = Object.getOwnPropertyDescriptor(globalThis, "document");
  const originalFetch = globalThis.fetch;
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  globalThis.fetch = Object.assign(async (input: RequestInfo | URL, init?: RequestInit) => {
    const path = new URL(input instanceof Request ? input.url : input).pathname;
    if (!path.startsWith("/decoded-cache/")) return originalFetch(input, init);
    requests.set(path, (requests.get(path) ?? 0) + 1);
    return new Response(new Uint8Array(bytes), { headers: { "content-type": "model/gltf-binary" } });
  }, originalFetch);
  const request = requestOf({ width: 40, height: 40, drawing: { background: false, fill: false, visibleLines: false, outlineLines: false } });
  try {
    await iconRenderPort.render({ ...request, assetUrl: undefined, transform: undefined, sources: assets });
    expect(requests.size).toBe(assetCount);
    await iconRenderPort.render({ ...request, assetUrl: undefined, transform: undefined, sources: [...assets].reverse(), camera: { ...request.camera, zoom: 2 } });
    expect([...requests.values()].reduce((total, count) => total + count, 0)).toBe(assetCount);
    const latest = assets[recentIndex]!.assetUrl;
    await iconRenderPort.render({ ...request, assetUrl: latest });
    expect(requests.get(latest)).toBe(1);
    const oldest = assets[0]!.assetUrl;
    await iconRenderPort.render({ ...request, assetUrl: oldest });
    expect(requests.get(oldest)).toBe(2);
  } finally {
    globalThis.fetch = originalFetch;
    if (documentBefore) Object.defineProperty(globalThis, "document", documentBefore);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("cancelling one drawing keeps a shared model download alive for the other drawing", async () => {
  const bytes = glb([-1,-1,0, 1,-1,0, 0,1,0], [[0, 1, 2]]);
  const originalFetch = globalThis.fetch;
  const documentBefore = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  const assetUrl = "/decoded-cache/shared-cancel.glb";
  let requests = 0;
  let finish!: () => void;
  let start!: (signal: AbortSignal) => void;
  const begun = new Promise<AbortSignal>((resolve) => { start = resolve; });
  globalThis.fetch = Object.assign(async (input: RequestInfo | URL, init?: RequestInit) => {
    const path = new URL(input instanceof Request ? input.url : input).pathname;
    if (path !== assetUrl) return originalFetch(input, init);
    requests++;
    return new Promise<Response>((resolve, reject) => {
      const signal = init?.signal!;
      const abort = () => reject(signal.reason);
      signal.addEventListener("abort", abort, { once: true });
      finish = () => {
        signal.removeEventListener("abort", abort);
        resolve(new Response(new Uint8Array(bytes)));
      };
      start(signal);
    });
  }, originalFetch);
  const controller = new AbortController();
  try {
    const request = requestOf({ assetUrl });
    const cancelled = iconRenderPort.render(request, controller.signal);
    const finished = iconRenderPort.render({ ...request, width: 80 });
    const transport = await begun;
    controller.abort(new Error("preview replaced"));
    await expect(cancelled).rejects.toThrow("preview replaced");
    expect(transport.aborted).toBe(false);
    finish();
    expect((await finished).dataUrl.startsWith("data:image/svg+xml")).toBe(true);
    await iconRenderPort.render(request);
    expect(requests).toBe(1);
  } finally {
    globalThis.fetch = originalFetch;
    if (documentBefore) Object.defineProperty(globalThis, "document", documentBefore);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("a failed assembly load cancels the other downloads that only that drawing needs", async () => {
  const bytes = glb([-1,-1,0, 1,-1,0, 0,1,0], [[0, 1, 2]]);
  const originalFetch = globalThis.fetch;
  const documentBefore = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  const missing = "/decoded-cache/batch-missing.glb", delayed = "/decoded-cache/batch-delayed.glb";
  let requests = 0;
  let finish: (() => void) | undefined;
  let start!: (signal: AbortSignal) => void;
  const begun = new Promise<AbortSignal>((resolve) => { start = resolve; });
  globalThis.fetch = Object.assign(async (input: RequestInfo | URL, init?: RequestInit) => {
    const path = new URL(input instanceof Request ? input.url : input).pathname;
    if (path === missing) {
      await begun;
      return new Response(null, { status: 404 });
    }
    if (path !== delayed) return originalFetch(input, init);
    if (++requests > 1) return new Response(new Uint8Array(bytes));
    return new Promise<Response>((resolve, reject) => {
      const signal = init?.signal!;
      const abort = () => reject(signal.reason);
      signal.addEventListener("abort", abort, { once: true });
      finish = () => {
        signal.removeEventListener("abort", abort);
        resolve(new Response(new Uint8Array(bytes)));
      };
      start(signal);
    });
  }, originalFetch);
  try {
    const request = requestOf({ width: 40, height: 40 });
    await expect(iconRenderPort.render({ ...request, assetUrl: undefined, transform: undefined, sources: [{ id: "missing", assetUrl: missing }, { id: "delayed", assetUrl: delayed }] })).rejects.toThrow("HTTP 404");
    expect((await begun).aborted).toBe(true);
    expect((await iconRenderPort.render({ ...request, assetUrl: delayed })).svgMarkup).toContain("<svg");
    expect(requests).toBe(2);
  } finally {
    finish?.();
    globalThis.fetch = originalFetch;
    if (documentBefore) Object.defineProperty(globalThis, "document", documentBefore);
    else Reflect.deleteProperty(globalThis, "document");
  }
});

test("a cutter instance opens a closed stock drawing without adding the whole tool", async () => {
  const faces = [0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,3,7,6,3,6,2,0,4,7,0,7,3,1,2,6,1,6,5];
  function box(x: number, y: number, z: number, layer: string, topology?: object) {
    const vertices = [-x,-y,-z, x,-y,-z, x,y,-z, -x,y,-z, -x,-y,z, x,-y,z, x,y,z, -x,y,z];
    return `data:model/gltf-binary;base64,${glb(vertices, [faces], topology, layer).toString("base64")}`;
  }
  const request: IconRenderRequest = {
    sources: [{ id: "stock", assetUrl: box(2, 2, 2, "Stock") }, { id: "tool", assetUrl: box(1, 1, 3, "Tool"), role: "cutter" }],
    width: 240, height: 200, format: "svg",
    camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 20 },
    drawing: { background: false, visibleLines: false, outlineLines: false },
  };
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: new JSDOM("", { url: "http://localhost/" }).window.document });
  try {
    const progress: [number, number][] = [];
    const { svgMarkup } = await iconRenderPort.render(request, undefined, (completed, total) => progress.push([completed, total]));
    const { data, info } = await sharp(Buffer.from(pixelSized(svgMarkup!))).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const alpha = (x: number, y: number) => data[(y * info.width + x) * 4 + 3];
    expect(alpha(120, 100)).toBe(0);
    expect(alpha(150, 100)).toBe(255);
    expect(alpha(170, 100)).toBe(0);
    expect(progress).toEqual([[0, 6], [2, 6], [3, 6], [4, 6], [5, 6], [6, 6]]);
    const lineDrawing = await iconRenderPort.render({ ...request, drawing: { background: false, fill: false } });
    const lineLength = lines(parse(lineDrawing.svgMarkup!), "visible").reduce((total, line) => total + line.length!, 0);
    expect(lineLength).toBeCloseTo(480, 4);
    const trim = { version: 1, edges: [{ id: "removed", curve: { kind: "line", origin: [0, -0.5, 2], direction: [0, 1, 0], range: [0, 1] }, layer: "Stock trim" }] };
    const authoredStock = { id: "stock", assetUrl: box(2, 2, 2, "Stock", trim) };
    const cutter = request.sources![1]!;
    const show = { ...request, drawing: { background: false, fill: false } };
    const cut = await iconRenderPort.render({ ...show, sources: [authoredStock, cutter] });
    expect(parse(cut.svgMarkup!).querySelector('[data-layer="Stock trim"] path')).toBeNull();
    const untouched = await iconRenderPort.render({ ...show, sources: [authoredStock, {
      ...cutter, transform: { position: [10, 0, 0], scale: [1, 1, 1], rotation: [0, 0, 0, 1] },
    }] });
    expect(parse(untouched.svgMarkup!).querySelector('[data-layer="Stock trim"] path')).not.toBeNull();
    const section = await iconRenderPort.render({ ...request, section: { origin: [0, 0, 0], normal: [0, -1, 0], hatch: "solid" } });
    expect(parse(section.svgMarkup!).querySelector("#section-fills path")).not.toBeNull();
    const sectionImage = await sharp(Buffer.from(pixelSized(section.svgMarkup!))).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect(sectionImage.data[(100 * sectionImage.info.width + 120) * 4 + 3]).toBe(0);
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
