/** 🔄️ Turns the common mesh files into GLB, the TypeScript twin of the Rust model interchange: glTF is Y-up in metres, OBJ is
 * read as that, STL as Z-up millimetres and PLY as Z-up metres. Objects, groups and `solid`s become named nodes, `usemtl`
 * becomes named materials. Every step yields its progress from 0 to 1, so a caller can run it in slices and stop it.
 * @see https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html */
import { triangulateFace, type FacePoint } from "../../../../../../../../../🔨️modules/📐️geometry/🔺️triangulation/🟦️.ts";

export type ModelFormat = "glb" | "gltf" | "obj" | "stl" | "ply";
const FORMATS: readonly ModelFormat[] = ["glb", "gltf", "obj", "stl", "ply"];
const DECLARED: Readonly<Record<string, ModelFormat>> = { "model/gltf-binary": "glb", "model/gltf+json": "gltf", "model/obj": "obj", "model/stl": "stl", "model/ply": "ply" };
const STL_METRES_PER_UNIT = 0.001;
const TRIANGLES = 4;
const LINES = 1;
const BATCH = 2_048;

/** 🚫️ Why a file is not stored. */
export class ModelFault extends Error {
  readonly fault: "unsupported" | "malformed" | "external" | "empty" | "too-large";
  readonly detail?: number | string;

  constructor(fault: ModelFault["fault"], detail?: number | string) {
    super(`model.${fault}`);
    this.fault = fault;
    this.detail = detail;
    this.name = "ModelFault";
  }

  /** 🧾️ `<fault>[:<line or file>]`, what the import command reads back. */
  get statement(): string {
    return this.detail === undefined ? this.fault : `${this.fault}:${this.detail}`;
  }
}

const damaged = (line?: number): ModelFault => new ModelFault("malformed", line);
/** 👣️ A conversion in progress: yields the done share and returns its result. */
export type Steps<Result> = Generator<number, Result, void>;
type Json = Record<string, unknown>;
type Vector = [number, number, number];

/** 🏷️ The supported format the extension of `name` states. */
export function namedModelFormatV1(name: string): ModelFormat | undefined {
  const lower = name.toLowerCase();
  return FORMATS.find((format) => lower.length > format.length + 1 && lower.endsWith(`.${format}`));
}

const starts = (bytes: Uint8Array, text: string, at = 0): boolean => [...text].every((char, index) => bytes[at + index] === char.charCodeAt(0));
const view = (bytes: Uint8Array): DataView => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
const binaryStlBytes = (bytes: Uint8Array): number | undefined => (bytes.length < 84 ? undefined : view(bytes).getUint32(80, true) * 50 + 84);

/** 🔎️ The format of a file by its name, then its media type, then its first bytes. */
export function modelFormatV1(name: string, media: string, bytes: Uint8Array): ModelFormat | undefined {
  if (media === "model/gltf-binary" && starts(bytes, "glTF")) return "glb";
  const stated = namedModelFormatV1(name) ?? DECLARED[media];
  if (stated !== undefined) return stated;
  if (starts(bytes, "glTF")) return "glb";
  if (starts(bytes, "ply\n") || starts(bytes, "ply\r")) return "ply";
  let at = 0;
  while (at < bytes.length && [9, 10, 12, 13, 32].includes(bytes[at]!)) at++;
  if (bytes[at] === 123) return "gltf";
  if (starts(bytes, "solid", at) || binaryStlBytes(bytes) === bytes.length) return "stl";
  for (let line = 0; line >= 0 && line < bytes.length; line = bytes.indexOf(10, line) + 1 || -1) if (starts(bytes, "v ", line)) return "obj";
  return undefined;
}

//#region 🔖️Gltf
const utf8 = (bytes: Uint8Array): string => {
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    throw damaged();
  }
};

function readJson(bytes: Uint8Array): Json {
  try {
    const value: unknown = JSON.parse(utf8(bytes));
    if (typeof value === "object" && value !== null) return value as Json;
  } catch {
    throw damaged();
  }
  throw damaged();
}

function readGlb(bytes: Uint8Array): { document: Json; binary: number } {
  const word = (at: number): number => (at + 4 <= bytes.length ? view(bytes).getUint32(at, true) : -1);
  if (!starts(bytes, "glTF") || word(4) !== 2 || word(8) !== bytes.length || !starts(bytes, "JSON", 16)) throw damaged();
  const end = word(12) + 20;
  if (word(12) < 0 || end > bytes.length) throw damaged();
  const document = readJson(bytes.subarray(20, end));
  if (end === bytes.length) return { document, binary: 0 };
  const binary = word(end);
  if (binary < 0 || !starts(bytes, "BIN\0", end + 4) || end + 8 + binary > bytes.length) throw damaged();
  return { document, binary };
}

