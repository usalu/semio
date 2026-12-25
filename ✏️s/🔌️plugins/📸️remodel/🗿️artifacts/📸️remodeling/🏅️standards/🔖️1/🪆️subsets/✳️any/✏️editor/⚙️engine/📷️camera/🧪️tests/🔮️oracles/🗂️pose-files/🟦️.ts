/**
 * 🔮️ Independent oracle of the camera pose-file fixtures: reads the fixture inputs with its own parsing, derives camera
 * centres and camera-to-world quaternions with three.js and either checks or (`--write`) rewrites expectations and binaries.
 *
 * @see https://colmap.github.io/format.html
 */
import { readFileSync, writeFileSync } from "node:fs";
import { Matrix4, Quaternion, Vector3 } from "three";

const fixtureUrl = new URL("../../🧫️fixtures/🗂️pose-files/🔣️.json", import.meta.url);
const fixture = JSON.parse(readFileSync(fixtureUrl, "utf8"));
const degrees = Math.PI / 180;

const rows = (text: string) => text.split("\n").map((line) => line.trim()).filter((line) => line && !line.startsWith("#"));
const canonical = (q: Quaternion) => {
  const parts = [q.w, q.x, q.y, q.z];
  const sign = (parts.find((part) => Math.abs(part) > 1e-15) ?? 1) < 0 ? -1 : 1;
  return parts.map((part) => sign * part + 0);
};
const plain = { positionSigma: null, rotationSigma: null, depth: null, mask: null };

const layouts: Record<string, [number, (p: number[]) => [number[], string, number[]]]> = {
  SIMPLE_PINHOLE: [0, ([f, cx, cy]) => [[f, f, cx, cy], "pinhole", [0, 0, 0, 0, 0]]],
  PINHOLE: [1, ([fx, fy, cx, cy]) => [[fx, fy, cx, cy], "pinhole", [0, 0, 0, 0, 0]]],
  SIMPLE_RADIAL: [2, ([f, cx, cy, k]) => [[f, f, cx, cy], "brownConrady", [k, 0, 0, 0, 0]]],
  RADIAL: [3, ([f, cx, cy, k1, k2]) => [[f, f, cx, cy], "brownConrady", [k1, k2, 0, 0, 0]]],
  OPENCV: [4, ([fx, fy, cx, cy, k1, k2, p1, p2]) => [[fx, fy, cx, cy], "brownConrady", [k1, k2, 0, p1, p2]]],
  OPENCV_FISHEYE: [5, ([fx, fy, cx, cy, ...k]) => [[fx, fy, cx, cy], "fisheye", [...k, 0]]],
  FULL_OPENCV: [6, ([fx, fy, cx, cy, k1, k2, p1, p2, k3]) => [[fx, fy, cx, cy], "brownConrady", [k1, k2, k3, p1, p2]]],
};

class Bytes {
  parts: Buffer[] = [];
  put(size: number, write: (buffer: Buffer) => void) {
    const buffer = Buffer.alloc(size);
    write(buffer);
    this.parts.push(buffer);
    return this;
  }
  u32 = (v: number) => this.put(4, (b) => b.writeUInt32LE(v));
  u64 = (v: number) => this.put(8, (b) => b.writeBigUInt64LE(BigInt.asUintN(64, BigInt(v))));
  f64 = (...vs: number[]) => vs.reduce<Bytes>((_, v) => this.put(8, (b) => b.writeDoubleLE(v)), this);
  raw = (v: Buffer) => this.put(v.length, (b) => v.copy(b));
  hex = () => Buffer.concat(this.parts).toString("hex");
}

