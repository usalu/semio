/** 🔄️ Turns the common mesh files into GLB, the TypeScript twin of the Rust model interchange: glTF is Y-up in metres, OBJ is
 * read as that, STL as Z-up millimetres and PLY as Z-up metres. Objects, groups and `solid`s become named nodes, `usemtl`
 * becomes named materials. Every step yields its progress from 0 to 1, so a caller can run it in slices and stop it.
 * @see https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html */
import { BREP_ASSEMBLY_EXTENSION, brepAssemblyParts, validateBrepAssemblyOwnership } from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-assembly.ts";
import { decodePayload } from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";
import { GLB_BREP_SOURCE_EXTENSION, GLB_BREP_TOPOLOGY_EXTENSION, MAX_BREP_ASSEMBLY_ATTACHMENT_BYTES, MAX_BREP_SOURCE_BYTES, MAX_BREP_SOURCE_PREFIX_BYTES, MAX_BREP_TOPOLOGY_BYTES, brepAttachmentIndex, brepAttachmentRangesOverlap, brepRawBufferView, isBrepSourceCarrier } from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-attachments.ts";
import { triangulateFaceSteps, type FacePoint, type FaceTriangles } from "../../../../../../../../../🔨️modules/📐️geometry/🔺️triangulation/🟦️.ts";

import { OBJ_SOURCE_EXTENSION, validObjSourceViewsV1 } from "./📎️obj-source.ts";
import { TEXTURE_SIGNATURE_BYTES, textureEncodingV1, textureFileEncodingV1 } from "./🖼️texture-encoding.ts";

export type ModelFormat = "glb" | "gltf" | "obj" | "stl" | "ply";
const FORMATS: readonly ModelFormat[] = ["glb", "gltf", "obj", "stl", "ply"];
const DECLARED: Readonly<Record<string, ModelFormat>> = { "model/gltf-binary": "glb", "model/gltf+json": "gltf", "model/obj": "obj", "model/stl": "stl", "model/ply": "ply" };
const STL_METRES_PER_UNIT = 0.001;
const TRIANGLES = 4;
const LINES = 1;
const BATCH = 2_048;
const SINGLE_TRIANGLE: FaceTriangles = [[0, 1, 2]];
const GLB_BINARY_PREFIX_BYTES = 28;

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

type ByteRange = Readonly<{ offset: number; length: number; extent?: number }>;
type RangedSteps<Result> = Generator<number | ByteRange, Result, Uint8Array | undefined>;

function glbJsonEnd(prefix: Uint8Array, fileBytes: number): number {
  if (prefix.length < 20 || !starts(prefix, "glTF") || !starts(prefix, "JSON", 16)) throw damaged();
  const header = view(prefix);
  const end = header.getUint32(12, true) + 20;
  if (header.getUint32(4, true) !== 2 || header.getUint32(8, true) !== fileBytes || end > fileBytes) throw damaged();
  return end;
}

function glbBinaryLength(prefix: Uint8Array, remaining: number): number {
  if (prefix.length < 8 || !starts(prefix, "BIN\0", 4)) throw damaged();
  const length = view(prefix).getUint32(0, true);
  if (length > remaining - 8) throw damaged();
  return length;
}

function* readRange(range: ByteRange): RangedSteps<Uint8Array> {
  const bytes = yield range;
  if (bytes?.byteLength !== range.length) throw damaged();
  return bytes;
}

function readGlb(bytes: Uint8Array): { document: Json; binary: number; binaryOffset: number } {
  const end = glbJsonEnd(bytes, bytes.length);
  const document = readJson(bytes.subarray(20, end));
  if (end === bytes.length) return { document, binary: 0, binaryOffset: bytes.length };
  return { document, binary: glbBinaryLength(bytes.subarray(end, end + 8), bytes.length - end), binaryOffset: end + 8 };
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
const external = (uri: string): ModelFault => new ModelFault("external", [...uri.slice(0, 160)].slice(0, 80).join(""));

type GltfResourceRequest = Readonly<{ byteLength: number } | { mime: string }>;

function base64Payload(uri: string) {
  if (!uri.startsWith("data:")) throw external(uri);
  const marker = uri.indexOf(";base64,");
  if (marker < 5) throw damaged();
  const start = marker + 8;
  const encoded = uri.length - start;
  if (encoded % 4 !== 0) throw damaged();
  const available = encoded / 4 * 3 - (uri.endsWith("==") ? 2 : uri.endsWith("=") ? 1 : 0);
  return { marker, start, available };
}

function* dataUri(uri: string, request: GltfResourceRequest): Steps<{ media: string; bytes: Uint8Array }> {
  const { marker, start, available } = base64Payload(uri);
  const isBuffer = "byteLength" in request;
  const length = isBuffer ? request.byteLength : available;
  if (length > available) throw damaged();
  const bytes = new Uint8Array(length);
  for (let from = start, to = 0; from < uri.length; from += 65_536) {
    const end = Math.min(from + 65_536, uri.length);
    const encoded = uri.slice(from, end);
    if (!(end === uri.length ? /^[A-Za-z0-9+/]*={0,2}$/ : /^[A-Za-z0-9+/]*$/).test(encoded)) throw damaged();
    if (to < length) {
      const remaining = length - to;
      const chunk = atob(encoded.slice(0, Math.ceil(remaining / 3) * 4));
      const count = Math.min(chunk.length, remaining);
      for (let index = 0; index < count; index++) bytes[to++] = chunk.charCodeAt(index);
    }
    yield isBuffer ? 0.2 : 0.6;
  }
  return { media: uri.slice(5, marker), bytes };
}

const coreTextureMedia = (media: string | undefined) => media === "image/png" || media === "image/jpeg";

function inlineTextureSignature(uri: string, offset = 0, extent?: number): Uint8Array {
  const { start, available } = base64Payload(uri);
  const size = extent ?? available;
  if (offset > available - size) throw damaged();
  const length = Math.min(size, TEXTURE_SIGNATURE_BYTES);
  const first = start + Math.floor(offset / 3) * 4;
  const last = start + Math.ceil((offset + length) / 3) * 4;
  const skip = offset % 3;
  try {
    const prefix = atob(uri.slice(first, last)).slice(skip, skip + length);
    return Uint8Array.from(prefix, byte => byte.charCodeAt(0));
  } catch { throw damaged(); }
}

const COMPONENTS: Readonly<Record<number, number>> = { 5120: 1, 5121: 1, 5122: 2, 5123: 2, 5125: 4, 5126: 4 };
const ELEMENTS: Readonly<Record<string, number>> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT2: 4, MAT3: 9, MAT4: 16 };