const record = (value: unknown): Json => {
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw damaged();
  return value as Json;
};
const list = (value: unknown, key: string): unknown[] => {
  const entries = typeof value === "object" && value !== null ? (value as Json)[key] : undefined;
  return Array.isArray(entries) ? entries : [];
};
const text = (value: unknown, key: string): string | undefined => {
  const entry = typeof value === "object" && value !== null ? (value as Json)[key] : undefined;
  return typeof entry === "string" ? entry : undefined;
};
const number = (value: unknown, key: string): number => {
  const entry = typeof value === "object" && value !== null ? (value as Json)[key] : undefined;
  if (entry === undefined) return 0;
  if (typeof entry !== "number" || !Number.isSafeInteger(entry) || entry < 0) throw damaged();
  return entry;
};
const external = (uri: string): ModelFault => new ModelFault("external", [...uri].slice(0, 80).join(""));

function dataUri(uri: string): { media: string; bytes: Uint8Array } {
  if (!uri.startsWith("data:")) throw external(uri);
  const at = uri.indexOf(";base64,");
  if (at < 0) throw damaged();
  const data = uri.slice(at + 8);
  if (data.length % 4 !== 0 || !/^[A-Za-z0-9+/]*={0,2}$/.test(data)) throw damaged();
  const bytes = new Uint8Array((data.length / 4) * 3 - (data.endsWith("==") ? 2 : data.endsWith("=") ? 1 : 0));
  for (let from = 0, to = 0; from < data.length; from += 65_536) {
    const chunk = atob(data.slice(from, from + 65_536));
    for (let index = 0; index < chunk.length; index++) bytes[to++] = chunk.charCodeAt(index);
  }
  return { media: uri.slice(5, at), bytes };
}

const COMPONENTS: Readonly<Record<number, number>> = { 5120: 1, 5121: 1, 5122: 2, 5123: 2, 5125: 4, 5126: 4 };
const ELEMENTS: Readonly<Record<string, number>> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT2: 4, MAT3: 9, MAT4: 16 };

/** 🔎️ Every reference of a glTF document stays inside it and there is something to draw. */
function checkDocument(document: Json, binary: number): void {
  if (!text(document.asset, "version")?.startsWith("2.")) throw damaged();
  for (const entry of [...list(document, "buffers"), ...list(document, "images")]) {
    const uri = text(entry, "uri");
    if (uri !== undefined && !uri.startsWith("data:")) throw external(uri);
  }
  const buffers = list(document, "buffers").map((buffer, index) => {
    const size = number(buffer, "byteLength");
    if (text(buffer, "uri") === undefined && (index !== 0 || size > binary)) throw damaged();
    return size;
  });
  const views = list(document, "bufferViews").map((entry) => {
    const size = number(entry, "byteLength"), end = number(entry, "byteOffset") + size, buffer = buffers[number(entry, "buffer")];
    if (buffer === undefined || end > buffer) throw damaged();
    return { size, stride: number(entry, "byteStride") };
  });
  const accessors = list(document, "accessors");
  for (const accessor of accessors) {
    if (record(accessor).bufferView === undefined) continue;
    const span = views[number(accessor, "bufferView")];
    const component = COMPONENTS[number(accessor, "componentType")], elements = ELEMENTS[text(accessor, "type") ?? ""];
    if (span === undefined || component === undefined || elements === undefined) throw damaged();
    const size = component * elements, count = number(accessor, "count");
    if (count === 0 || (count - 1) * Math.max(span.stride, size) + size + number(accessor, "byteOffset") > span.size) throw damaged();
  }
  let drawn = false;
  for (const mesh of list(document, "meshes"))
    for (const primitive of list(mesh, "primitives")) {
      const attributes = record(record(primitive).attributes);
      const indices = (primitive as Json).indices;
      for (const reference of [...Object.values(attributes), ...(indices === undefined ? [] : [indices])]) if (typeof reference !== "number" || !Number.isInteger(reference) || reference < 0 || reference >= accessors.length) throw damaged();
      drawn ||= attributes.POSITION !== undefined;
    }
  if (!drawn) throw new ModelFault("empty");
}

