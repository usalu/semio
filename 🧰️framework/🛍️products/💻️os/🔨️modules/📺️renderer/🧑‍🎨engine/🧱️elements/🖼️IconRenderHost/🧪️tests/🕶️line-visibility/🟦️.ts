/** 🧪️ Checks authored camera projection and depth-clipped linework against an independent Three ray caster. */
import { readFileSync } from "node:fs";
import { buildIconCamera } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { JSDOM } from "jsdom";
import { paintIconDrawing, prepareIconSvgMeshes } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { expect, test } from "bun:test";
import { BufferGeometry, Color, DoubleSide, EdgesGeometry, Scene, Float32BufferAttribute, InstancedMesh, Matrix4, Mesh, MeshBasicMaterial, OrthographicCamera, PerspectiveCamera, Raycaster, Triangle as ThreeTriangle, Vector3, Vector4 } from "three";
import { Occluders, classifyOutline, clipEdge, projectPoint, type ClipPoint, type Edge, type Point } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📐️line-visibility/🟦️.ts";

import { SmoothSilhouettes } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📐️line-visibility/🟦️.ts";

import { decodePayload } from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";

type OutlineLayer = "outline" | "visible" | "hidden";
type Segment = [number, number, number, number];

interface Fixture {
  silhouetteTopology: { id: string; triangles: [Point, Point, Point][]; facing: number[]; expected: Edge[] }[];
  perspectiveDepth: { triangle: [Point, Point, Point]; line: Edge };
  silhouette: { triangles: [Point, Point, Point][]; facing: number[]; expected: [Point, Point] };
  width: number;
  height: number;
  projections: {
    kind: "perspective" | "orthographic";
    position: [number, number, number];
    target: [number, number, number];
    up: [number, number, number];
    referenceUp?: [number, number, number];
    zoom: number;
    fov: number;
    points: Point[];
    screen: [number, number][];
  }[];
  frustum: { id: string; input: [ClipPoint, ClipPoint]; clipped: [ClipPoint, ClipPoint] | null }[];
  brepScene: { source: object; visible: string[]; hidden: string[] };
  meshScene: {
    camera: { projection: "orthographic"; position: [number, number, number]; up: [number, number, number]; target: [number, number, number]; zoom: number };
    positions: Point[];
    indices: number[];
    expected: { visible: string[]; hidden: string };
  };
  vectorMeshes: {
    positions: Point[];
    moved: Point[];
    translations: [number, number, number][];
    expected: [number, number, number][];
  };
  outlineSpans: { id: string; triangles: [Point, Point, Point][]; span: Edge; outline: [number, number][]; rest: [number, number][] }[];
  outlineScenes: { id: string; positions: Point[]; indices: number[]; expected: Record<OutlineLayer, Segment[]> }[];
  cases: {
    id: string;
    line: Edge;
    triangles: [Point, Point, Point][];
    visible: [number, number][];
    hidden: [number, number][];
  }[];
}

const fixture: Fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🕶️line-visibility/🔣️.json", import.meta.url), "utf8"));

test("perspective and orthographic screen positions match Three cameras", () => {
  for (const entry of fixture.projections) {
    const { width, height } = fixture;
    const camera = entry.kind === "orthographic"
      ? new OrthographicCamera(-width / 2, width / 2, height / 2, -height / 2, 0.1, 10_000)
      : new PerspectiveCamera(entry.fov, width / height, 0.1, 10_000);
    camera.position.set(...entry.position);
    camera.up.set(...(entry.referenceUp ?? entry.up));
    camera.lookAt(...entry.target);
    camera.zoom = entry.zoom;
    camera.updateProjectionMatrix();
    const rendered = buildIconCamera({
      assetUrl: "fixture.glb", format: "svg", width, height,
      camera: { position: entry.position, target: entry.target, up: entry.up, projection: entry.kind, zoom: entry.zoom, fov: entry.fov },
      lights: { ambientIntensity: 1, ambientColor: "#fff", sunIntensity: 0, sunColor: "#fff", sunAzimuth: 0, sunElevation: 0 },
    });
    for (const view of [camera, rendered]) {
      view.updateMatrixWorld();
      for (const [index, [x, y, z]] of entry.points.entries()) {
        const vector = new Vector4(x, y, z, 1).applyMatrix4(view.matrixWorldInverse).applyMatrix4(view.projectionMatrix);
        const screen = projectPoint([vector.x, vector.y, vector.z, vector.w], width, height);
        const [expectedX, expectedY] = entry.screen[index]!;
        expect(screen[0]).toBeCloseTo(expectedX, 6);
        expect(screen[1]).toBeCloseTo(expectedY, 6);
      }
    }
  }
});