function colmap(source: { cameras: string; images: string; points3d: string }) {
  const cameras = new Map<number, unknown>();
  const camerasBin = new Bytes().u64(rows(source.cameras).length);
  for (const row of rows(source.cameras)) {
    const [id, model, width, height, ...params] = row.split(/\s+/);
    const [code, layout] = layouts[model];
    const values = params.map(Number);
    const [intrinsics, kind, distortion] = layout(values);
    cameras.set(Number(id), { width: Number(width), height: Number(height), intrinsics, model: kind, distortion });
    camerasBin.u32(Number(id)).u32(code).u64(Number(width)).u64(Number(height)).f64(...values);
  }
  const imageRows = source.images.split("\n").filter((line) => !line.startsWith("#"));
  if (imageRows.at(-1) === "") imageRows.pop();
  const headers = imageRows.filter((_, index) => index % 2 === 0);
  const imagesBin = new Bytes().u64(headers.length);
  const poses = headers.map((row, index) => {
    const tokens = row.trim().split(/\s+/);
    const [id, qw, qx, qy, qz, tx, ty, tz, camera] = tokens.slice(0, 9).map(Number);
    const name = tokens.slice(9).join(" ");
    const observations = (imageRows[2 * index + 1] ?? "").split(/\s+/).filter(Boolean).map(Number);
    imagesBin.u32(id).f64(qw, qx, qy, qz, tx, ty, tz).u32(camera).raw(Buffer.from(`${name}\0`)).u64(observations.length / 3);
    for (let i = 0; i < observations.length; i += 3) imagesBin.f64(observations[i], observations[i + 1]).u64(observations[i + 2]);
    const worldToCamera = new Matrix4().makeRotationFromQuaternion(new Quaternion(qx, qy, qz, qw).normalize()).setPosition(tx, ty, tz);
    const position = new Vector3();
    const rotation = new Quaternion();
    worldToCamera.invert().decompose(position, rotation, new Vector3());
    return { name: name.split(/[/\\]/).at(-1), position: position.toArray(), rotation: canonical(rotation), camera: cameras.get(camera), ...plain };
  });
  const pointsBin = new Bytes().u64(rows(source.points3d).length);
  const points = rows(source.points3d).map((row) => {
    const [id, x, y, z, r, g, b, error, ...track] = row.split(/\s+/).map(Number);
    pointsBin.u64(id).f64(x, y, z).raw(Buffer.from([r, g, b])).f64(error).u64(track.length / 2);
    for (const value of track) pointsBin.u32(value);
    return { position: [x, y, z], color: [r, g, b] };
  });
  return { camerasBin: camerasBin.hex(), imagesBin: imagesBin.hex(), points3dBin: pointsBin.hex(), expected: { poses, points } };
}

function transforms(input: string) {
  const top = JSON.parse(input);
  const openGlToOpenCv = new Matrix4().makeRotationX(Math.PI);
  return top.frames.map((frame: Record<string, any>) => {
    const merged = { ...top, ...frame };
    const matrix = frame.transform_matrix.length === 3 ? [...frame.transform_matrix, [0, 0, 0, 1]] : frame.transform_matrix;
    const position = new Vector3();
    const rotation = new Quaternion();
    new Matrix4().set(...(matrix.flat() as Parameters<Matrix4["set"]>)).multiply(openGlToOpenCv).decompose(position, rotation, new Vector3());
    const focal = (key: string, angle: string, extent: number) => {
      for (const source of [frame, top]) {
        if (key in source) return source[key] as number;
        if (angle in source) return extent / 2 / Math.tan(source[angle] / 2);
      }
      return undefined;
    };
    let camera = null;
    const fx = focal("fl_x", "camera_angle_x", merged.w);
    if (merged.w && merged.h && fx !== undefined) {
      const fisheye = merged.is_fisheye === true || String(merged.camera_model ?? "").includes("FISHEYE");
      const k = (key: string) => (merged[key] ?? 0) as number;
      const distorted = ["k1", "k2", "k3", "k4", "p1", "p2"].some((key) => key in merged);
      camera = {
        width: merged.w,
        height: merged.h,
        intrinsics: [fx, focal("fl_y", "camera_angle_y", merged.h) ?? fx, merged.cx ?? merged.w / 2, merged.cy ?? merged.h / 2],
        model: fisheye ? "fisheye" : distorted ? "brownConrady" : "pinhole",
        distortion: fisheye ? [k("k1"), k("k2"), k("k3"), k("k4"), 0] : [k("k1"), k("k2"), k("k3"), k("p1"), k("p2")],
      };
    }
    return { name: frame.file_path.split(/[/\\]/).at(-1), position: position.toArray(), rotation: canonical(rotation), camera, ...plain, depth: frame.depth_file_path ?? null, mask: frame.mask_path ?? null };
  });
}