function* writeGlb(document: Json, binary: readonly Uint8Array[], binaryBytes: number, maximumBytes = Number.MAX_SAFE_INTEGER): Steps<Uint8Array<ArrayBuffer>> {
  const json = new TextEncoder().encode(JSON.stringify(document));
  const head = Math.ceil(json.length / 4) * 4, body = Math.ceil(binaryBytes / 4) * 4;
  if (20 + head + (body === 0 ? 0 : 8 + body) > maximumBytes) throw new ModelFault("too-large");
  const glb = new Uint8Array(20 + head + (body === 0 ? 0 : 8 + body));
  const words = view(glb);
  const magic = (at: number, value: string): void => [...value].forEach((char, index) => (glb[at + index] = char.charCodeAt(0)));
  magic(0, "glTF"), magic(16, "JSON");
  words.setUint32(4, 2, true), words.setUint32(8, glb.length, true), words.setUint32(12, head, true);
  glb.fill(32, 20, 20 + head);
  glb.set(json, 20);
  if (body !== 0) {
    words.setUint32(20 + head, body, true);
    magic(24 + head, "BIN\0");
    let at = 28 + head;
    for (const part of binary) for (let from = 0; from < part.length; from += 65_536) {
      const chunk = part.subarray(from, from + 65_536);
      glb.set(chunk, at), (at += chunk.length);
      yield 0.95;
    }
  }
  return glb;
}

/** 🧳️ A `.gltf` with embedded data as one GLB: its buffers and images move into the binary chunk. */
type GltfResource = Readonly<{ name: string; bytes: Uint8Array }>;