test("homogeneous edge clipping uses the near, far, and viewport planes", () => {
  for (const entry of fixture.frustum) {
    expect(clipEdge(entry.input) ?? null, entry.id).toEqual(entry.clipped);
  }
});

for (const entry of fixture.cases) test(entry.id, () => {
  const occluders = new Occluders(fixture.width, fixture.height);
  for (const face of entry.triangles) occluders.add(face);
  const scan = occluders.classify(entry.line);
  let step = scan.next();
  while (!step.done) step = scan.next();
  const spans = step.value;
  expect(spans.filter((span) => !span.hidden).map((span) => span.range)).toEqual(entry.visible);
  expect(spans.filter((span) => span.hidden).map((span) => span.range)).toEqual(entry.hidden);

  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(entry.triangles.flat(2), 3));
  const material = new MeshBasicMaterial({ side: DoubleSide });
  const mesh = new Mesh(geometry, material);
  const cast = new Raycaster(new Vector3(), new Vector3(0, 0, 1), 0);
  const [a, b] = entry.line;
  for (let sample = 0; sample < 1024; sample++) {
    const t = (sample + 0.5) / 1024;
    const classified = entry.hidden.some(([from, to]) => from < t && t < to);
    cast.ray.origin.fromArray(a).lerp(new Vector3(...b), t);
    cast.far = 3 + cast.ray.origin.z - 1e-7;
    cast.ray.origin.z = -3;
    expect(cast.intersectObject(mesh).length > 0).toBe(classified);
  }
  geometry.dispose();
  material.dispose();
});

test("distant perspective faces occlude separated segments", () => {
  const camera = new PerspectiveCamera(90, 1, 0.1, 10000);
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld();
  const projection = (point: Point) => {
    const p = new Vector4(...point, 1).applyMatrix4(camera.projectionMatrix);
    return projectPoint([p.x, p.y, p.z, p.w], 120, 80);
  };
  const face = fixture.perspectiveDepth.triangle;
  const line = fixture.perspectiveDepth.line;
  const occluders = new Occluders(120, 80);
  occluders.add(face.map(projection) as [Point, Point, Point]);
  const scan = occluders.classify(line.map(projection) as [Point, Point]);
  let step = scan.next();
  while (!step.done) step = scan.next();
  expect(step.value).toEqual([{ range: [0, 1], hidden: true }]);
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(face.flat(), 3));
  const material = new MeshBasicMaterial({ side: DoubleSide });
  const ray = new Raycaster(new Vector3(0,0,0), new Vector3(0,0,-1), 0, 1001);
  expect(ray.intersectObject(new Mesh(geometry, material))).toHaveLength(1);
  geometry.dispose();
  material.dispose();
});

test("smooth silhouettes supplement Three crease edges", () => {
  const { triangles, facing, expected } = fixture.silhouette;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(triangles.flat(2), 3));
  const edges = new EdgesGeometry(geometry);
  expect(edges.getAttribute("position").count).toBe(8);
  const silhouette = new SmoothSilhouettes();
  const found = triangles.flatMap((triangle, index) => silhouette.add(triangle, facing[index]!));
  expect(found).toEqual([expected]);
  const tangent = new SmoothSilhouettes();
  expect(triangles.flatMap((triangle, index) => tangent.add(triangle, index === 0 ? 0 : -1))).toEqual([expected]);
  edges.dispose();
  geometry.dispose();
});

