import { ROOM_DIMENSIONS, createDefaultScene, validateScene } from "./engine.mjs";

export const MAX_ROOM_STL_BYTES = 65536;
export const STL_LENGTH_UNITS = Object.freeze({ m: 1, cm: 0.01, mm: 0.001, ft: 0.3048, in: 0.0254 });
export const ROOM_SOLID_NAMES = Object.freeze({
  m: "semio-acoustic-room-metres-z-up",
  cm: "semio-acoustic-room-centimetres-z-up",
  mm: "semio-acoustic-room-millimetres-z-up",
  ft: "semio-acoustic-room-feet-z-up",
  in: "semio-acoustic-room-inches-z-up",
});

function metresPerUnit(unit) {
  if (typeof unit !== "string" || !Object.hasOwn(STL_LENGTH_UNITS, unit)) throw new RangeError("Unsupported STL length unit.");
  return STL_LENGTH_UNITS[unit];
}
const INVALID = "Expected a closed axis-aligned rectangular shell of twelve corner triangles.";
const faces = [[0,4,6],[0,6,2],[1,3,7],[1,7,5],[0,1,5],[0,5,4],[2,6,7],[2,7,3],[0,2,3],[0,3,1],[4,5,7],[4,7,6]];
const normals = [[-1,0,0],[1,0,0],[0,-1,0],[0,1,0],[0,0,-1],[0,0,1]];
const number = "[+-]?(?:\\d+(?:\\.\\d*)?|\\.\\d+)(?:[eE][+-]?\\d+)?";
const whitespace = "\\p{White_Space}";
const triple = `(${number})${whitespace}+(${number})${whitespace}+(${number})`;
const facet = new RegExp(`${whitespace}*facet${whitespace}+normal${whitespace}+${triple}${whitespace}+outer${whitespace}+loop${whitespace}+vertex${whitespace}+${triple}${whitespace}+vertex${whitespace}+${triple}${whitespace}+vertex${whitespace}+${triple}${whitespace}+endloop${whitespace}+endfacet(?=${whitespace}|$)`, "iguy");

function ascii(buffer) {
  const text = new TextDecoder("utf-8", { fatal: true }).decode(buffer);
  const start = /^\p{White_Space}*solid(?=\p{White_Space})[^\r\n]*(?:\r\n|[\r\n])/iu.exec(text);
  if (!start) throw new Error(INVALID);
  let offset = start[0].length;
  const triangles = [];
  while (true) {
    facet.lastIndex = offset;
    const match = facet.exec(text);
    if (!match) break;
    const tokens = match.slice(1);
    if (tokens.some(token => token.length > 384)) throw new Error(INVALID);
    const values = tokens.map(Number);
    if (values.some(value => !Number.isFinite(value))) throw new Error(INVALID);
    triangles.push([values.slice(3,6),values.slice(6,9),values.slice(9,12)]);
    if (triangles.length > 12) throw new Error(INVALID);
    offset = facet.lastIndex;
  }
  if (!/^\p{White_Space}*endsolid(?=\p{White_Space}|$)[^\r\n]*\p{White_Space}*$/iu.test(text.slice(offset))) throw new Error(INVALID);
  const solidName = start[0].replace(/^\p{White_Space}*solid\p{White_Space}+/iu, "").replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "");
  return { triangles, solidName };
}

function binary(buffer) {
  const view = new DataView(buffer);
  if (buffer.byteLength !== 684 || view.getUint32(80, true) !== 12) return null;
  const triangles = [];
  for (let facet = 0; facet < 12; facet++) {
    const start = 84 + facet * 50;
    const values = Array.from({ length: 12 }, (_, index) => view.getFloat32(start + 4 * index, true));
    if (values.some(value => !Number.isFinite(value))) throw new Error(INVALID);
    triangles.push([values.slice(3, 6), values.slice(6, 9), values.slice(9, 12)]);
  }
  let solidName = "";
  try {
    solidName = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(new Uint8Array(buffer, 0, 80)).replace(/\0+$/, "").replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "");
  } catch {}
  return { triangles, solidName };
}