function relativePath(path: string): string {
  if (/[?#]/u.test(path)) throw external(path);
  let decoded: string;
  try { decoded = decodeURIComponent(path); } catch { throw external(path); }
  if (decoded.startsWith("/") || /[\\:\0]/u.test(decoded)) throw external(path);
  const parts = decoded.split("/").filter((part) => part !== "" && part !== ".");
  if (parts.length === 0 || parts.includes("..")) throw external(path);
  return parts.join("/");
}

/** 🧺️ A bounded set with exactly one glTF document, resolved only from the supplied companion bytes. */
export function* modelGltfFileSetStepsV1(files: readonly GltfResource[], maximumBytes: number): Steps<Uint8Array<ArrayBuffer>> {
  if (files.length === 0 || files.length > 64 || files.reduce((total, file) => total + file.bytes.length + file.name.length, 0) > maximumBytes) throw new ModelFault("too-large");
  const entries = new Map<string, Uint8Array>();
  for (const file of files) {
    const path = relativePath(file.name);
    if (path !== file.name || entries.has(path)) throw external(file.name);
    entries.set(path, file.bytes);
    yield 0.05;
  }
  const documents = files.filter((file) => file.name.toLowerCase().endsWith(".gltf"));
  if (documents.length !== 1) throw damaged();
  const document = documents[0]!;
  const slash = document.name.lastIndexOf("/"), base = slash < 0 ? "" : document.name.slice(0, slash + 1);
  const resolve = (uri: string, mime?: string): { media: string; bytes: Uint8Array } => {
    if (uri.startsWith("data:")) return dataUri(uri);
    const path = relativePath(uri), bytes = entries.get(base + path);
    if (bytes === undefined) throw external(uri);
    const lower = path.toLowerCase();
    const media = mime === undefined ? "application/octet-stream" : mime || (lower.endsWith(".png") ? "image/png" : lower.endsWith(".jpg") || lower.endsWith(".jpeg") ? "image/jpeg" : "");
    if (mime !== undefined && media !== "image/png" && media !== "image/jpeg") throw damaged();
    return { media, bytes };
  };
  const glb = yield* packGltf(document.bytes, resolve, maximumBytes);
  if (glb.length > maximumBytes) throw new ModelFault("too-large");
  return glb;
}

function* packGltf(bytes: Uint8Array, resolve: (uri: string, mime?: string) => { media: string; bytes: Uint8Array } = dataUri, maximumBytes = Number.MAX_SAFE_INTEGER): Steps<Uint8Array<ArrayBuffer>> {
  const document = readJson(utf8(bytes).startsWith("\uFEFF") ? bytes.subarray(3) : bytes);
  const binary: Uint8Array[] = [];
  let size = 0;
  const append = (part: Uint8Array): number => {
    const padding = (4 - (size % 4)) % 4;
    if (size + padding + part.length > maximumBytes) throw new ModelFault("too-large");
    if (padding > 0) binary.push(new Uint8Array(padding)), (size += padding);
    const at = size;
    binary.push(part), (size += part.length);
    return at;
  };
  const bases: { base: number; size: number }[] = [];
  for (const buffer of list(document, "buffers")) {
    yield 0.2;
    const uri = text(buffer, "uri");
    if (uri === undefined) throw damaged();
    const data = resolve(uri).bytes, length = number(buffer, "byteLength");
    if (length > data.length) throw damaged();
    bases.push({ base: append(data.subarray(0, length)), size: length });
  }
  const views: unknown[] = list(document, "bufferViews").map((entry) => {
    const target = bases[number(entry, "buffer")], offset = number(entry, "byteOffset");
    if (target === undefined || offset + number(entry, "byteLength") > target.size) throw damaged();
    return { ...record(entry), buffer: 0, byteOffset: target.base + offset };
  });
  const images: unknown[] = [];
  for (const image of list(document, "images")) {
    yield 0.6;
    const entry = { ...record(image) }, uri = text(image, "uri");
    if (uri !== undefined) {
      const { media, bytes: data } = resolve(uri, text(image, "mimeType") ?? "");
      delete entry.uri;
      entry.bufferView = views.length;
      entry.mimeType = media;
      views.push({ buffer: 0, byteOffset: append(data), byteLength: data.length });
    }
    images.push(entry);
  }
  if (images.length > 0) document.images = images;
  if (size > 0) {
    document.buffers = [{ byteLength: size }];
    document.bufferViews = views;
  }
  checkDocument(document, size);
  return yield* writeGlb(document, binary, size, maximumBytes);
}
//#endregion 🔖️Gltf

//#region 🔖️Scene
type Surface = { material: number; mode: number; points: number[]; normals: number[]; indices: number[]; corners: Map<string, number> };
type Part = { name: string; surfaces: Surface[] };

class Scene {
  readonly parts: Part[] = [];
  readonly materials: string[] = [""];
  #named = new Map<string, Part>();

  material(name: string): number {
    const known = this.materials.indexOf(name);
    return known >= 0 ? known : this.materials.push(name) - 1;
  }

  surface(name: string, material: number, mode: number): Surface {
    let part = this.#named.get(name);
    if (part === undefined) this.parts.push((part = { name, surfaces: [] })), this.#named.set(name, part);
    let surface = part.surfaces.find((entry) => entry.material === material && entry.mode === mode);
    if (surface === undefined) part.surfaces.push((surface = { material, mode, points: [], normals: [], indices: [], corners: new Map() }));
    return surface;
  }

  *write(): Steps<Uint8Array<ArrayBuffer>> {
    const parts = this.parts.map((part) => ({ name: part.name, surfaces: part.surfaces.filter((surface) => surface.indices.length > 0) })).filter((part) => part.surfaces.length > 0);
    if (parts.length === 0) throw new ModelFault("empty");
    const binary: Uint8Array[] = [], views: Json[] = [], accessors: Json[] = [], meshes: Json[] = [], nodes: Json[] = [];
    let size = 0, done = 0;
    const add = (data: Uint8Array, target: number, accessor: Json): number => {
      views.push({ buffer: 0, byteOffset: size, byteLength: data.length, target });
      binary.push(data), (size += data.length);
      return accessors.push({ ...accessor, bufferView: views.length - 1 }) - 1;
    };
    function* floats(values: readonly number[]): Steps<Uint8Array> {
      const bytes = new Uint8Array(values.length * 4), words = view(bytes);
      for (let at = 0; at < values.length; at++) {
        words.setFloat32(at * 4, values[at]!, true);
        if (at % (BATCH * 8) === 0) yield 0.9;
      }
      return bytes;
    }
    for (const part of parts) {
      const primitives: Json[] = [];
      for (const surface of part.surfaces) {
        yield 0.7 + (0.3 * done++) / (done + 1);
        const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
        for (let at = 0; at < surface.points.length; at++) {
          low[at % 3] = Math.min(low[at % 3]!, surface.points[at]!);
          high[at % 3] = Math.max(high[at % 3]!, surface.points[at]!);
          if (at % (BATCH * 8) === 0) yield 0.8;
        }
        const vectors = (values: readonly number[]): Json => ({ componentType: 5126, count: values.length / 3, type: "VEC3" });
        const attributes: Json = { POSITION: add(yield* floats(surface.points), 34962, { ...vectors(surface.points), min: low, max: high }) };
        if (surface.normals.length === surface.points.length) attributes.NORMAL = add(yield* floats(surface.normals), 34962, vectors(surface.normals));
        const indices = new Uint8Array(surface.indices.length * 4), words = view(indices);
        for (let at = 0; at < surface.indices.length; at++) {
          words.setUint32(at * 4, surface.indices[at]!, true);
          if (at % (BATCH * 8) === 0) yield 0.9;
        }
        primitives.push({ attributes, indices: add(indices, 34963, { componentType: 5125, count: surface.indices.length, type: "SCALAR" }), material: surface.material, mode: surface.mode });
      }
      const mesh: Json = { primitives }, node: Json = { mesh: meshes.length };
      if (part.name !== "") {
        node.name = part.name;
        if (parts.length > 1 || part.surfaces.every((surface) => surface.material === part.surfaces[0]!.material)) mesh.name = part.name;
      }
      meshes.push(mesh), nodes.push(node);
    }
    const materials = this.materials.map((name) => ({ doubleSided: true, pbrMetallicRoughness: { baseColorFactor: [0.8, 0.8, 0.8, 1], metallicFactor: 0, roughnessFactor: 1 }, ...(name === "" ? {} : { name }) }));
    const document = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: nodes.map((_, at) => at) }], nodes, meshes, materials, accessors, bufferViews: views, buffers: [{ byteLength: size }] };
    return yield* writeGlb(document, binary, size);
  }
}