const MESHOPT = "EXT_meshopt_compression";

function meshoptView(entry: unknown): Json | undefined {
  const extensions = record(entry).extensions;
  if (extensions === undefined) return undefined;
  const compressed = record(extensions)[MESHOPT];
  return compressed === undefined ? undefined : record(compressed);
}

function checkMeshoptView(entry: unknown, compressed: Json): number {
  const count = number(compressed, "count"), stride = number(compressed, "byteStride");
  const mode = text(compressed, "mode"), filter = text(compressed, "filter") ?? "NONE";
  if (count === 0 || count * stride !== number(entry, "byteLength") || number(compressed, "byteLength") === 0) throw damaged();
  const viewStride = number(entry, "byteStride");
  if (viewStride > 0 && viewStride !== stride) throw damaged();
  if (mode === "ATTRIBUTES") {
    if (stride < 4 || stride > 256 || stride % 4 !== 0) throw damaged();
    if (filter === "OCTAHEDRAL" && stride !== 4 && stride !== 8 || filter === "QUATERNION" && stride !== 8) throw damaged();
    if (!["NONE", "OCTAHEDRAL", "QUATERNION", "EXPONENTIAL"].includes(filter)) throw damaged();
  } else {
    if (filter !== "NONE" || (stride !== 2 && stride !== 4)) throw damaged();
    if (mode !== "INDICES" && (mode !== "TRIANGLES" || count % 3 !== 0)) throw damaged();
  }
  return count * stride;
}

