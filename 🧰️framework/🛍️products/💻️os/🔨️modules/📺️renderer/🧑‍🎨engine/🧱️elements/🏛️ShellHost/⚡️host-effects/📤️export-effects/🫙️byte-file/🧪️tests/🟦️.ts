/** 🧪️ A mesh of realistic size through the browser host's stored route: converted, kept as a byte file, read back and
 * downloaded, with Three.js as the independent reader of both the picked file and the downloaded GLB. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import { Box3, BoxGeometry, BufferGeometry, Float32BufferAttribute, Mesh, type Object3D, PlaneGeometry, Vector3 } from "three";
import { GLTFExporter } from "three/examples/jsm/exporters/GLTFExporter.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { createByteFileStagingV1 } from "../../../../../🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts";
import { modelFilesV1 } from "../../../../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { deliverByteFileDownloadV1 } from "../🟦️.ts";

type Format = { extension: string; metresPerUnit: number; zUp: boolean };
const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "🔣️.json"), "utf8")) as {
  abovebytes: number; maximumBytes: number; grid: number; formats: Format[]; refused: { name: string; text: string; statement: string }[];
};

function surface(): BufferGeometry {
  const plane = new PlaneGeometry(4, 2, fixture.grid, fixture.grid).toNonIndexed();
  const position = plane.getAttribute("position");
  for (let index = 0; index < position.count; index++) position.setZ(index, Math.sin(position.getX(index) * 3) * 0.25);
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(Float32Array.from(position.array), 3));
  return geometry;
}

async function written(extension: string): Promise<Uint8Array<ArrayBuffer>> {
  const geometry = surface();
  const position = geometry.getAttribute("position");
  const count = position.count;
  const corner = (index: number) => `${position.getX(index)} ${position.getY(index)} ${position.getZ(index)}`;
  const lines: string[] = [];
  if (extension === "obj") {
    for (let index = 0; index < count; index++) lines.push(`v ${corner(index)}`);
    for (let index = 0; index < count; index += 3) lines.push(`f ${index + 1} ${index + 2} ${index + 3}`);
  } else if (extension === "ply") {
    lines.push("ply", "format ascii 1.0", `element vertex ${count}`, "property float x", "property float y", "property float z", `element face ${count / 3}`, "property list uchar int vertex_indices", "end_header");
    for (let index = 0; index < count; index++) lines.push(corner(index));
    for (let index = 0; index < count; index += 3) lines.push(`3 ${index} ${index + 1} ${index + 2}`);
  } else if (extension === "stl") {
    lines.push("solid surface");
    for (let index = 0; index < count; index += 3) lines.push("facet normal 0 0 1", "outer loop", `vertex ${corner(index)}`, `vertex ${corner(index + 1)}`, `vertex ${corner(index + 2)}`, "endloop", "endfacet");
    lines.push("endsolid surface");
  } else {
    const dense = new Mesh(new BoxGeometry(2, 3, 4, 200, 200, 200));
    Object.assign(globalThis, { FileReader: globalThis.FileReader ?? class { result: ArrayBuffer | null = null; onloadend: (() => void) | null = null; readAsArrayBuffer(blob: Blob) { void blob.arrayBuffer().then((buffer) => { this.result = buffer; this.onloadend?.(); }); } } });
    return new Uint8Array((await new GLTFExporter().parseAsync(dense, { binary: true })) as ArrayBuffer);
  }
  return new TextEncoder().encode(lines.join("\n") + "\n");
}

async function gltfScene(bytes: ArrayBuffer): Promise<Object3D> {
  return (await new GLTFLoader().parseAsync(bytes, "")).scene;
}

async function reference(extension: string, bytes: Uint8Array<ArrayBuffer>): Promise<Object3D> {
  const text = () => new TextDecoder().decode(bytes);
  if (extension === "obj") return new OBJLoader().parse(text());
  if (extension === "stl") return new Mesh(new STLLoader().parse(bytes.buffer));
  if (extension === "ply") return new Mesh(new PLYLoader().parse(bytes.buffer));
  return gltfScene(bytes.buffer);
}

function measured(object: Object3D): { triangles: number; size: number[] } {
  let triangles = 0;
  object.updateMatrixWorld(true);
  object.traverse((child) => {
    const geometry = (child as Mesh).geometry;
    if (geometry) triangles += (geometry.index ?? geometry.getAttribute("position")).count / 3;
  });
  return { triangles, size: new Box3().setFromObject(object).getSize(new Vector3()).toArray() };
}

function device() {
  const blobs = new Map<string, Uint8Array>();
  return {
    blobs,
    pin: async (_holder: string, rows: readonly { hash: string; bytes: Uint8Array }[]) => { for (const row of rows) blobs.set(row.hash, row.bytes.slice()); },
    acknowledge: async () => ({ retained: false }),
  };
}

const control = () => ({ signal: new AbortController().signal, progress: () => {} });

describe("stored mesh route", () => {
  for (const format of fixture.formats) {
    it(`keeps a large ${format.extension} beside the document and downloads the same surfaces`, async () => {
      const source = await written(format.extension);
      expect(source.length).toBeGreaterThan(fixture.abovebytes);
      expect(source.length).toBeLessThanOrEqual(fixture.maximumBytes);
      console.info(format.extension, "source bytes", source.length);
      const steps: number[] = [];
      const [model] = await modelFilesV1([new File([source], `part.${format.extension}`)], fixture.abovebytes, fixture.maximumBytes, { signal: control().signal, progress: (done, total) => steps.push(done / total) });
      const store = device();
      const staging = createByteFileStagingV1(store as unknown as Parameters<typeof createByteFileStagingV1>[0]);
      const url = await staging.keep((model as { file: File }).file, control());
      expect(url.startsWith("semio-blob:")).toBe(true);
      let downloaded: Blob | undefined;
      const read: number[] = [];
      const length = await deliverByteFileDownloadV1(url, "model/gltf-binary", {
        load: async (hash) => store.blobs.get(hash), signal: control().signal, progress: (done, total) => read.push(done / total), deliver: (file) => { downloaded = file; },
      });
      expect(downloaded!.size).toBe(length);
      expect(read.at(-1)).toBe(1);
      const expected = measured(await reference(format.extension, source));
      const actual = measured(await gltfScene(await downloaded!.arrayBuffer()));
      expect(actual.triangles).toBe(expected.triangles);
      const [x, y, z] = expected.size.map((axis) => axis * format.metresPerUnit) as [number, number, number];
      (format.zUp ? [x, z, y] : [x, y, z]).forEach((axis, index) => expect(actual.size[index]!).toBeCloseTo(axis, 5));
    }, 120_000);
  }

  for (const row of fixture.refused) {
    it(`states why ${row.name} is not stored`, async () => {
      const bytes = new TextEncoder().encode(row.text.padEnd(64, row.statement === "malformed" ? "\0" : "\n"));
      const [model] = await modelFilesV1([new File([bytes], row.name)], 0, fixture.maximumBytes, control());
      expect((model as { refusal: string }).refusal.split(":").slice(0, 2).join(":")).toStartWith(`semio-refused:${row.statement}`);
    });
  }

  it("refuses a GLB whose framing is damaged, whatever its size", async () => {
    const whole = await written("glb");
    const damage: readonly ((bytes: Uint8Array<ArrayBuffer>) => Uint8Array<ArrayBuffer>)[] = [
      (bytes) => (bytes.set(new TextEncoder().encode("BIN\0"), 16), bytes),
      (bytes) => bytes.slice(0, bytes.length - 4),
      (bytes) => (new DataView(bytes.buffer).setUint32(4, 1, true), bytes),
    ];
    for (const broken of damage) {
      const [model] = await modelFilesV1([new File([broken(whole.slice())], "part.glb")], fixture.abovebytes, fixture.maximumBytes, control());
      expect((model as { refusal: string }).refusal).toStartWith("semio-refused:malformed");
    }
  }, 120_000);

  it("delivers nothing when a stored blob was altered", async () => {
    const store = device();
    const staging = createByteFileStagingV1(store as unknown as Parameters<typeof createByteFileStagingV1>[0]);
    const url = await staging.keep(new Blob([new Uint8Array(200_000).fill(7)]), control());
    let delivered = 0;
    const load = async (hash: string) => {
      const bytes = store.blobs.get(hash)!.slice();
      bytes[bytes.length - 1]! ^= 1;
      return bytes;
    };
    await expect(deliverByteFileDownloadV1(url, "model/gltf-binary", { load, ...control(), deliver: () => { delivered++; } })).rejects.toThrow();
    expect(delivered).toBe(0);
  });

  it("downloads a mesh the page publishes and delivers nothing when the page has none", async () => {
    const url = "/mesh/🧊️hexagonal-cut-concrete-forest-left.glb";
    const source = await written("glb");
    let delivered: Blob | undefined;
    const load = async () => undefined;
    const length = await deliverByteFileDownloadV1(url, "model/gltf-binary", { load, ...control(), deliver: (file) => { delivered = file; }, request: async () => new Response(source) });
    expect(length).toBe(source.length);
    expect(measured(await gltfScene(await delivered!.arrayBuffer())).triangles).toBe(measured(await reference("glb", source)).triangles);
    delivered = undefined;
    await expect(deliverByteFileDownloadV1(url, "model/gltf-binary", { load, ...control(), deliver: (file) => { delivered = file; }, request: async () => new Response("", { status: 404 }) })).rejects.toThrow("byte-file-download.page-mesh-unavailable");
    expect(delivered).toBeUndefined();
  });

  it("delivers nothing when cancelled or when a blob is missing", async () => {
    const store = device();
    const staging = createByteFileStagingV1(store as unknown as Parameters<typeof createByteFileStagingV1>[0]);
    const url = await staging.keep(new Blob([new Uint8Array(200_000).fill(7)]), control());
    const cancel = new AbortController();
    let delivered = 0;
    const deliver = () => { delivered++; };
    await expect(deliverByteFileDownloadV1(url, "model/gltf-binary", { load: async (hash) => { cancel.abort(); return store.blobs.get(hash); }, signal: cancel.signal, progress: () => {}, deliver })).rejects.toThrow();
    await expect(deliverByteFileDownloadV1(url, "model/gltf-binary", { load: async () => undefined, ...control(), deliver })).rejects.toThrow();
    await expect(deliverByteFileDownloadV1("semio-blob:nope", "model/gltf-binary", { load: async () => undefined, ...control(), deliver })).rejects.toThrow("byte-file-download.invalid-reference");
    expect(delivered).toBe(0);
  });
});