function corner(surface: Surface, key: string, point: Vector, normal: Vector | undefined): void {
  let index = surface.corners.get(key);
  if (index === undefined) {
    index = surface.points.length / 3;
    surface.corners.set(key, index);
    surface.points.push(point[0], point[1], point[2]);
    if (normal !== undefined) surface.normals.push(normal[0], normal[1], normal[2]);
  }
  surface.indices.push(index);
}

const finite = (value: number): number | undefined => {
  const single = Math.fround(value);
  return Number.isFinite(single) ? single : undefined;
};

const vector = (x: number | undefined, y: number | undefined, z: number | undefined): Vector | undefined => (x === undefined || y === undefined || z === undefined ? undefined : [x, y, z]);
/** 🧭️ A Z-up point in glTF's Y-up frame. */
const fromZUp = (x: number, y: number, z: number, scale: number): Vector | undefined => vector(finite(x * scale), finite(z * scale), finite(-y * scale));

function unit([x, y, z]: Vector): Vector | undefined {
  const size = Math.fround(Math.sqrt(Math.fround(Math.fround(Math.fround(x * x) + Math.fround(y * y)) + Math.fround(z * z))));
  return Number.isFinite(size) && size > 0 ? [Math.fround(x / size), Math.fround(y / size), Math.fround(z / size)] : undefined;
}

const triangles = (corners: readonly FacePoint[]) => (corners.length === 3 ? [[0, 1, 2] as const] : triangulateFace(corners));

const DECIMAL = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
/** 🔢️ A number as Rust reads it, `undefined` for any other word. */
function float(word: string | undefined): number | undefined {
  if (word === undefined) return undefined;
  if (DECIMAL.test(word)) return Number(word);
  const special = /^([+-]?)(inf|infinity|nan)$/i.exec(word);
  return special === null ? undefined : special[2]!.toLowerCase() === "nan" ? Number.NaN : special[1] === "-" ? -Infinity : Infinity;
}

const coordinate = (word: string | undefined): number | undefined => {
  const value = float(word);
  return value === undefined || !Number.isFinite(value) ? undefined : value;
};

/** 📜️ The lines of `source` with their numbers, without cutting the text up front. */
function* lines(source: string): Generator<readonly [string, number]> {
  for (let from = 0, number = 1; from < source.length; number++) {
    let end = source.indexOf("\n", from);
    if (end < 0) end = source.length;
    yield [source.slice(from, source.charCodeAt(end - 1) === 13 && end < source.length ? end - 1 : end), number];
    from = end + 1;
  }
}

const split = (line: string): [string, string] => {
  const at = line.search(/\s/);
  return at < 0 ? [line, ""] : [line.slice(0, at), line.slice(at + 1).trim()];
};
const words = (rest: string): string[] => (rest === "" ? [] : rest.split(/\s+/));
//#endregion 🔖️Scene