/** 🔎️ Every reference of a glTF document stays inside it and there is something to draw. */
function* checkDocument(document: Json, binary: number, maximumBytes: number): RangedSteps<void> {
  if (!text(document.asset, "version")?.startsWith("2.")) throw damaged();
  for (const entry of [...list(document, "buffers"), ...list(document, "images")]) {
    const uri = text(entry, "uri");
    if (uri !== undefined && !uri.startsWith("data:")) throw external(uri);
  }
  const meshoptRequired = list(document, "extensionsRequired").includes(MESHOPT);
  const buffers = list(document, "buffers").map((buffer, index) => {
    const size = number(buffer, "byteLength");
    const uri = text(buffer, "uri");
    const fallback = uri === undefined && (index !== 0 || binary === 0);
    if (fallback ? !meshoptRequired || size === 0 : uri === undefined && size > binary) throw damaged();
    return { size, fallback, uri };
  });
  const extent = (entry: unknown) => {
    const size = number(entry, "byteLength"), offset = number(entry, "byteOffset"), buffer = buffers[number(entry, "buffer")];
    if (buffer === undefined || offset > buffer.size - size) throw damaged();
    return { size, fallback: buffer.fallback };
  };
  let decoded = 0;
  const views = list(document, "bufferViews").map((entry) => {
    const span = extent(entry), compressed = meshoptView(entry);
    if (span.fallback && compressed === undefined) throw damaged();
    if (compressed !== undefined) {
      if (extent(compressed).fallback) throw damaged();
      decoded += checkMeshoptView(entry, compressed);
      if (decoded > maximumBytes) throw new ModelFault("too-large");
    }
    return { size: span.size, stride: number(entry, "byteStride"), buffer: number(entry, "buffer"), offset: number(entry, "byteOffset"), fallback: span.fallback, compressed: compressed !== undefined };
  });
  const extensions = typeof document.extensions === "object" && document.extensions !== null && !Array.isArray(document.extensions) ? document.extensions as Json : undefined;
  if (extensions !== undefined) {
    if (OBJ_SOURCE_EXTENSION in extensions &&
        (record(list(document, "buffers")[0]).uri !== undefined || !validObjSourceViewsV1(extensions[OBJ_SOURCE_EXTENSION], views, binary))) throw damaged();
    try {
      const source = brepAttachmentIndex(extensions[GLB_BREP_SOURCE_EXTENSION]);
      const topology = brepAttachmentIndex(extensions[GLB_BREP_TOPOLOGY_EXTENSION]);
      const attachment = (index: number, limit: number): { offset: number; length: number } => {
        const span = views[index];
        const view = brepRawBufferView(list(document, "bufferViews")[index], limit);
        if (!span || !view || view.buffer !== 0 || span.fallback || span.offset > binary - span.size) throw damaged();
        return { offset: span.offset, length: span.size };
      };
      const sourceCarrier = function* (range: ByteRange): RangedSteps<boolean> {
        const { length } = range;
        const prefix = yield* readRange({ ...range, length: Math.min(length, MAX_BREP_SOURCE_PREFIX_BYTES), extent: length });
        return isBrepSourceCarrier(prefix, length);
      };
      const assembly = brepAssemblyParts(extensions[BREP_ASSEMBLY_EXTENSION]);
      if (assembly && (source !== undefined || topology !== undefined)) throw damaged();
      if (assembly) {
        validateBrepAssemblyOwnership(document,assembly);
        const ranges: { byteOffset: number; byteLength: number }[] = [];
        let total = 0;
        for (const row of assembly) for (const [kind,index] of [["source",row.sourceBufferView],["topology",row.topologyBufferView]] as const) {
          if (index === undefined) continue;
          yield 0.7;
          const span = attachment(index, kind === "source" ? MAX_BREP_SOURCE_BYTES : MAX_BREP_TOPOLOGY_BYTES);
          total += span.length;
          if (total > MAX_BREP_ASSEMBLY_ATTACHMENT_BYTES) throw damaged();
          ranges.push({ byteOffset: span.offset, byteLength: span.length });
          if (kind === "source") {
            if (!(yield* sourceCarrier(span))) throw damaged();
          } else decodePayload(yield* readRange(span));
        }
        ranges.sort((a,b) => a.byteOffset-b.byteOffset);
        for (let i=1;i<ranges.length;i++) if (brepAttachmentRangesOverlap(ranges[i-1]!,ranges[i]!)) throw damaged();
      }
      const sourceSpan = source === undefined ? undefined : attachment(source, MAX_BREP_SOURCE_BYTES);
      const native = sourceSpan !== undefined && (yield* sourceCarrier(sourceSpan));
      if (sourceSpan && !native && sourceSpan.length > MAX_BREP_TOPOLOGY_BYTES) throw damaged();
      if (topology !== undefined) {
        const span = attachment(topology, MAX_BREP_TOPOLOGY_BYTES);
        yield* readRange({ offset: span.offset, length: 0, extent: span.length });
        if (source !== undefined) {
          const first = views[source]!, second = views[topology]!;
          if (!native || brepAttachmentRangesOverlap({ byteOffset: first.offset, byteLength: first.size }, { byteOffset: second.offset, byteLength: second.size })) throw damaged();
        }
      }
    } catch { throw damaged(); }
  }
  for (const image of list(document, "images")) {
    const uri = text(image, "uri"), declared = text(image, "mimeType");
    const inlineMedia = uri === undefined ? undefined : /^data:([^;,]*)[;,]/u.exec(uri)?.[1]?.toLowerCase();
    if (!coreTextureMedia(declared) && !coreTextureMedia(inlineMedia)) continue;
    const media = declared ?? inlineMedia;
    const view = record(image).bufferView;
    let signature: Uint8Array;
    if (uri !== undefined) {
      if (view !== undefined || media !== inlineMedia) throw damaged();
      signature = inlineTextureSignature(uri);
    } else {
      const span = view === undefined ? undefined : views[number(image, "bufferView")];
      if (!span) throw damaged();
      if (span.compressed) continue;
      const bufferUri = buffers[span.buffer]!.uri;
      signature = bufferUri === undefined
        ? yield* readRange({ offset: span.offset, length: Math.min(span.size, TEXTURE_SIGNATURE_BYTES), extent: span.size })
        : inlineTextureSignature(bufferUri, span.offset, span.size);
    }
    if (textureEncodingV1(signature) !== media) throw damaged();
  }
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

function* checkDocumentParts(document: Json, binary: number, maximumBytes: number, parts: readonly Uint8Array[]): Steps<void> {
  const check = checkDocument(document, binary, maximumBytes);
  let step = check.next();
  while (step.done !== true) {
    const next = step.value;
    if (typeof next === "number") {
      yield next;
      step = check.next();
      continue;
    }
    const { offset, length, extent = length } = next;
    let start = 0;
    let bytes: Uint8Array | undefined;
    for (const part of parts) {
      if (offset >= start && offset + extent <= start + part.length) {
        bytes = part.subarray(offset - start, offset - start + length);
        break;
      }
      start += part.length;
    }
    step = check.next(bytes);
  }
}

/** 🪟️ Validates stored GLB metadata and exact attachment ranges without reading the geometry chunk. */
export function* modelGlbRangeStepsV1(fileBytes: number, maximumBytes: number): RangedSteps<{ document: Json; binary: number; binaryOffset: number }> {
  if (fileBytes > maximumBytes) throw new ModelFault("too-large");
  const prefix = yield* readRange({ offset: 0, length: Math.min(20, fileBytes) });
  const end = glbJsonEnd(prefix, fileBytes);
  const document = readJson(yield* readRange({ offset: 20, length: end - 20 }));
  const remaining = fileBytes - end;
  const binaryOffset = remaining === 0 ? end : end + 8;
  const binary = remaining === 0 ? 0 : glbBinaryLength(yield* readRange({ offset: end, length: Math.min(8, remaining) }), remaining);
  yield 0.5;
  const check = checkDocument(document, binary, maximumBytes);
  let step = check.next();
  while (step.done !== true) {
    const next = step.value;
    if (typeof next === "number") {
      yield next;
      step = check.next();
    } else {
      step = check.next(yield* readRange({ offset: binaryOffset + next.offset, length: next.length }));
    }
  }
  return { document, binary, binaryOffset };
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

function normalizedResourcePath(path: string, original: string): string {
  if (path.startsWith("/") || /[\\:\0]/u.test(path)) throw external(original);
  const parts = path.split("/").filter((part) => part !== "" && part !== ".");
  if (parts.length === 0 || parts.includes("..")) throw external(original);
  return parts.join("/");
}

function relativeUriPath(uri: string): string {
  if (/[?#]/u.test(uri)) throw external(uri);
  let decoded: string;
  try { decoded = decodeURIComponent(uri); } catch { throw external(uri); }
  return normalizedResourcePath(decoded, uri);
}

/** 🧺️ A bounded set with exactly one glTF document, resolved only from the supplied companion bytes. */
export function* modelGltfFileSetStepsV1(files: readonly GltfResource[], maximumBytes: number): Steps<Uint8Array<ArrayBuffer>> {
  if (files.length === 0 || files.length > 64 || files.reduce((total, file) => total + file.bytes.length + file.name.length, 0) > maximumBytes) throw new ModelFault("too-large");
  const entries = new Map<string, Uint8Array>();
  for (const file of files) {
    const path = normalizedResourcePath(file.name, file.name);
    if (path !== file.name || entries.has(path)) throw external(file.name);
    entries.set(path, file.bytes);
    yield 0.05;
  }
  const documents = files.filter((file) => file.name.toLowerCase().endsWith(".gltf"));
  if (documents.length !== 1) throw damaged();
  const document = documents[0]!;
  const slash = document.name.lastIndexOf("/"), base = slash < 0 ? "" : document.name.slice(0, slash + 1);
  const resolve = function* (uri: string, request: GltfResourceRequest): Steps<{ media: string; bytes: Uint8Array }> {
    if (uri.startsWith("data:")) return yield* dataUri(uri, request);
    const mime = "mime" in request ? request.mime : undefined;
    const path = relativeUriPath(uri), bytes = entries.get(base + path);
    if (bytes === undefined) throw external(uri);
    const lower = path.toLowerCase();
    const media = mime === undefined ? "application/octet-stream" : mime || (lower.endsWith(".png") ? "image/png" : lower.endsWith(".jpg") || lower.endsWith(".jpeg") ? "image/jpeg" : "");
    if (mime !== undefined && textureFileEncodingV1(bytes) !== media) throw new ModelFault("malformed", uri);
    return { media, bytes };
  };
  const glb = yield* packGltf(document.bytes, resolve, maximumBytes);
  if (glb.length > maximumBytes) throw new ModelFault("too-large");
  return glb;
}

function* packGltf(bytes: Uint8Array, resolve: (uri: string, request: GltfResourceRequest) => Steps<{ media: string; bytes: Uint8Array }> = dataUri, maximumBytes = Number.MAX_SAFE_INTEGER): Steps<Uint8Array<ArrayBuffer>> {
  const hasBom = bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf;
  const document = readJson(hasBom ? bytes.subarray(3) : bytes);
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
  const bases: { buffer: number; offset: number; size: number }[] = [];
  const fallback: unknown[] = [];
  const meshoptRequired = list(document, "extensionsRequired").includes(MESHOPT);
  for (const buffer of list(document, "buffers")) {
    yield 0.2;
    const uri = text(buffer, "uri"), length = number(buffer, "byteLength");
    if (uri === undefined) {
      if (!meshoptRequired || length === 0) throw damaged();
      fallback.push(buffer);
      bases.push({ buffer: fallback.length, offset: 0, size: length });
    } else {
      const data = (yield* resolve(uri, { byteLength: length })).bytes;
      if (length > data.length) throw damaged();
      bases.push({ buffer: 0, offset: append(data.subarray(0, length)), size: length });
    }
  }
  const relocate = (entry: unknown): Json => {
    if (!Object.hasOwn(record(entry), "buffer")) throw damaged();
    const target = bases[number(entry, "buffer")], offset = number(entry, "byteOffset");
    if (target === undefined || offset > target.size - number(entry, "byteLength")) throw damaged();
    return { ...record(entry), buffer: target.buffer, byteOffset: target.offset + offset };
  };
  const views: unknown[] = list(document, "bufferViews").map((entry) => {
    const moved = relocate(entry), compressed = meshoptView(entry);
    if (compressed !== undefined) moved.extensions = { ...record(record(entry).extensions), [MESHOPT]: relocate(compressed) };
    return moved;
  });
  const images: unknown[] = [];
  const sharedImages = new Map<string, Map<string, number>>();
  for (const image of list(document, "images")) {
    yield 0.6;
    const entry = { ...record(image) }, uri = text(image, "uri");
    if (uri !== undefined) {
      const declared = text(image, "mimeType");
      const { media, bytes: data } = yield* resolve(uri, { mime: declared ?? "" });
      if (declared !== undefined && declared !== media && (coreTextureMedia(declared) || coreTextureMedia(media))) throw damaged();
      delete entry.uri;
      let byMedia = sharedImages.get(uri);
      if (!byMedia) sharedImages.set(uri, byMedia = new Map());
      let imageView = byMedia.get(media);
      if (imageView === undefined) {
        imageView = views.length;
        views.push({ buffer: 0, byteOffset: append(data), byteLength: data.length });
        byMedia.set(media, imageView);
      }
      entry.bufferView = imageView;
      entry.mimeType = media;
    }
    images.push(entry);
  }
  if (images.length > 0) document.images = images;
  if (size > 0) {
    document.buffers = [{ byteLength: size }, ...fallback];
    document.bufferViews = views;
  }
  yield* checkDocumentParts(document, size, maximumBytes, binary);
  return yield* writeGlb(document, binary, size, maximumBytes);
}
//#endregion 🔖️Gltf

//#region 🔖️Scene
type Surface = { material: number; mode: number; points: number[]; normals: number[]; uvs: number[]; hasUv: boolean; colors: number[]; indices: number[]; corners: Map<string, number> };
type Part = { name: string; surfaces: Map<number, Surface> };

export type PreparedObjMaterialV1 = Readonly<{
  baseColor: readonly [number, number, number, number];
  emissive?: readonly [number, number, number];
  image?: Readonly<{ path: string; bytes: Uint8Array; mediaType: "image/png" | "image/jpeg"; clamp?: boolean }>;
}>;
export type PreparedObjSetV1 = Readonly<{ primary: Uint8Array; materials: ReadonlyMap<string, PreparedObjMaterialV1> }>;
export type ObjSourceV1 = Readonly<{ path: string; sha256: string; bytes: Uint8Array }> &
  (Readonly<{ role: "obj" | "mtl"; mediaType?: never }> | Readonly<{ role: "texture"; mediaType: "image/png" | "image/jpeg" }>);

function linearSrgb(value: number): number {
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
}

class Scene {
  readonly #parts = new Map<string, Part>();
  readonly #materials = new Map<string, number>([["", 0]]);
  readonly #maximumBytes: number;
  #minimumBinaryBytes = 0;

  constructor(maximumBytes: number, private readonly objMaterials?: PreparedObjSetV1["materials"]) {
    this.#maximumBytes = maximumBytes;
  }

  material(name: string): number {
    const known = this.#materials.get(name);
    if (known !== undefined) return known;
    const index = this.#materials.size;
    this.#materials.set(name, index);
    return index;
  }

  surface(name: string, material: number, mode: number): Surface {
    let part = this.#parts.get(name);
    if (part === undefined) this.#parts.set(name, part = { name, surfaces: new Map() });
    const key = material * 2 + Number(mode === TRIANGLES);
    let surface = part.surfaces.get(key);
    if (surface === undefined) part.surfaces.set(key, surface = { material, mode, points: [], normals: [], uvs: [], hasUv: false, colors: [], indices: [], corners: new Map() });
    return surface;
  }

  corner(surface: Surface, key: string, point: Vector, normal: Vector | undefined, uv?: readonly [number, number], color?: Vector): void {
    let index = surface.corners.get(key);
    this.#minimumBinaryBytes += 4 + (index === undefined ? 12 : 0);
    if (GLB_BINARY_PREFIX_BYTES + this.#minimumBinaryBytes > this.#maximumBytes) throw new ModelFault("too-large");
    if (index === undefined) {
      index = surface.points.length / 3;
      surface.corners.set(key, index);
      surface.points.push(point[0], point[1], point[2]);
      if (normal !== undefined) surface.normals.push(normal[0], normal[1], normal[2]);
      if (uv !== undefined && !surface.hasUv) (surface.uvs.length = index * 2), surface.uvs.fill(0), (surface.hasUv = true);
      if (surface.hasUv) surface.uvs.push(...(uv ?? [0, 0]));
      if (color !== undefined && surface.colors.length === 0 && index > 0) (surface.colors.length = index * 3), surface.colors.fill(1);
      if (color !== undefined || surface.colors.length > 0) surface.colors.push(...(color ?? [1, 1, 1]));
    }
    surface.indices.push(index);
  }

  *write(sources?: readonly ObjSourceV1[]): Steps<Uint8Array<ArrayBuffer>> {
    const parts = [...this.#parts.values()].map((part) => ({ name: part.name, surfaces: [...part.surfaces.values()].filter((surface) => surface.indices.length > 0) })).filter((part) => part.surfaces.length > 0);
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
        const normals = surface.normals.length === surface.points.length;
        const colors = surface.colors.length === surface.points.length;
        const scalars = surface.points.length + surface.indices.length + (normals ? surface.normals.length : 0)
          + (colors ? surface.colors.length : 0) + (surface.hasUv ? surface.uvs.length : 0);
        if (GLB_BINARY_PREFIX_BYTES + size + 4 * scalars > this.#maximumBytes) throw new ModelFault("too-large");
        yield 0.7 + (0.3 * done++) / (done + 1);
        const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
        for (let at = 0; at < surface.points.length; at++) {
          low[at % 3] = Math.min(low[at % 3]!, surface.points[at]!);
          high[at % 3] = Math.max(high[at % 3]!, surface.points[at]!);
          if (at % (BATCH * 8) === 0) yield 0.8;
        }
        const vectors = (values: readonly number[]): Json => ({ componentType: 5126, count: values.length / 3, type: "VEC3" });
        const attributes: Json = { POSITION: add(yield* floats(surface.points), 34962, { ...vectors(surface.points), min: low, max: high }) };
        if (normals) attributes.NORMAL = add(yield* floats(surface.normals), 34962, vectors(surface.normals));
        if (colors) attributes.COLOR_0 = add(yield* floats(surface.colors), 34962, vectors(surface.colors));
        if (surface.hasUv) attributes.TEXCOORD_0 = add(yield* floats(surface.uvs), 34962, { componentType: 5126, count: surface.uvs.length / 2, type: "VEC2" });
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
    const colored = parts.some((part) => part.surfaces.some((surface) => surface.colors.length > 0));
    const images: Json[] = [], textures: Json[] = [], samplers: Json[] = [];
    const imageIndices = new Map<string, number>(), textureIndices = new Map<string, number>();
    const originalViews = new Map<Uint8Array, number>();
    const addOriginal = (bytes: Uint8Array): number => {
      const known = originalViews.get(bytes);
      if (known !== undefined) return known;
      const padded = Math.ceil(bytes.length / 4) * 4;
      if (GLB_BINARY_PREFIX_BYTES + size + padded > this.#maximumBytes) throw new ModelFault("too-large");
      const index = views.push({ buffer: 0, byteOffset: size, byteLength: bytes.length }) - 1;
      binary.push(bytes);
      if (padded !== bytes.length) binary.push(new Uint8Array(padded - bytes.length));
      size += padded;
      originalViews.set(bytes, index);
      return index;
    };
    const addImage = (image: NonNullable<PreparedObjMaterialV1["image"]>): number => {
      const key = `${image.clamp === true ? 1 : 0}:${image.path}`;
      const known = textureIndices.get(key);
      if (known !== undefined) return known;
      let source = imageIndices.get(image.path);
      if (source === undefined) {
        source = images.push({ mimeType: image.mediaType, bufferView: addOriginal(image.bytes) }) - 1;
        imageIndices.set(image.path, source);
      }
      if (image.clamp === true && samplers.length === 0) samplers.push({ wrapS: 33071, wrapT: 33071 });
      const texture = textures.push({ source, ...(image.clamp === true ? { sampler: 0 } : {}) }) - 1;
      textureIndices.set(key, texture);
      return texture;
    };
    const materials = [...this.#materials.keys()].map(name => {
      const definition = this.objMaterials?.get(name);
      const color = definition?.baseColor;
      const image = definition?.image;
      const baseColorFactor = color ? [linearSrgb(color[0]), linearSrgb(color[1]), linearSrgb(color[2]), color[3]]
        : colored ? [1, 1, 1, 1] : [0.8, 0.8, 0.8, 1];
      const pbrMetallicRoughness = { baseColorFactor, metallicFactor: 0, roughnessFactor: 1,
        ...(image ? { baseColorTexture: { index: addImage(image) } } : {}) };
      return { doubleSided: true, pbrMetallicRoughness, ...(name === "" ? {} : { name }),
        ...(definition?.emissive && { emissiveFactor: definition.emissive.map(linearSrgb) }),
        ...(baseColorFactor[3]! < 1 || image?.mediaType === "image/png" ? { alphaMode: "BLEND" } : {}) };
    });
    const encoder = new TextEncoder();
    const sourceOrder = { obj: 0, mtl: 1, texture: 2 } as const;
    const sourceFiles = sources?.map(source => ({ source, pathBytes: encoder.encode(source.path) }))
      .sort((left, right) => {
        const role = sourceOrder[left.source.role] - sourceOrder[right.source.role];
        if (role !== 0) return role;
        const a = left.pathBytes, b = right.pathBytes;
        for (let at = 0; at < Math.min(a.length, b.length); at++) {
          const order = a[at]! - b[at]!;
          if (order !== 0) return order;
        }
        return a.length - b.length;
      }).map(({ source: { path, role, sha256, mediaType, bytes } }) => ({
        path, role, sha256, byteLength: bytes.byteLength, bufferView: addOriginal(bytes), ...(mediaType ? { mediaType } : {}),
      }));
    const document = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: nodes.map((_, at) => at) }], nodes, meshes, materials, accessors, bufferViews: views, buffers: [{ byteLength: size }],
      ...(images.length ? { images, textures } : {}), ...(samplers.length ? { samplers } : {}),
      ...(sourceFiles ? { extensionsUsed: [OBJ_SOURCE_EXTENSION], extensions: { [OBJ_SOURCE_EXTENSION]: { version: 1, files: sourceFiles } } } : {}) };
    return yield* writeGlb(document, binary, size, this.#maximumBytes);
  }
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

function* triangles(corners: readonly FacePoint[], progress: number): Steps<FaceTriangles | null> {
  const steps = triangulateFaceSteps(corners);
  let step = steps.next();
  while (!step.done) {
    yield progress;
    step = steps.next();
  }
  return step.value;
}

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

function* readObj(bytes: Uint8Array, maximumBytes: number, materials?: PreparedObjSetV1["materials"]): Steps<Scene> {
  if (bytes.includes(0)) throw damaged();
  const source = new TextDecoder().decode(bytes);
  const scene = new Scene(maximumBytes, materials);
  const points: Vector[] = [], normals: Vector[] = [], uvs: [number, number][] = [], pointColors: (Vector | undefined)[] = [];
  let object = "", group = "", material = 0, textured = false, held = "", read = 0;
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
      const fields = words(rest);
      const [x, y, z] = fields.slice(0, 3).map((word) => {
        const value = coordinate(word);
        return value === undefined ? undefined : finite(value);
      });
      const read = vector(x, y, z);
      if (read === undefined) throw damaged(number);
      if (keyword === "vn") normals.push(read);
      else {
        let color: Vector | undefined;
        if (fields.length === 5 || fields.length > 6) throw damaged(number);
        if (fields.length === 6) {
          const rgb = fields.slice(3).map(coordinate);
          if (rgb.some(value => value === undefined || value < 0 || value > 1)) throw damaged(number);
          color = [linearSrgb(rgb[0]!), linearSrgb(rgb[1]!), linearSrgb(rgb[2]!)];
        }
        points.push(read);
        pointColors.push(color);
      }
    } else if (keyword === "mtllib" && rest !== "" && materials === undefined) throw external(rest);
    else if (keyword === "vt") {
      const [u, v = "0"] = words(rest);
      const x = coordinate(u), y = coordinate(v);
      const a = x === undefined ? undefined : finite(x), b = y === undefined ? undefined : finite(y);
      if (a === undefined || b === undefined) throw damaged(number);
      uvs.push([a, b]);
    } else if (keyword === "o") (object = rest), (group = "");
    else if (keyword === "g") group = rest === "default" || rest === "off" ? "" : rest;
    else if (keyword === "usemtl") {
      const definition = materials?.get(rest);
      if (materials !== undefined && definition === undefined) throw damaged(number);
      material = scene.material(rest);
      textured = definition?.image !== undefined;
    }
    else if (keyword === "f" || keyword === "l") {
      const progress = 0.7 * Math.min(1, read / source.length);
      const corners: { point: number; normal: number; uv: number }[] = [];
      const polygon: FacePoint[] = [];
      const tokens = rest.length <= BATCH ? words(rest) : rest.matchAll(/\S+/gu);
      for (const token of tokens) {
        const word = typeof token === "string" ? token : token[0];
        const fields = word.split("/", 3);
        const point = objIndex(fields[0], points.length);
        const uv = fields[1] ? objIndex(fields[1], uvs.length) : -1;
        const normal = fields[2] ? objIndex(fields[2], normals.length) : -1;
        if (point === undefined || uv === undefined || normal === undefined || (textured && uv < 0)) throw damaged(number);
        corners.push({ point, normal, uv });
        if (keyword === "f") polygon.push(points[point]!);
        if (corners.length % BATCH === 0) yield progress;
      }
      const put = (surface: Surface, entry: { point: number; normal: number; uv: number }): void => {
        const uv = entry.uv < 0 ? undefined : uvs[entry.uv];
        scene.corner(surface, `${entry.point},${entry.normal},${entry.uv}`, points[entry.point]!,
          entry.normal < 0 ? undefined : unit(normals[entry.normal]!), uv && textured ? [uv[0], 1 - uv[1]] : uv, pointColors[entry.point]);
      };
      if (keyword === "l") {
        if (corners.length < 2) throw damaged(number);
        const surface = scene.surface(part, material, LINES);
        for (let at = 0; at + 1 < corners.length; at++) {
          put(surface, { point: corners[at]!.point, normal: -1, uv: corners[at]!.uv });
          put(surface, { point: corners[at + 1]!.point, normal: -1, uv: corners[at + 1]!.uv });
          if ((at + 1) % BATCH === 0) yield progress;
        }
      } else {
        if (corners.length < 3) throw damaged(number);
        const faces = polygon.length === 3 ? SINGLE_TRIANGLE : yield* triangles(polygon, progress);
        if (faces === null) throw damaged(number);
        const surface = scene.surface(part, material, TRIANGLES);
        for (const [index, face] of faces.entries()) {
          for (const at of face) put(surface, corners[at]!);
          if ((index + 1) % BATCH === 0) yield progress;
        }
      }
    }
  }
  const tail = held.trimStart();
  if (tail !== "" && !tail.startsWith("#")) throw damaged();
  return scene;
}
/** 🖌️ Emits the geometry and authored appearance of an explicitly resolved OBJ selection. */
export function* modelPreparedObjSetStepsV1(model: PreparedObjSetV1, maximumBytes: number, sources?: readonly ObjSourceV1[]): Steps<Uint8Array<ArrayBuffer>> {
  if (model.primary.length > maximumBytes) throw new ModelFault("too-large");
  const scene = yield* readObj(model.primary, maximumBytes, model.materials);
  return yield* scene.write(sources);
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
  for (const point of [a, b, c]) scene.corner(surface, bitKey(point), point, undefined);
  return true;
}

function* readStl(bytes: Uint8Array, maximumBytes: number): Steps<Scene> {
  const scene = new Scene(maximumBytes);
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

function* readPly(bytes: Uint8Array, maximumBytes: number): Steps<Scene> {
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
  const points: Vector[] = [], normals: Vector[] = [], colors: Vector[] = [], faces: number[][] = [], edges: [number, number][] = [];
  const rows = elements.reduce((count, element) => count + element.rows, 0);
  if (rows > data.length) throw damaged();
  let row = 0;
  for (const element of elements) {
    if (element.rows > 0 && element.properties.length === 0) throw damaged();
    const rgb = element.name === "vertex" && ["red", "green", "blue"].every((name) => { const matches = element.properties.filter((property) => property.name === name); return matches.length === 1 && matches[0]!.count === undefined && matches[0]!.kind[1] === KINDS.uchar![1]; });
    for (let number = 0; number < element.rows; number++) {
      if (row % BATCH === 0) yield (0.4 * row) / rows;
      const scalars = new Map<string, number>();
      let corners: number[] | undefined;
      for (const property of element.properties) {
        if (property.count === undefined) {
          scalars.set(property.name, value(property.kind));
          continue;
        }
        const count = value(property.count);
        if (!(count >= 0 && count <= data.length)) throw damaged();
        const keep = element.name === "face" && (property.name === "vertex_indices" || property.name === "vertex_index");
        const values: number[] | undefined = keep ? [] : undefined;
        const length = Math.trunc(count);
        for (let at = 0; at < length; at++) {
          if (at > 0 && at % BATCH === 0) yield (0.4 * row) / rows;
          const item = value(property.kind);
          if (values !== undefined) values.push(item);
        }
        if (values !== undefined) corners = values;
      }
      const triple = (x: string, y: string, z: string): Vector | undefined => (scalars.has(x) && scalars.has(y) && scalars.has(z) ? fromZUp(scalars.get(x)!, scalars.get(y)!, scalars.get(z)!, 1) : undefined);
      if (element.name === "vertex") {
        const point = triple("x", "y", "z"), normal = triple("nx", "ny", "nz");
        if (point === undefined) throw damaged();
        points.push(point);
        const directed = normal && unit(normal);
        if (directed !== undefined) normals.push(directed);
        if (rgb) {
          const channels = ["red", "green", "blue"].map((name) => scalars.get(name)!);
          if (channels.some((value) => !Number.isInteger(value) || value < 0 || value > 255)) throw damaged();
          colors.push(channels.map((value) => { const c = value / 255; return Math.fround(c < 0.04045 ? c * 0.0773993808 : Math.pow(c * 0.9478672986 + 0.0521327014, 2.4)); }) as Vector);
        }
      } else if (element.name === "face") {
        if (corners === undefined) throw damaged();
        faces.push(corners);
      } else if (element.name === "edge") {
        const from = scalars.get("vertex1"), to = scalars.get("vertex2");
        if (from === undefined || to === undefined) throw damaged();
        edges.push([from, to]);
      }
      row++;
    }
  }
  const index = (value: number): number => {
    if (!(value >= 0 && Number.isInteger(value) && value < points.length)) throw damaged();
    return value;
  };
  const smooth = normals.length === points.length;
  const scene = new Scene(maximumBytes);
  const put = (surface: Surface, point: number): void => scene.corner(surface, String(point), points[point]!, smooth ? normals[point] : undefined, undefined, colors.length === points.length ? colors[point] : undefined);
  for (let number = 0; number < faces.length; number++) {
    const progress = 0.4 + (0.3 * number) / faces.length;
    if (number % BATCH === 0) yield progress;
    const face: number[] = [], polygon: FacePoint[] = [];
    for (const raw of faces[number]!) {
      const point = index(raw);
      face.push(point);
      polygon.push(points[point]!);
      if (face.length % BATCH === 0) yield progress;
    }
    if (face.length < 3) throw damaged();
    const surface = scene.surface("", 0, TRIANGLES);
    const split = polygon.length === 3 ? SINGLE_TRIANGLE : yield* triangles(polygon, progress);
    if (split === null) throw damaged();
    for (const [index, triangle] of split.entries()) {
      for (const at of triangle) put(surface, face[at]!);
      if ((index + 1) % BATCH === 0) yield progress;
    }
  }
  for (const [edge, [from, to]] of edges.entries()) {
    if (edge % BATCH === 0) yield 0.7;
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
    if (bytes.length > maximumBytes) throw new ModelFault("too-large");
    const { document, binary, binaryOffset } = readGlb(bytes);
    yield 0.5;
    yield* checkDocumentParts(document, binary, maximumBytes, [bytes.subarray(binaryOffset, binaryOffset + binary)]);
    return bytes;
  }
  if (format === "gltf") return yield* packGltf(bytes, dataUri, maximumBytes);
  const scene = yield* { obj: readObj, stl: readStl, ply: readPly }[format](bytes, maximumBytes);
  return yield* scene.write();
}
