/** 📦️ Layered project files with first-party compression. */
import { BLENDS, Layer, type Document, type LayerProps, PROPS } from "./doc.ts";
import schema from "./project.schema.json" with { type: "json" };

export const EXTENSION = ".semio-raster";
const MAGIC = "SRP2";
type LayerHeader = LayerProps & { id: number; width: number; height: number; pixels: number; mask: number };
type Header = { schema: string; width: number; height: number; active: number; layers: LayerHeader[] };

const pipe = async (data: Uint8Array<ArrayBuffer> | Blob, transform: CompressionStream | DecompressionStream) => new Uint8Array(await new Response((data instanceof Blob ? data : new Blob([data])).stream().pipeThrough(transform)).arrayBuffer());

function validHeader(value: Header): boolean {
  const side = (n: unknown) => Number.isInteger(n) && (n as number) >= 1 && (n as number) <= 16384;
  return value?.schema === schema.$id && side(value.width) && side(value.height) && value.width * value.height <= 16 * 1024 * 1024 && Array.isArray(value.layers) && value.layers.length >= 1 && value.layers.length <= 256 && Number.isInteger(value.active) && value.active >= 0 && value.active < value.layers.length && value.layers.every(l => typeof l.name === "string" && ["pixels", "text", "shape", "group", "adjustment"].includes(l.kind) && typeof l.visible === "boolean" && l.opacity >= 0 && l.opacity <= 1 && BLENDS.includes(l.blend) && Number.isInteger(l.x) && Number.isInteger(l.y) && Number.isInteger(l.width) && Number.isInteger(l.height) && l.width >= 0 && l.height >= 0 && l.width * l.height <= 64 * 1024 * 1024 && Number.isInteger(l.pixels) && Number.isInteger(l.mask));
}

export type Packed = LayerProps & { id: number; width: number; height: number; data: Uint8ClampedArray<ArrayBuffer>; mask: Uint8Array<ArrayBuffer> | null };
export type Project = { width: number; height: number; active: number; layers: Packed[] };

export function pack(doc: Document): Project {
  const state = doc.snapshot();
  return { width: state.width, height: state.height, active: state.active, layers: state.layers.map(({ layer, ...rest }) => ({ ...rest, id: layer.id })) };
}
export function unpack(project: Project): { width: number; height: number; active: number; layers: Layer[] } {
  const layers = project.layers.map(l => {
    const layer = new Layer(l.name, 0, 0, undefined, l.id);
    for (const key of PROPS) (layer as unknown as Record<string, unknown>)[key] = l[key];
    layer.replace(l.data, l.width, l.height, l.mask);
    return layer;
  });
  return { width: project.width, height: project.height, active: project.active, layers };
}

export async function encodeProject(project: Project, progress: (done: number) => void): Promise<Blob> {
  const chunks: Uint8Array<ArrayBuffer>[] = [];
  const layers: LayerHeader[] = [];
  for (const [i, l] of project.layers.entries()) {
    const pixels = await pipe(new Uint8Array(l.data.buffer), new CompressionStream("deflate-raw"));
    const mask = l.mask ? await pipe(l.mask, new CompressionStream("deflate-raw")) : null;
    chunks.push(pixels, ...(mask ? [mask] : []));
    layers.push({ ...(Object.fromEntries(PROPS.map(key => [key, l[key]])) as LayerProps), id: l.id, width: l.width, height: l.height, pixels: pixels.length, mask: mask?.length ?? 0 });
    progress((i + 1) / project.layers.length);
  }
  const header = new TextEncoder().encode(JSON.stringify({ schema: schema.$id, width: project.width, height: project.height, active: project.active, layers } satisfies Header));
  const length = new DataView(new ArrayBuffer(4));
  length.setUint32(0, header.length, true);
  return new Blob([MAGIC, length, header, ...chunks], { type: "application/octet-stream" });
}

export async function decodeProject(blob: Blob): Promise<Project> {
  const prefix = new Uint8Array(await blob.slice(0, 8).arrayBuffer());
  if (new TextDecoder().decode(prefix.subarray(0, 4)) !== MAGIC) throw new Error("not a project");
  let offset = 8 + new DataView(prefix.buffer).getUint32(4, true);
  const header = JSON.parse(await blob.slice(8, offset).text()) as Header;
  if (!validHeader(header)) throw new Error("invalid project header");
  const read = async (length: number, size: number) => {
    const data = await pipe(blob.slice(offset, (offset += length)), new DecompressionStream("deflate-raw"));
    if (data.length !== size) throw new Error("truncated project");
    return data;
  };
  const layers: Packed[] = [];
  for (const l of header.layers) {
    const pixels = await read(l.pixels, l.width * l.height * 4);
    const mask = l.mask ? await read(l.mask, l.width * l.height) : null;
    layers.push({ ...(Object.fromEntries(PROPS.map(key => [key, l[key]])) as LayerProps), id: l.id, width: l.width, height: l.height, data: new Uint8ClampedArray(pixels.buffer), mask });
  }
  return { width: header.width, height: header.height, active: header.active, layers };
}