//#region 🔖️Obj
/** 🔢️ A 1-based or end-relative OBJ index among `count` records. */
function objIndex(word: string | undefined, count: number): number | undefined {
  if (word === undefined || !/^[+-]?\d+$/.test(word)) return undefined;
  const raw = Number(word), index = raw > 0 ? raw - 1 : raw < 0 ? count + raw : -1;
  return index >= 0 && index < count ? index : undefined;
}

function* readObj(bytes: Uint8Array): Steps<Scene> {
  if (bytes.includes(0)) throw damaged();
  const source = new TextDecoder().decode(bytes);
  const scene = new Scene();
  const points: Vector[] = [], normals: Vector[] = [];
  let object = "", group = "", material = 0, held = "", read = 0;
  for (const [line, number] of lines(source)) {
    read += line.length + 1;
    if (number % BATCH === 0) yield (0.7 * read) / source.length;
    if (line.endsWith("\\")) {
      held += `${line.slice(0, -1)} `;
      continue;
    }
    const whole = held + line;
    held = "";
    const hash = whole.indexOf("#");
    const [keyword, rest] = split((hash < 0 ? whole : whole.slice(0, hash)).trim());
    const part = group === "" ? object : group;
    if (keyword === "v" || keyword === "vn") {
      const [x, y, z] = words(rest).slice(0, 3).map((word) => {
        const value = coordinate(word);
        return value === undefined ? undefined : finite(value);
      });
      const read = vector(x, y, z);
      if (read === undefined) throw damaged(number);
      (keyword === "v" ? points : normals).push(read);
    } else if (keyword === "o") (object = rest), (group = "");
    else if (keyword === "g") group = rest === "default" || rest === "off" ? "" : rest;
    else if (keyword === "usemtl") material = scene.material(rest);
    else if (keyword === "f" || keyword === "l") {
      const corners = words(rest).map((word) => {
        const fields = word.split("/");
        const point = objIndex(fields[0], points.length);
        const normal = fields[2] ? objIndex(fields[2], normals.length) : -1;
        if (point === undefined || normal === undefined) throw damaged(number);
        return { point, normal };
      });
      const put = (surface: Surface, entry: { point: number; normal: number }): void => corner(surface, `${entry.point},${entry.normal}`, points[entry.point]!, entry.normal < 0 ? undefined : unit(normals[entry.normal]!));
      if (keyword === "l") {
        if (corners.length < 2) throw damaged(number);
        const surface = scene.surface(part, material, LINES);
        for (let at = 0; at + 1 < corners.length; at++) put(surface, { point: corners[at]!.point, normal: -1 }), put(surface, { point: corners[at + 1]!.point, normal: -1 });
      } else {
        if (corners.length < 3) throw damaged(number);
        const faces = triangles(corners.map((entry) => points[entry.point]!));
        if (faces === null) throw damaged(number);
        const surface = scene.surface(part, material, TRIANGLES);
        for (const face of faces) for (const at of face) put(surface, corners[at]!);
      }
    }
  }
  return scene;
}
//#endregion 🔖️Obj

//#region 🔖️Stl
const bits = new Float32Array(3), integers = new Uint32Array(bits.buffer);
const bitKey = (point: Vector): string => (bits.set(point), `${integers[0]},${integers[1]},${integers[2]}`);

function facet(scene: Scene, name: string, values: ArrayLike<number>): boolean {
  const points = [0, 3, 6].map((at) => fromZUp(values[at]!, values[at + 1]!, values[at + 2]!, STL_METRES_PER_UNIT));
  const [a, b, c] = points;
  if (a === undefined || b === undefined || c === undefined) return false;
  const equal = (left: Vector, right: Vector): boolean => left[0] === right[0] && left[1] === right[1] && left[2] === right[2];
  if (equal(a, b) || equal(b, c) || equal(c, a)) return true;
  const surface = scene.surface(name, 0, TRIANGLES);
  for (const point of [a, b, c]) corner(surface, bitKey(point), point, undefined);
  return true;
}

