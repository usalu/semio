import { ROOM_DIMENSIONS, createDefaultScene, validateScene } from "./engine.mjs";
import { ROOM_SOLID_NAMES, STL_LENGTH_UNITS, roomShellDimensions } from "./room-stl.mjs";

export const MAX_ROOM_OBJ_BYTES = 65536;
const INVALID = "Expected a closed axis-aligned rectangular OBJ shell.";
const faces = [[0,4,6,2],[1,3,7,5],[0,1,5,4],[2,6,7,3],[0,2,3,1],[4,5,7,6]];
const numeric = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const vertexRef = /^([+-]?\d+)(?:\/([+-]?\d+)|\/\/([+-]?\d+)|\/([+-]?\d+)\/([+-]?\d+))?$/;
const ignored = new Set(["o", "g", "s", "usemtl", "mtllib"]);

function scaleOf(unit) {
  if (typeof unit !== "string" || !Object.hasOwn(STL_LENGTH_UNITS, unit)) throw new RangeError("Unsupported OBJ length unit.");
  return STL_LENGTH_UNITS[unit];
}
function coordinate(token) {
  if (!numeric.test(token)) throw new Error(INVALID);
  const value = Number(token);
  if (!Number.isFinite(value)) throw new Error(INVALID);
  return value;
}
function reference(value, count) {
  const number = Number(value);
  if (!Number.isSafeInteger(number) || number === 0) throw new Error(INVALID);
  const index = number > 0 ? number - 1 : count + number;
  if (index < 0 || index >= count) throw new Error(INVALID);
  return index;
}

/** 🧱 Imports a bounded OBJ rectangular room using its unit marker or explicit unit. */
export function decodeRoomObj(buffer, unit) {
  if (Object.prototype.toString.call(buffer) !== "[object ArrayBuffer]" || !buffer.byteLength || buffer.byteLength > MAX_ROOM_OBJ_BYTES) throw new Error(INVALID);
  const text = new TextDecoder("utf-8", { fatal: true }).decode(buffer);
  const points = [], triangles = [], used = new Set();
  let textures = 0, normals = 0, hinted;
  for (const raw of text.split(/\r\n|\r|\n/)) {
    const line = raw.trim();
    if (!line) continue;
    if (line.startsWith("#")) {
      const marker = line.slice(1).trim();
      const match = Object.keys(ROOM_SOLID_NAMES).find(key => ROOM_SOLID_NAMES[key] === marker);
      if (match && hinted && match !== hinted) throw new Error(INVALID);
      if (match) hinted = match;
      continue;
    }
    const [kind, ...args] = line.split("#", 1)[0].trim().split(/\s+/u);
    if (kind === "v") {
      if (args.length !== 3) throw new Error(INVALID);
      points.push(args.map(coordinate));
    } else if (kind === "vt" || kind === "vn") {
      if (kind === "vt" ? args.length < 1 || args.length > 3 : args.length !== 3) throw new Error(INVALID);
      args.forEach(coordinate);
      if (kind === "vt") textures++; else normals++;
    } else if (kind === "f") {
      if (args.length !== 3 && args.length !== 4) throw new Error(INVALID);
      const indices = args.map(token => {
        const match = vertexRef.exec(token);
        if (!match) throw new Error(INVALID);
        const index = reference(match[1], points.length);
        if (match[2] || match[4]) reference(match[2] || match[4], textures);
        if (match[3] || match[5]) reference(match[3] || match[5], normals);
        used.add(index);
        return index;
      });
      triangles.push([indices[0], indices[1], indices[2]].map(index => points[index]));
      if (indices.length === 4) triangles.push([indices[0], indices[2], indices[3]].map(index => points[index]));
      if (triangles.length > 12) throw new Error(INVALID);
    } else if (!ignored.has(kind)) throw new Error(INVALID);
  }
  if (used.size !== points.length) throw new Error(INVALID);
  const scale = scaleOf(unit === undefined ? hinted ?? "m" : unit);
  const size = roomShellDimensions(triangles).map(value => value === ROOM_DIMENSIONS.min / scale ? ROOM_DIMENSIONS.min : value === ROOM_DIMENSIONS.max / scale ? ROOM_DIMENSIONS.max : value * scale);
  const scene = createDefaultScene();
  const [width, depth, height] = size;
  Object.assign(scene.room, {width, depth, height});
  scene.sources[0].position = {x: width * .25, y: depth * .5, z: height * .5};
  scene.receivers[0].position = {x: width * .75, y: depth * .5, z: height * .5};
  if (validateScene(scene).length) throw new Error(INVALID);
  return scene;
}

/** 📦 Exports the room envelope as an outward-facing indexed OBJ with Z up. */
export function encodeRoomObj(scene, unit = "m") {
  if (validateScene(scene).length) throw new Error(INVALID);
  const scale = scaleOf(unit), { width, depth, height } = scene.room;
  const [x, y, z] = [width / scale, depth / scale, height / scale];
  const points = [[0,0,0],[x,0,0],[0,y,0],[x,y,0],[0,0,z],[x,0,z],[0,y,z],[x,y,z]];
  return ["# " + ROOM_SOLID_NAMES[unit], ...points.map(point => "v " + point.join(" ")), ...faces.map(face => "f " + face.map(index => index + 1).join(" ")), ""].join("\n");
}