for (const entry of fixture.silhouetteTopology) test(`smooth topology: ${entry.id}`, () => {
  const topology = new SmoothSilhouettes();
  for (const [index, points] of entry.triangles.entries()) {
    const [a, b, c] = points.map((point) => new Vector3(...point)) as [Vector3, Vector3, Vector3];
    const normal = new ThreeTriangle(a, b, c).getNormal(new Vector3());
    expect(Math.sign(normal.x), entry.id).toBe(Math.sign(entry.facing[index]!));
  }
  expect(entry.triangles.flatMap((triangle, index) => topology.add(triangle, entry.facing[index]!))).toEqual(entry.expected);
});

test("high-valence silhouette scanning yields before completion", () => {
  const topology = new SmoothSilhouettes();
  const [a, b] = fixture.silhouette.triangles;
  for (let i = 0; i < 2049; i++) topology.add(b!, 1);
  topology.add(a!, 1);
  const scan = topology.addSteps(b!, -1);
  expect(scan.next().done).toBe(false);
  let step = scan.next();
  while (!step.done) step = scan.next();
  expect(step.value).toEqual([fixture.silhouette.expected]);
});

test("exact topology preserves tiny boundaries and joins smooth faces", () => {
  const tiny = new SmoothSilhouettes();
  tiny.add([[0,0,0],[0.00001,0,0],[0,0.00001,0]], 1);
  expect([...tiny.boundariesAndCreases()].filter(Boolean)).toHaveLength(3);
  const ordinary = new BufferGeometry();
  ordinary.setAttribute("position", new Float32BufferAttribute([0,0,0,1,0,0,0,1,0], 3));
  const reference = new EdgesGeometry(ordinary);
  expect(reference.getAttribute("position").count / 2).toBe(3);
  reference.dispose(); ordinary.dispose();
});

test("SVG preserves tiny mesh boundary edges", async () => {
  const dom = new JSDOM("");
  const previousDocument = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: dom.window.document });
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute([0,0,0, 0.00001,0,0, 0,0.00001,0], 3));
  const edges = new EdgesGeometry(geometry);
  const material = new MeshBasicMaterial();
  try {
    expect(edges.getAttribute("position").count).toBe(0);
    const scene = new Scene(); scene.add(new Mesh(geometry, material));
    const camera = new OrthographicCamera(-60,60,40,-40,0.1,10000);
    camera.position.set(0,0,5); camera.zoom = 100000; camera.updateProjectionMatrix(); camera.lookAt(0,0,0);
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    const req = { assetUrl:"fixture.glb", format:"svg", width:120, height:80, camera:{ projection:"orthographic", position:[0,0,5], target:[0,0,0], up:[0,1,0], zoom:100000 }, lights:{ ambientIntensity:1, ambientColor:"#ffffff", sunAzimuth:0, sunElevation:90, sunIntensity:0, sunColor:"#ffffff" }, drawing:{ fill:false, visibleLines:true } } as const;
    await paintIconDrawing(svg, scene, camera, req, "#000000");
    const d = svg.querySelector("#visible-lines path")?.getAttribute("d") ?? "";
    expect(d.match(/M/g)).toHaveLength(3);
  } finally {
    if (previousDocument) Object.defineProperty(globalThis, "document", previousDocument);
    else Reflect.deleteProperty(globalThis, "document");
    edges.dispose(); geometry.dispose(); material.dispose(); dom.window.close();
  }
});