function* readStl(bytes: Uint8Array): Steps<Scene> {
  const scene = new Scene();
  if (binaryStlBytes(bytes) === bytes.length) {
    const data = view(bytes), values = new Float64Array(9);
    for (let at = 84, number = 0; at < bytes.length; at += 50, number++) {
      if (number % BATCH === 0) yield (0.7 * at) / bytes.length;
      for (let value = 0; value < 9; value++) values[value] = data.getFloat32(at + 12 + value * 4, true);
      if (!facet(scene, "", values)) throw damaged();
    }
    return scene;
  }
  const source = new TextDecoder().decode(bytes);
  if (!source.trimStart().startsWith("solid") || bytes.includes(0)) throw damaged();
  let name = "", open = false, corners: number[] = [], last = 0, read = 0;
  for (const [line, number] of lines(source)) {
    last = number;
    read += line.length + 1;
    if (number % BATCH === 0) yield (0.7 * read) / source.length;
    const [keyword, rest] = split(line.trim());
    if (keyword === "") continue;
    if (keyword === "solid" && !open) (name = rest), (open = true);
    else if (!open) throw damaged(number);
    else if (keyword === "facet" || keyword === "endfacet" || keyword === "outer") corners = [];
    else if (keyword === "vertex") {
      const values = words(rest).slice(0, 3).map(coordinate);
      if (values.length < 3 || values.includes(undefined)) throw damaged(number);
      corners.push(...(values as number[]));
    } else if (keyword === "endloop") {
      if (corners.length !== 9 || !facet(scene, name, corners)) throw damaged(number);
    } else if (keyword === "endsolid") open = false;
    else throw damaged(number);
  }
  if (open) throw damaged(last);
  return scene;
}
//#endregion 🔖️Stl

//#region 🔖️Ply
type Kind = readonly [bytes: number, read: (data: DataView, at: number, little: boolean) => number];
const KINDS: Readonly<Record<string, Kind>> = Object.fromEntries(
  (
    [
      [["char", "int8"], 1, (data, at) => data.getInt8(at)],
      [["uchar", "uint8"], 1, (data, at) => data.getUint8(at)],
      [["short", "int16"], 2, (data, at, little) => data.getInt16(at, little)],
      [["ushort", "uint16"], 2, (data, at, little) => data.getUint16(at, little)],
      [["int", "int32"], 4, (data, at, little) => data.getInt32(at, little)],
      [["uint", "uint32"], 4, (data, at, little) => data.getUint32(at, little)],
      [["float", "float32"], 4, (data, at, little) => data.getFloat32(at, little)],
      [["double", "float64"], 8, (data, at, little) => data.getFloat64(at, little)],
    ] as const satisfies readonly (readonly [readonly string[], number, Kind[1]])[]
  ).flatMap(([names, bytes, read]) => names.map((name) => [name, [bytes, read] as Kind])),
);
type Property = { name: string; count?: Kind; kind: Kind };
type Element = { name: string; rows: number; properties: Property[] };

function plyHeader(header: string): { format: string | undefined; elements: Element[] } {
  const rows = [...lines(header)].map(([line]) => line.trim());
  if (rows[0] !== "ply") throw damaged(1);
  let format: string | undefined;
  const elements: Element[] = [];
  const kind = (name: string): Kind | undefined => (Object.hasOwn(KINDS, name) ? KINDS[name] : undefined);
  for (let at = 1; at < rows.length; at++) {
    const [head, ...rest] = words(rows[at]!);
    const element = elements.at(-1);
    if (head === undefined || head === "comment" || head === "obj_info") continue;
    if (head === "format" && rest.length === 2) format = rest[0];
    else if (head === "element" && rest.length === 2 && /^\+?\d+$/.test(rest[1]!)) elements.push({ name: rest[0]!, rows: Number(rest[1]), properties: [] });
    else if (head === "property" && rest.length === 4 && rest[0] === "list" && element && kind(rest[1]!) && kind(rest[2]!)) element.properties.push({ name: rest[3]!, count: kind(rest[1]!), kind: kind(rest[2]!)! });
    else if (head === "property" && rest.length === 2 && element && kind(rest[0]!)) element.properties.push({ name: rest[1]!, kind: kind(rest[0]!)! });
    else throw damaged(at + 1);
  }
  return { format, elements };
}