function csv(input: string) {
  const [header, ...body] = rows(input);
  const delimiter = header.includes(";") ? ";" : ",";
  const unquote = (field: string) => field.trim().replace(/^"(.*)"$/, "$1").replaceAll('""', '"');
  const columns = header.split(delimiter).map((column) => unquote(column).toLowerCase());
  const level = new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(new Vector3(0, -1, 0), new Vector3(0, 0, -1), new Vector3(1, 0, 0)));
  const turn = (x: number, y: number, z: number, angle: number) => new Quaternion().setFromAxisAngle(new Vector3(x, y, z), angle * degrees);
  return body.map((row) => {
    const fields = row.split(new RegExp(`${delimiter}(?=(?:[^"]*"[^"]*")*[^"]*$)`)).map(unquote);
    const field = (name: string) => fields[columns.indexOf(name)] ?? "";
    const number = (name: string) => Number(delimiter === ";" ? field(name).replace(",", ".") : field(name));
    const optional = (name: string) => (field(name) === "" ? null : number(name));
    const rotation = columns.includes("qw")
      ? new Quaternion(number("qx"), number("qy"), number("qz"), number("qw")).normalize()
      : turn(0, 0, 1, number("yaw")).multiply(turn(0, 1, 0, -number("pitch"))).multiply(turn(1, 0, 0, number("roll"))).multiply(level);
    return { name: field("name").split(/[/\\]/).at(-1), position: [number("x"), number("y"), number("z")], rotation: canonical(rotation), camera: null, ...plain, positionSigma: optional("position_sigma_m"), rotationSigma: optional("rotation_sigma_deg") };
  });
}

function assertEulerMeaning() {
  const probe = (yaw: number, pitch: number, roll: number) => {
    const [pose] = csv(`name,x,y,z,yaw,pitch,roll\na,0,0,0,${yaw},${pitch},${roll}`);
    const [w, x, y, z] = pose.rotation;
    const q = new Quaternion(x, y, z, w);
    return { right: new Vector3(1, 0, 0).applyQuaternion(q), forward: new Vector3(0, 0, 1).applyQuaternion(q) };
  };
  const facts: [string, boolean][] = [
    ["level looks along +X", probe(0, 0, 0).forward.distanceTo(new Vector3(1, 0, 0)) < 1e-12],
    ["yaw 90 looks along +Y", probe(90, 0, 0).forward.distanceTo(new Vector3(0, 1, 0)) < 1e-12],
    ["positive pitch looks up", probe(0, 30, 0).forward.z > 0.49],
    ["positive roll lowers the right side", probe(0, 0, 30).right.z < -0.49],
  ];
  for (const [fact, holds] of facts) if (!holds) throw new Error(`euler convention: ${fact}`);
}

let compared = 0;
function compare(actual: unknown, expected: unknown, path: string) {
  if (typeof expected === "number") {
    compared++;
    if (typeof actual !== "number" || Math.abs(actual - expected) > 1e-9 * Math.max(1, Math.abs(expected))) throw new Error(`${path}: fixture ${actual} oracle ${expected}`);
  } else if (expected !== null && typeof expected === "object") {
    const keys = Object.keys(expected);
    if (actual === null || typeof actual !== "object" || Object.keys(actual).length !== keys.length) throw new Error(`${path}: shape differs`);
    for (const key of keys) compare((actual as any)[key], (expected as any)[key], `${path}.${key}`);
  } else if (actual !== expected) throw new Error(`${path}: fixture ${actual} oracle ${expected}`);
}

assertEulerMeaning();
const derived = {
  ...fixture,
  colmap: { ...fixture.colmap, ...colmap(fixture.colmap) },
  transforms: fixture.transforms.map((c: { input: string }) => ({ input: c.input, expected: transforms(c.input) })),
  csv: fixture.csv.map((c: { input: string }) => ({ input: c.input, expected: csv(c.input) })),
};
if (process.argv.includes("--write")) {
  writeFileSync(fixtureUrl, `${JSON.stringify(derived, null, 2)}\n`);
  console.log("pose-files oracle: fixture written");
} else {
  compare(fixture, derived, "fixture");
  const count = (list: { expected: unknown[] }[]) => list.reduce((sum, c) => sum + c.expected.length, 0);
  console.log(`pose-files oracle: ok, colmap poses ${derived.colmap.expected.poses.length}, points ${derived.colmap.expected.points.length}, transforms poses ${count(derived.transforms)}, csv poses ${count(derived.csv)}, numbers compared ${compared}`);
}