test("SVG includes smooth view-dependent silhouette", async () => {
  const dom = new JSDOM("");
  const previousDocument = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: dom.window.document });
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.silhouette.triangles.flat(2), 3));
  const edges = new EdgesGeometry(geometry);
  const material = new MeshBasicMaterial({ side: DoubleSide });
  try {
    const scene = new Scene();
    scene.add(new Mesh(geometry, material));
    const camera = new OrthographicCamera(-60, 60, 40, -40, 0.1, 10000);
    camera.position.set(10, 0, 0);
    camera.lookAt(0, 0, 0);
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    const req = { assetUrl: "fixture.glb", format: "svg", width: 120, height: 80, camera: { projection: "orthographic", position: [10,0,0], target: [0,0,0], up: [0,1,0], zoom: 1 }, lights: { ambientIntensity: 1, ambientColor: "#ffffff", sunAzimuth: 0, sunElevation: 90, sunIntensity: 0, sunColor: "#ffffff" }, drawing: { fill: false, visibleLines: true } } as const;
    await paintIconDrawing(svg, scene, camera, req, "#000000");
    const d = svg.querySelector("#visible-lines path")?.getAttribute("d") ?? "";
    expect(d.includes("M0,1L0,-1") || d.includes("M0,-1L0,1")).toBe(true);
  } finally {
    if (previousDocument) Object.defineProperty(globalThis, "document", previousDocument);
    else Reflect.deleteProperty(globalThis, "document");
    edges.dispose(); geometry.dispose(); material.dispose(); dom.window.close();
  }
});

test("SVG line layers split a rear mesh edge independently of face paint", async () => {
  const dom = new JSDOM("");
  const previousDocument = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: dom.window.document });
  const { width, height, meshScene } = fixture;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(meshScene.positions.flat(), 3));
  geometry.setIndex(meshScene.indices);
  const edges = new EdgesGeometry(geometry);
  const material = new MeshBasicMaterial();
  try {
    const camera = new OrthographicCamera(-width / 2, width / 2, height / 2, -height / 2, 0.1, 10_000);
    camera.position.set(...meshScene.camera.position);
    camera.up.set(...meshScene.camera.up);
    camera.lookAt(...meshScene.camera.target);
    const scene = new Scene();
    scene.background = new Color("#112233");
    scene.add(new Mesh(geometry, material));
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    const req = {
      assetUrl: "fixture.glb", format: "svg", width, height, camera: meshScene.camera,
      lights: { ambientIntensity: 1, ambientColor: "#ffffff", sunAzimuth: 0, sunElevation: 90, sunIntensity: 0, sunColor: "#ffffff" },
      drawing: { background: false, fill: false, visibleLines: true, hiddenLines: true, visibleColor: "#123456", hiddenColor: "#805050", hiddenWidth: 2 },
    } as const;
    await paintIconDrawing(svg, scene, camera, req, "#000000");
    expect([...svg.children].map((node) => node.id)).toEqual(["hidden-lines", "visible-lines"]);
    expect(svg.querySelector("#hidden-lines")?.getAttribute("stroke-width")).toBe("2");
    expect(svg.querySelector("#visible-lines")?.getAttribute("stroke")).toBe("#123456");
    const directions = (d: string) => {
      const [a, b] = d.slice(1).split("L");
      return [d, `M${b}L${a}`];
    };
    const data = (layer: string) => [...svg.querySelectorAll(`#${layer} path`)].flatMap((path) => path.getAttribute("d")!.split(/(?=M)/).flatMap(directions));
    expect(data("hidden-lines")).toContain(meshScene.expected.hidden);
    for (const visible of meshScene.expected.visible) expect(data("visible-lines")).toContain(visible);

    const controller = new AbortController();
    controller.abort();
    await expect(paintIconDrawing(svg, scene, camera, req, "#000000", controller.signal)).rejects.toThrow();
  } finally {
    if (previousDocument) Object.defineProperty(globalThis, "document", previousDocument);
    else Reflect.deleteProperty(globalThis, "document");
    geometry.dispose();
    edges.dispose();
    material.dispose();
    dom.window.close();
  }
});