/** 📐 Validates a twelve-triangle rectangular shell and returns its extents. */
export function roomShellDimensions(triangles) {
  if (triangles.length !== 12) throw new Error(INVALID);
  const points = triangles.flat();
  if (points.flat().some(value => !Number.isFinite(value))) throw new Error(INVALID);
  const min = [0,1,2].map(axis => Math.min(...points.map(point => point[axis])));
  const max = [0,1,2].map(axis => Math.max(...points.map(point => point[axis])));
  const size = min.map((value,axis) => max[axis]-value);
  if (size.some(value => !Number.isFinite(value) || value <= 0)) throw new Error(INVALID);
  const planes = Array.from({length:6}, () => []);
  for (const triangle of triangles) {
    const corners = triangle.map(point => point.reduce((corner,value,axis) => {
      if (value === max[axis]) return corner | (1 << axis);
      if (value === min[axis]) return corner;
      throw new Error(INVALID);
    }, 0));
    const mask = corners.reduce((bits,corner) => bits | (1 << corner), 0);
    if (new Set(corners).size !== 3) throw new Error(INVALID);
    const axis = [0,1,2].find(axis => corners.every(corner => ((corner >> axis) & 1) === ((corners[0] >> axis) & 1)));
    if (axis === undefined) throw new Error(INVALID);
    planes[axis*2+((corners[0] >> axis) & 1)].push(mask);
  }
  for (const plane of planes) {
    if (plane.length !== 2) throw new Error(INVALID);
    const union = plane[0] | plane[1], shared = plane[0] & plane[1];
    const indices = Array.from({length:8},(_,i)=>i).filter(i=>shared & (1<<i));
    if (Array.from({length:8},(_,i)=>i).filter(i=>union & (1<<i)).length !== 4 || indices.length !== 2 || ![3,5,6].includes(indices[0] ^ indices[1])) throw new Error(INVALID);
  }
  return size;
}

/** 🧱 Imports a bounded ASCII or binary STL rectangular room in metres. */
export function decodeRoomStl(buffer, unit) {
  if (Object.prototype.toString.call(buffer) !== "[object ArrayBuffer]" || !buffer.byteLength || buffer.byteLength > MAX_ROOM_STL_BYTES) throw new Error(INVALID);
  const binaryFile = binary(buffer);
  const parsed = binaryFile ?? ascii(buffer);
  const hintedUnit = Object.keys(ROOM_SOLID_NAMES).find(key => ROOM_SOLID_NAMES[key] === parsed.solidName);
  const scale = metresPerUnit(unit === undefined ? hintedUnit ?? "m" : unit);
  const { min, max } = ROOM_DIMENSIONS;
  const coordinate = binaryFile ? Math.fround : value => value;
  const minimum = coordinate(min / scale);
  const maximum = coordinate(max / scale);
  const [width, depth, height] = roomShellDimensions(parsed.triangles).map(value => {
    if (value === minimum) return min;
    if (value === maximum) return max;
    return value * scale;
  });
  const scene = createDefaultScene();
  Object.assign(scene.room, {width,depth,height});
  scene.sources[0].position = {x:width*.25,y:depth*.5,z:height*.5};
  scene.receivers[0].position = {x:width*.75,y:depth*.5,z:height*.5};
  if (validateScene(scene).length) throw new Error(INVALID);
  return scene;
}

function exportPoints(scene, unit) {
  if (validateScene(scene).length) throw new Error(INVALID);
  const scale = metresPerUnit(unit);
  const { width, depth, height } = scene.room;
  const [x, y, z] = [width / scale, depth / scale, height / scale];
  return [[0,0,0],[x,0,0],[0,y,0],[x,y,0],[0,0,z],[x,0,z],[0,y,z],[x,y,z]];
}

/** 📦 Exports the room envelope as outward-facing ASCII STL in the supplied unit. */
export function encodeRoomStl(scene, unit = "m") {
  const points = exportPoints(scene, unit), solidName = ROOM_SOLID_NAMES[unit];
  return ["solid " + solidName, ...faces.flatMap((face,i) => [`  facet normal ${normals[Math.floor(i/2)].join(" ")}`, "    outer loop", ...face.map(index => `      vertex ${points[index].join(" ")}`), "    endloop", "  endfacet"]), "endsolid " + solidName, ""].join("\n");
}


/** 🧱 Exports the room envelope as outward-facing binary STL in the supplied unit. */
export function encodeRoomStlBinary(scene, unit = "m") {
  const points = exportPoints(scene, unit), bytes = new ArrayBuffer(84 + faces.length * 50), view = new DataView(bytes);
  new Uint8Array(bytes, 0, 80).set(new TextEncoder().encode(ROOM_SOLID_NAMES[unit]));
  view.setUint32(80, faces.length, true);
  faces.forEach((face, i) => {
    const values = [...normals[Math.floor(i / 2)], ...face.flatMap(index => points[index])];
    values.forEach((value, j) => view.setFloat32(84 + i * 50 + j * 4, value, true));
  });
  return bytes;
}
