/**
 * 🔮️ three.js is the oracle of the model card: its loaders read the same fixtures, its cameras project them and its ray
 * caster decides what is visible. Run the Rust tests with `SEMIO_CARD_SVG=<folder>` first, then `bun test` this file.
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { test } from "bun:test";
import { BoxGeometry, BufferGeometry, DoubleSide, EdgesGeometry, Euler, Mesh, MeshBasicMaterial, type Object3D, OrthographicCamera, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { mergeGeometries, mergeVertices } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import assets from "../🧫️fixtures/🔣️assets.json";
import cases from "../🧫️fixtures/🔣️cases.json";

const folder = process.env.SEMIO_CARD_SVG;
const SIZE = [240, 180] as const;
const DEFAULTS = { projection: "orthographic", yaw: 35, pitch: 25, roll: 0, zoom: 1, style: "shaded-lines", lineWidth: 1, creaseAngle: 30 };
type Point = [number, number];
type Segment = [Point, Point];

globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;

async function load(name: string | undefined): Promise<BufferGeometry> {
  if (!name) return new BoxGeometry(1, 1, 1);
  const bytes = readFileSync(new URL(`../🧫️fixtures/${name}`, import.meta.url));
  const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
  if (name.endsWith(".stl")) return new STLLoader().parse(buffer);
  if (name.endsWith(".ply")) return new PLYLoader().parse(buffer);
  const scene: Object3D = name.endsWith(".obj") ? new OBJLoader().parse(bytes.toString()) : (await new GLTFLoader().parseAsync(name.endsWith(".glb") ? buffer : bytes.toString(), "")).scene;
  scene.updateMatrixWorld(true);
  const parts: BufferGeometry[] = [];
  scene.traverse((node) => {
    if (node instanceof Mesh) {
      const part = node.geometry.index ? node.geometry.toNonIndexed() : node.geometry.clone();
      for (const key of Object.keys(part.attributes)) if (key !== "position") part.deleteAttribute(key);
      parts.push(part.applyMatrix4(node.matrixWorld));
    }
  });
  return mergeGeometries(parts);
}

async function scene(name: string) {
  const look = { ...DEFAULTS, ...JSON.parse((cases as Record<string, string>)[name]!) };
  let geometry = await load((assets as Record<string, string>)[name]);
  for (const key of Object.keys(geometry.attributes)) if (key !== "position") geometry.deleteAttribute(key);
  geometry = mergeVertices(geometry, 1e-7);
  geometry.computeBoundingBox();
  const centre = geometry.boundingBox!.getCenter(new Vector3());
  const positions = geometry.getAttribute("position");
  const vertex = (index: number) => new Vector3().fromBufferAttribute(positions, index);
  let radius = 0;
  for (let index = 0; index < positions.count; index++) radius = Math.max(radius, vertex(index).distanceTo(centre));
  const [width, height] = SIZE;
  const fit = (Math.min(width, height) - (look.style === "shaded" ? 0 : look.lineWidth)) * look.zoom;
  const half = (15 * Math.PI) / 180;
  const perspective = look.projection === "perspective";
  const distance = perspective ? radius / Math.sin(half) : radius * 4;
  const scale = (fit * 0.5) / (perspective ? Math.tan(half) : radius);
  const camera = perspective
    ? new PerspectiveCamera((2 * Math.atan(height / 2 / scale) * 180) / Math.PI, width / height, distance / 100, distance * 10)
    : new OrthographicCamera(-width / 2 / scale, width / 2 / scale, height / 2 / scale, -height / 2 / scale, 0, distance * 10);
  const radians = Math.PI / 180;
  camera.quaternion.setFromEuler(new Euler(-look.pitch * radians, look.yaw * radians, -look.roll * radians, "YXZ"));
  camera.position.copy(centre).add(new Vector3(0, 0, distance).applyQuaternion(camera.quaternion));
  camera.updateMatrixWorld(true);
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  const caster = new Raycaster();
  const project = (point: Vector3): Point => {
    const ndc = point.clone().project(camera);
    return [((ndc.x + 1) / 2) * width, ((1 - ndc.y) / 2) * height];
  };
  const visible = (point: Vector3) => {
    const forward = new Vector3(0, 0, -1).applyQuaternion(camera.quaternion);
    const origin = perspective ? camera.position.clone() : point.clone().addScaledVector(forward, -distance);
    const direction = point.clone().sub(origin);
    const length = direction.length();
    caster.set(origin, direction.normalize());
    const hit = caster.intersectObject(mesh)[0];
    return !hit || hit.distance > length - radius * 2e-4;
  };
  const covered = (pixel: Point) => {
    caster.setFromCamera(new Vector2((pixel[0] / width) * 2 - 1, 1 - (pixel[1] / height) * 2), camera);
    return caster.intersectObject(mesh).length > 0;
  };
  const depth = (point: Vector3) => -point.clone().applyMatrix4(camera.matrixWorldInverse).z;
  return { look, geometry, vertex, project, visible, covered, depth, perspective };
}

function drawing(name: string): { lines: Segment[]; image?: Buffer } {
  const svg = readFileSync(`${folder}/model ${name}.svg`, "utf8");
  const lines: Segment[] = [];
  for (const [, d] of svg.matchAll(/<path [^>]*stroke-width[^>]* d="([^"]*)"/g)) {
    let at: Point = [0, 0];
    for (const [, step, x, y] of d!.matchAll(/([ML])([-\d.e]+) ([-\d.e]+)/g)) {
      const to: Point = [Number(x), Number(y)];
      if (step === "L") lines.push([at, to]);
      at = to;
    }
  }
  const image = svg.match(/base64,([^"]*)"/)?.[1];
  return { lines, image: image ? Buffer.from(image, "base64") : undefined };
}

const along = (a: Point, b: Point, t: number): Point => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
function place(point: Point, [a, b]: Segment): { distance: number; t: number } {
  const [x, y] = [b[0] - a[0], b[1] - a[1]];
  const square = x * x + y * y;
  const t = square ? Math.min(1, Math.max(0, ((point[0] - a[0]) * x + (point[1] - a[1]) * y) / square)) : 0;
  return { distance: Math.hypot(point[0] - a[0] - t * x, point[1] - a[1] - t * y), t };
}

for (const name of Object.keys(cases)) {
  test.skipIf(!folder)(`three.js agrees: ${name}`, async () => {
    const { look, geometry, vertex, project, visible, covered, depth, perspective } = await scene(name);
    const { lines, image } = drawing(name);
    const lined = look.style !== "shaded";
    if (lined) {
      const edges: [Vector3, Vector3, Segment][] = [];
      const index = geometry.index!;
      for (let corner = 0; corner < index.count; corner++) {
        const next = corner - (corner % 3) + ((corner + 1) % 3);
        const [a, b] = [vertex(index.getX(corner)), vertex(index.getX(next))];
        edges.push([a, b, [project(a), project(b)]]);
      }
      let samples = 0;
      for (const [from, to] of lines) {
        const length = Math.hypot(to[0] - from[0], to[1] - from[1]);
        if (length < 2) continue;
        for (const share of [0.3, 0.5, 0.7]) {
          const point = along(from, to, share);
          if (point.some((value, axis) => value < 0 || value > SIZE[axis]!)) continue;
          const candidates = edges.filter(([, , screen]) => place(point, screen).distance < 1e-3);
          assert.ok(candidates.length, `no mesh edge lies under ${point}`);
          const seen = candidates.some(([a, b, screen]) => {
            const { t } = place(point, screen);
            const world = perspective ? t / depth(b) / (t / depth(b) + (1 - t) / depth(a)) : t;
            return visible(a.clone().lerp(b, world));
          });
          assert.ok(seen, `a hidden edge is drawn at ${point}`);
          samples++;
        }
      }
      assert.ok(samples > 0);
      const hard = new EdgesGeometry(geometry, look.creaseAngle + 1e-3).getAttribute("position");
      for (let edge = 0; edge < hard.count; edge += 2) {
        const [a, b] = [new Vector3().fromBufferAttribute(hard, edge), new Vector3().fromBufferAttribute(hard, edge + 1)];
        for (const share of [0.2, 0.5, 0.8]) {
          if (![share - 0.05, share, share + 0.05].every((t) => visible(a.clone().lerp(b, t)))) continue;
          const point = project(a.clone().lerp(b, share));
          if (point.some((value, axis) => value < 1 || value > SIZE[axis]! - 1)) continue;
          assert.ok(lines.some((line) => place(point, line).distance < 0.1), `a visible sharp edge is missing at ${point}`);
        }
      }
    }
    if (image) {
      const { data, info } = await sharp(image).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      const step = 3;
      const solid = (column: number, row: number) => data[(row * info.width + column) * 4 + 3]! > 127;
      const at = (x: number, y: number): Point => [((x + 0.5) / info.width) * SIZE[0], ((y + 0.5) / info.height) * SIZE[1]];
      let wrong = 0;
      let total = 0;
      for (let row = 1; row < info.height - 1; row += step) {
        for (let column = 1; column < info.width - 1; column += step) {
          total++;
          if (solid(column, row) !== covered(at(column, row))) wrong++;
          if (lined && solid(column, row) !== solid(column + 1, row)) assert.ok(lines.some((line) => place(at(column + 0.5, row), line).distance < 1.5), `the outline is not drawn at ${at(column, row)}`);
        }
      }
      assert.ok(wrong / total < 0.005, `coverage differs at ${wrong} of ${total} samples`);
    }
  }, 120_000);
}