test("vector fills and silhouette edges share materialized instance and morph geometry", async () => {
  const geometry = new BufferGeometry();
  const { vectorMeshes } = fixture;
  geometry.setAttribute("position", new Float32BufferAttribute(vectorMeshes.positions.flat(), 3));
  geometry.morphAttributes.position = [new Float32BufferAttribute(vectorMeshes.moved.flat(), 3)];
  const material = new MeshBasicMaterial();
  const scene = new Scene();
  const instances = new InstancedMesh(geometry, material, vectorMeshes.translations.length);
  for (const [index, t] of vectorMeshes.translations.entries()) instances.setMatrixAt(index, new Matrix4().makeTranslation(...t));
  scene.add(instances);
  const source = new Mesh(geometry, material);
  source.morphTargetInfluences![0] = 1;
  scene.add(source);
  const owned = await prepareIconSvgMeshes(scene);
  try {
    const points: number[][] = [];
    scene.updateMatrixWorld(true);
    scene.traverse((object) => {
      if (object instanceof Mesh) {
        expect(object).not.toBeInstanceOf(InstancedMesh);
        points.push(object.getVertexPosition(0, new Vector3()).applyMatrix4(object.matrixWorld).toArray());
      }
    });
    expect(points).toEqual(vectorMeshes.expected);
    expect(owned).toHaveLength(1);
    expect(new Vector3().fromBufferAttribute(geometry.getAttribute("position"), 0).toArray()).toEqual([...vectorMeshes.positions[0]!]);
  } finally {
    for (const mesh of owned) mesh.dispose();
    instances.dispose();
    material.dispose();
    geometry.dispose();
  }
});

test("BRep trim replaces tessellated boundaries and preserves exact hidden intervals", async () => {
  const dom = new JSDOM("");
  const previousDocument = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: dom.window.document });
  const { width, height, meshScene, brepScene } = fixture;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(meshScene.positions.flat(), 3));
  geometry.setIndex(meshScene.indices);
  const material = new MeshBasicMaterial();
  try {
    const scene = new Scene();
    const frame = new Scene();
    frame.rotation.x = Math.PI / 2;
    scene.add(new Mesh(geometry, material), frame);
    const camera = new OrthographicCamera(-width / 2, width / 2, height / 2, -height / 2, 0.1, 10_000);
    camera.position.set(...meshScene.camera.position);
    camera.up.set(...meshScene.camera.up);
    camera.lookAt(...meshScene.camera.target);
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    const brep = { matrixWorld: () => frame.matrixWorld.elements, payload: decodePayload(new TextEncoder().encode(JSON.stringify(brepScene.source))) };
    const request = { assetUrl: "brep.glb", format: "svg", width, height, camera: meshScene.camera, drawing: { fill: false, visibleLines: true, hiddenLines: true } } as const;
    await paintIconDrawing(svg, scene, camera, request, "#000000", undefined, brep);
    const paths = (layer: string) => svg.querySelector(`#${layer}-lines path`)?.getAttribute("d")?.split(/(?=M)/);
    expect(paths("visible")).toEqual(brepScene.visible);
    expect(paths("hidden")).toEqual(brepScene.hidden);
    await paintIconDrawing(svg, scene, camera, { ...request, drawing: { ...request.drawing, visibleLines: false } }, "#000000", undefined, brep);
    expect(paths("visible")).toBeUndefined();
    expect(paths("hidden")).toEqual(brepScene.hidden);
  } finally {
    if (previousDocument) Object.defineProperty(globalThis, "document", previousDocument);
    else Reflect.deleteProperty(globalThis, "document");
    geometry.dispose(); material.dispose(); dom.window.close();
  }
});

const MINIMUM_PIXELS = 2;