function* readPly(bytes: Uint8Array): Steps<Scene> {
  const marker = "end_header";
  let end = bytes.indexOf(101);
  while (end >= 0 && !starts(bytes, marker, end)) end = bytes.indexOf(101, end + 1);
  const start = end < 0 ? 0 : bytes.indexOf(10, end) + 1;
  if (start === 0) throw damaged();
  const { format, elements } = plyHeader(utf8(bytes.subarray(0, end)));
  const data = bytes.subarray(start), binary = view(data);
  let next: (kind: Kind) => number | undefined;
  if (format === "ascii") {
    const source = utf8(data), word = /[^\t\n\f\r ]+/g;
    next = () => float(word.exec(source)?.[0]);
  } else if (format === "binary_little_endian" || format === "binary_big_endian") {
    const little = format === "binary_little_endian";
    let at = 0;
    next = ([size, read]) => {
      if (at + size > data.length) return undefined;
      const value = read(binary, at, little);
      at += size;
      return value;
    };
  } else throw damaged();
  const value = (kind: Kind): number => {
    const read = next(kind);
    if (read === undefined) throw damaged();
    return read;
  };
  const points: Vector[] = [], normals: Vector[] = [], faces: number[][] = [], edges: [number, number][] = [];
  let row = 0;
  for (const element of elements) {
    if (element.rows > data.length || (element.rows > 0 && element.properties.length === 0)) throw damaged();
    for (let number = 0; number < element.rows; number++) {
      if (++row % BATCH === 0) yield (0.4 * number) / element.rows;
      const scalars = new Map<string, number>();
      let corners: number[] | undefined;
      for (const property of element.properties) {
        if (property.count === undefined) {
          scalars.set(property.name, value(property.kind));
          continue;
        }
        const count = value(property.count);
        if (!(count >= 0 && count <= data.length)) throw damaged();
        const values = Array.from({ length: Math.trunc(count) }, () => value(property.kind));
        if (property.name === "vertex_indices" || property.name === "vertex_index") corners = values;
      }
      const triple = (x: string, y: string, z: string): Vector | undefined => (scalars.has(x) && scalars.has(y) && scalars.has(z) ? fromZUp(scalars.get(x)!, scalars.get(y)!, scalars.get(z)!, 1) : undefined);
      if (element.name === "vertex") {
        const point = triple("x", "y", "z"), normal = triple("nx", "ny", "nz");
        if (point === undefined) throw damaged();
        points.push(point);
        const directed = normal && unit(normal);
        if (directed !== undefined) normals.push(directed);
      } else if (element.name === "face") {
        if (corners === undefined) throw damaged();
        faces.push(corners);
      } else if (element.name === "edge") {
        const from = scalars.get("vertex1"), to = scalars.get("vertex2");
        if (from === undefined || to === undefined) throw damaged();
        edges.push([from, to]);
      }
    }
  }
  const index = (value: number): number => {
    if (!(value >= 0 && Number.isInteger(value) && value < points.length)) throw damaged();
    return value;
  };
  const smooth = normals.length === points.length;
  const scene = new Scene();
  const put = (surface: Surface, point: number): void => corner(surface, String(point), points[point]!, smooth ? normals[point] : undefined);
  for (let number = 0; number < faces.length; number++) {
    if (number % BATCH === 0) yield 0.4 + (0.3 * number) / faces.length;
    const face = faces[number]!.map(index);
    if (face.length < 3) throw damaged();
    const surface = scene.surface("", 0, TRIANGLES);
    const split = triangles(face.map((point) => points[point]!));
    if (split === null) throw damaged();
    for (const triangle of split) for (const at of triangle) put(surface, face[at]!);
  }
  for (const [from, to] of edges) {
    const ends = [index(from), index(to)];
    const surface = scene.surface("", 0, LINES);
    for (const point of ends) put(surface, point);
  }
  return scene;
}
//#endregion 🔖️Ply

/** 📥️ The GLB of the model file `bytes` called `name`. A GLB is checked and answered as it is; every other format is converted
 * to at most `maximumBytes`. Throws a {@link ModelFault}. */
export function* modelGlbStepsV1(name: string, media: string, bytes: Uint8Array<ArrayBuffer>, maximumBytes: number): Steps<Uint8Array<ArrayBuffer>> {
  const format = modelFormatV1(name, media, bytes);
  if (format === undefined) throw new ModelFault("unsupported");
  if (format === "glb") {
    const { document, binary } = readGlb(bytes);
    yield 0.5;
    checkDocument(document, binary);
    return bytes;
  }
  const glb = format === "gltf" ? yield* packGltf(bytes) : yield* (yield* { obj: readObj, stl: readStl, ply: readPly }[format](bytes)).write();
  if (glb.length > maximumBytes) throw new ModelFault("too-large");
  return glb;
}