function rayOracle(triangles: readonly (readonly Point[])[]) {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(triangles.flat(2), 3));
  const material = new MeshBasicMaterial({ side: DoubleSide });
  const mesh = new Mesh(geometry, material);
  const ray = new Raycaster(new Vector3(), new Vector3(0, 0, 1));
  return {
    background(x: number, y: number): boolean {
      ray.ray.origin.set(x, y, -100);
      return ray.intersectObject(mesh).length === 0;
    },
    dispose() { geometry.dispose(); material.dispose(); },
  };
}

function borders(oracle: ReturnType<typeof rayOracle>, [ax, ay]: readonly number[], [bx, by]: readonly number[], t: number): boolean {
  const dx = bx! - ax!, dy = by! - ay!, length = Math.hypot(dx, dy);
  return [0.25, -0.25].some((side) => oracle.background(ax! + dx * t - (dy / length) * side, ay! + dy * t + (dx / length) * side));
}

for (const entry of fixture.outlineSpans) test(`outline span: ${entry.id}`, () => {
  const occluders = new Occluders(fixture.width, fixture.height);
  for (const face of entry.triangles) occluders.add(face);
  const scan = classifyOutline(occluders, entry.span);
  let step = scan.next();
  while (!step.done) step = scan.next();
  for (const layer of ["outline", "rest"] as const) {
    expect(step.value[layer]).toHaveLength(entry[layer].length);
    step.value[layer].forEach((range, index) => range.forEach((value, end) => expect(value).toBeCloseTo(entry[layer][index]![end]!, 9)));
  }

  const oracle = rayOracle(entry.triangles);
  const [a, b] = entry.span;
  const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const samples = 4096;
  const sampled = Array.from({ length: samples }, (_, index) => borders(oracle, a, b, (index + 0.5) / samples));
  for (let from = 0; from < samples; ) {
    let to = from;
    while (to < samples && sampled[to] === sampled[from]) to++;
    if (sampled[from] && !(from === 0 && to === samples) && ((to - from) / samples) * length < MINIMUM_PIXELS) sampled.fill(false, from, to);
    from = to;
  }
  for (const [index, expected] of sampled.entries()) {
    const at = (index + 0.5) / samples;
    if (entry.outline.flat().some((edge) => Math.abs(edge - at) < 1 / samples)) continue;
    expect(entry.outline.some(([from, to]) => from < at && at < to), `${entry.id} at ${at}`).toBe(expected);
  }
  oracle.dispose();
});

test("outline classification yields like the visibility scan on crowded tiles", () => {
  const occluders = new Occluders(fixture.width, fixture.height);
  for (let index = 0; index < 2048; index++) occluders.add([[-60, -40, 0], [60, -40, 0], [0, 40, 0]]);
  const scan = classifyOutline(occluders, [[-10, 0, 0], [10, 0, 0]]);
  expect(scan.next().done).toBe(false);
});

const LAYERS: OutlineLayer[] = ["outline", "visible", "hidden"];

async function paintScene(entry: Fixture["outlineScenes"][number], drawing: object): Promise<SVGSVGElement> {
  const dom = new JSDOM("");
  const previousDocument = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: dom.window.document });
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(entry.positions.flat(), 3));
  geometry.setIndex(entry.indices);
  const material = new MeshBasicMaterial();
  try {
    const { width, height } = fixture;
    const camera = new OrthographicCamera(-width / 2, width / 2, height / 2, -height / 2, 0.1, 10_000);
    camera.position.set(0, 0, 5);
    camera.lookAt(0, 0, 0);
    const scene = new Scene();
    scene.add(new Mesh(geometry, material));
    const svg = dom.window.document.createElementNS("http://www.w3.org/2000/svg", "svg");
    const request = {
      assetUrl: "fixture.glb", format: "svg", width, height, camera: { projection: "orthographic", position: [0, 0, 5], target: [0, 0, 0], up: [0, 1, 0], zoom: 1 },
      lights: { ambientIntensity: 1, ambientColor: "#ffffff", sunAzimuth: 0, sunElevation: 90, sunIntensity: 0, sunColor: "#ffffff" },
      drawing: { background: false, fill: false, ...drawing },
    } as const;
    await paintIconDrawing(svg, scene, camera, request, "#000000");
    return svg;
  } finally {
    if (previousDocument) Object.defineProperty(globalThis, "document", previousDocument);
    else Reflect.deleteProperty(globalThis, "document");
    geometry.dispose(); material.dispose(); dom.window.close();
  }
}

function segments(svg: SVGSVGElement, layer: OutlineLayer): Segment[] {
  const data = svg.querySelector(`#${layer}-lines path`)?.getAttribute("d") ?? "";
  return data.split("M").filter(Boolean).map((part) => part.split(/[L,]/).map(Number) as Segment);
}

function sorted(list: Segment[]): number[][] {
  return list.map(([ax, ay, bx, by]) => {
    const [a, b] = [[ax, ay], [bx, by]].map((point) => point.map((value) => Math.round(value * 1000) / 1000 + 0));
    return (a![0]! - b![0]! || a![1]! - b![1]!) <= 0 ? [...a!, ...b!] : [...b!, ...a!];
  }).sort((x, y) => x[0]! - y[0]! || x[1]! - y[1]! || x[2]! - y[2]! || x[3]! - y[3]!);
}

for (const entry of fixture.outlineScenes) test(`outline drawing: ${entry.id}`, async () => {
  const drawing = { visibleLines: true, hiddenLines: true };
  const plain = await paintScene(entry, drawing);
  const outlined = await paintScene(entry, { ...drawing, outlineLines: true });
  const only = await paintScene(entry, { visibleLines: false, outlineLines: true });
  for (const layer of LAYERS) expect(sorted(segments(outlined, layer)), layer).toEqual(sorted(entry.expected[layer]));
  expect([...outlined.children].map((node) => node.id)).toEqual(["hidden", "visible", "outline"].filter((layer) => entry.expected[layer as OutlineLayer].length).map((layer) => `${layer}-lines`));
  expect((await paintScene(entry, { ...drawing, outlineLines: false, outlineColor: "#ff0000", outlineWidth: 9 })).innerHTML).toBe(plain.innerHTML);
  expect([...only.children].map((node) => node.id)).toEqual(["outline-lines"]);
  expect(sorted(segments(only, "outline"))).toEqual(sorted(entry.expected.outline));
  const group = outlined.querySelector("#outline-lines")!;
  expect(["fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-dasharray"].map((name) => group.getAttribute(name))).toEqual(["none", "#000000", "2", "round", "round", null]);

  const { indices, positions } = entry;
  const oracle = rayOracle(Array.from({ length: indices.length / 3 }, (_, face) => [0, 1, 2].map((corner) => {
    const [x, y, z] = positions[indices[face * 3 + corner]!]!;
    return [x, -y, -z] as Point;
  })));
  for (const layer of ["outline", "visible"] as const) {
    for (const [ax, ay, bx, by] of segments(outlined, layer)) {
      for (let sample = 1; sample < 16; sample++) {
        expect(borders(oracle, [ax, ay], [bx, by], sample / 16), `${layer} ${[ax, ay, bx, by]} at ${sample}/16`).toBe(layer === "outline");
      }
    }
  }
  oracle.dispose();
});

test("outline follows merged and eased line assembly with its own paint", async () => {
  const entry = fixture.outlineScenes[0]!;
  const svg = await paintScene(entry, { outlineLines: true, outlineColor: "#1a2", outlineWidth: 3.5, mergeLines: true, lineEasing: 3 });
  const group = svg.querySelector("#outline-lines")!;
  expect([group.getAttribute("stroke"), group.getAttribute("stroke-width")]).toEqual(["#1a2", "3.5"]);
  const data = group.querySelector("path")!.getAttribute("d")!;
  expect([data.match(/M/g)?.length, data.match(/Q/g)?.length, data.endsWith("Z")]).toEqual([1, 4, true]);
});
