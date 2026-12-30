/** 🧪️ The mesh files the browser writes from a parts list, every one read back by Three.js and compared with what Three.js makes
 * of the same sources under the same poses. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";
import { describe, expect, it } from "bun:test";
import { Document, NodeIO, TextureInfo } from "@gltf-transform/core";
import { EXTMeshGPUInstancing, KHRLightsPunctual, KHRMaterialsVariants, KHRTextureTransform, type InstancedMesh, type Light, type MappingList, type Transform } from "@gltf-transform/extensions";
import indexedExtensions from "./indexed-extensions.json";
import { Box3, BoxGeometry, Group, Mesh, MeshStandardMaterial, type Object3D, PlaneGeometry, Quaternion, Vector3 } from "three";
import { GLTFExporter } from "three/examples/jsm/exporters/GLTFExporter.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { applyDownloadMediaExportEffect } from "../../🟦️.ts";
import { decodeMeshPartsV1, type MeshFormatV1, type MeshPartV1, writeMeshPartsV1 } from "../🟦️.ts";
import { modelGltfFileSetStepsV1 } from "../../../../../🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";
import { MESH_PARTS_MEDIA_TYPE, MeshPartFaultV1 } from "../📋️contract.ts";

type Row = Omit<MeshPartV1, "url"> & { source: string };
const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "🔣️.json"), "utf8")) as {
  largeSegments: number; largeTriangles: number; parts: Record<string, { box: [number, number, number] }>;
  cases: { id: string; parts: Row[] }[]; formats: { format: MeshFormatV1; zUp: boolean; unitsPerMetre: number; named: boolean }[];
};

Object.assign(globalThis, {
  ProgressEvent: globalThis.ProgressEvent ?? class extends Event {},
  FileReader: globalThis.FileReader ?? class { result: ArrayBuffer | string | null = null; onloadend: (() => void) | null = null; readAsArrayBuffer(blob: Blob) { void blob.arrayBuffer().then((buffer) => { this.result = buffer; this.onloadend?.(); }); } },
});

const glb = async (object: Object3D) => new Uint8Array((await new GLTFExporter().parseAsync(object, { binary: true })) as ArrayBuffer);
const scene = async (bytes: ArrayBuffer | string) => (await new GLTFLoader().parseAsync(bytes, "")).scene;
const authoredTextureFile = new URL("../../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-texture.json", import.meta.url);
const sources = new Map<string, Uint8Array>();
for (const [name, { box }] of Object.entries(fixture.parts)) sources.set(name, await glb(new Mesh(new BoxGeometry(...box).translate(box[0] / 2, box[1] / 2, box[2] / 2), new MeshStandardMaterial({ name: `${name}-surface` }))));
const read = async (url: string) => {
  const found = sources.get(url);
  if (!found) throw new Error("missing");
  return found;
};
const paint = { surface: "#808080", edge: "#1a1a1a" };
const control = () => ({ signal: new AbortController().signal, progress: () => {}, paint });

/** 🖼️ The RGBA pixels of an unfiltered PNG the writer made. */
async function picture(file: Blob) {
  const bytes = Buffer.from(await file.arrayBuffer());
  const width = bytes.readUInt32BE(16), height = bytes.readUInt32BE(20);
  const rows = inflateSync(bytes.subarray(41, 41 + bytes.readUInt32BE(33)));
  expect(rows.length).toBe((width * 4 + 1) * height);
  const at = (x: number, y: number) => [...rows.subarray(y * (width * 4 + 1) + 1 + x * 4, y * (width * 4 + 1) + 5 + x * 4)] as [number, number, number, number];
  return { width, height, at };
}
const planned = (format: MeshFormatV1, rows: readonly Row[]) => decodeMeshPartsV1(JSON.stringify({ version: 1, format, parts: rows.map(({ source, ...row }) => ({ ...row, url: source })) }));

function measured(object: Object3D): { triangles: number; low: number[]; high: number[] } {
  let triangles = 0;
  object.updateMatrixWorld(true);
  object.traverse((child) => {
    const geometry = (child as Mesh).geometry;
    if (geometry) triangles += (geometry.index ?? geometry.getAttribute("position")).count / 3;
  });
  const box = new Box3().setFromObject(object, true);
  return { triangles, low: box.min.toArray(), high: box.max.toArray() };
}

async function expected(rows: readonly Row[]): Promise<Group> {
  const group = new Group();
  for (const row of rows) {
    const part = await scene(sources.get(row.source)!.slice().buffer);
    const [x, y, z] = row.translation, [qx, qy, qz, qw] = row.rotation, [sx, sy, sz] = row.scale;
    part.position.copy(new Vector3(x, z, -y));
    part.quaternion.copy(new Quaternion(qx, qz, -qy, qw));
    part.scale.set(sx, sz, sy);
    group.add(part);
  }
  return group;
}

async function written(format: MeshFormatV1, file: Blob): Promise<Object3D> {
  if (format === "glb") return scene(await file.arrayBuffer());
  if (format === "gltf") return scene(await file.text());
  if (format === "obj") return new OBJLoader().parse(await file.text());
  return new Mesh(format === "stl" ? new STLLoader().parse(await file.arrayBuffer()) : new PLYLoader().parse(await file.arrayBuffer()));
}

describe("mesh parts", () => {
  for (const row of fixture.cases) {
    for (const { format, zUp, unitsPerMetre, named } of fixture.formats) {
      it(`writes ${row.id} as ${format}`, async () => {
        const file = await writeMeshPartsV1(planned(format, row.parts), { read, ...control() });
        const object = await written(format, file);
        const actual = measured(object), want = measured(await expected(row.parts));
        expect(actual.triangles).toBe(want.triangles);
        const back = ([x, y, z]: number[]) => [x! / unitsPerMetre, y! / unitsPerMetre, z! / unitsPerMetre];
        const corners = zUp ? [[want.low[0]!, -want.high[2]!, want.low[1]!], [want.high[0]!, -want.low[2]!, want.high[1]!]] : [want.low, want.high];
        back(actual.low).forEach((value, axis) => expect(value).toBeCloseTo(corners[0]![axis]!, 4));
        back(actual.high).forEach((value, axis) => expect(value).toBeCloseTo(corners[1]![axis]!, 4));
        if (named && !(format === "glb" && row.parts.length === 1)) {
          const names: string[] = [];
          object.traverse((child) => void names.push(child.name));
          for (const part of row.parts) expect(names.some((name) => name.startsWith(part.name))).toBe(true);
        }
      });
    }
  }

  it("hands a single unposed GLB over byte for byte", async () => {
    const file = await writeMeshPartsV1(planned("glb", fixture.cases[0]!.parts), { read, ...control() });
    expect(new Uint8Array(await file.arrayBuffer())).toEqual(Uint8Array.from(sources.get("box")!));
  });

  it("exports the held textured GLB exactly with its authored sampler and UVs", async () => {
    const fixture = JSON.parse(readFileSync(authoredTextureFile, "utf8"));
    const document = structuredClone(fixture.document);
    document.samplers = [{ wrapS: 33071, wrapT: 33071 }];
    document.textures[0].sampler = 0;
    const steps = modelGltfFileSetStepsV1([{ name: "model.gltf", bytes: new TextEncoder().encode(JSON.stringify(document)) }, ...fixture.resources.map((resource: { path: string; bytes: number[] }) => ({ name: resource.path, bytes: Uint8Array.from(resource.bytes) }))], 1_000_000);
    let next = steps.next();
    while (!next.done) next = steps.next();
    const original = next.value, calls: string[] = [];
    const rows: Row[] = [{ name: "textured", source: "held-reference", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }];
    const file = await writeMeshPartsV1(planned("glb", rows), { ...control(), read: async (url) => { calls.push(url); return original; } });
    const output = new Uint8Array(await file.arrayBuffer());
    expect(calls).toEqual(["held-reference"]);
    expect(output).toEqual(original);
    const view = new DataView(output.buffer), length = view.getUint32(12, true);
    const exported = JSON.parse(new TextDecoder().decode(output.subarray(20, 20 + length)));
    expect(exported.samplers[exported.textures[0].sampler]).toEqual({ wrapS: 33071, wrapT: 33071 });
    expect(exported.meshes[0].primitives[0].attributes.TEXCOORD_0).toBe(document.meshes[0].primitives[0].attributes.TEXCOORD_0);
  });

  for (const format of ["glb", "gltf"] as const) {
    it(`preserves each part's instances, lights, material variants and metadata as ${format}`, async () => {
      const io = new NodeIO().registerExtensions([EXTMeshGPUInstancing, KHRLightsPunctual, KHRMaterialsVariants, KHRTextureTransform]);
      const textureFixture = JSON.parse(readFileSync(authoredTextureFile, "utf8")) as { resources: { path: string; bytes: number[] }[] };
      const png = Uint8Array.from(textureFixture.resources.find(({ path }) => path.endsWith(".png"))!.bytes);
      const inputs = new Map<string, Uint8Array>();
      const rows: Row[] = [];
      for (const [index, input] of indexedExtensions.parts.entries()) {
        const { name, instances, intensity, wrap, offset, variant, metadataIndex } = input;
        const doc = new Document();
        const buffer = doc.createBuffer();
        const accessor = (type: "VEC2" | "VEC3", values: number[]) =>
          doc.createAccessor().setType(type).setArray(Float32Array.from(values)).setBuffer(buffer);
        const wrapMode = Object.values(TextureInfo.WrapMode).find(mode => mode === wrap);
        if (wrapMode === undefined || offset.length !== 2) throw new Error("invalid indexed material fixture");
        const transform = doc.createExtension(KHRTextureTransform).createTransform().setOffset([offset[0]!, offset[1]!]);
        const image = doc.createTexture(name).setMimeType("image/png").setImage(png);
        const material = doc.createMaterial(name).setBaseColorTexture(image).setExtras({ applicationTexture: { index: metadataIndex } });
        material.getBaseColorTextureInfo()!.setTexCoord(1).setWrapS(wrapMode).setExtension(KHRTextureTransform.EXTENSION_NAME, transform);
        const variants = doc.createExtension(KHRMaterialsVariants);
        const alternate = doc.createMaterial(`${name} alternate`);
        const mapping = variants.createMapping().setMaterial(alternate).addVariant(variants.createVariant(variant));
        const primitive = doc.createPrimitive().setMaterial(material)
          .setAttribute("POSITION", accessor("VEC3", [0, 0, 0, 1, 0, 0, 0, 1, 0]))
          .setAttribute("TEXCOORD_0", accessor("VEC2", indexedExtensions.primaryUv))
          .setAttribute("TEXCOORD_1", accessor("VEC2", indexedExtensions.materialUv))
          .setExtension(KHRMaterialsVariants.EXTENSION_NAME, variants.createMappingList().addMapping(mapping));
        const instanced = doc.createExtension(EXTMeshGPUInstancing).setRequired(true).createInstancedMesh()
          .setAttribute("TRANSLATION", accessor("VEC3", instances.flat()));
        const mesh = doc.createNode(`${name} mesh`).setMesh(doc.createMesh().addPrimitive(primitive))
          .setExtension(EXTMeshGPUInstancing.EXTENSION_NAME, instanced);
        const light = doc.createExtension(KHRLightsPunctual).createLight(`${name} lamp`).setType("point").setIntensity(intensity);
        const lamp = doc.createNode(`${name} lamp`).setExtension(KHRLightsPunctual.EXTENSION_NAME, light);
        doc.createScene().addChild(mesh).addChild(lamp);
        inputs.set(name, await io.writeBinary(doc));
        rows.push({ name, source: name, translation: [index + 1, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] });
      }
      const file = await writeMeshPartsV1(planned(format, rows), { ...control(), read: async url => inputs.get(url)! });
      const result = format === "glb" ? await io.readBinary(new Uint8Array(await file.arrayBuffer()))
        : await io.readJSON({ json: JSON.parse(await file.text()), resources: {} });
      for (const { name, instances, intensity, wrap, offset, variant, metadataIndex } of indexedExtensions.parts) {
        const nodes = result.getRoot().listNodes();
        const mesh = nodes.find(node => node.getName() === `${name} mesh`)!;
        const lamp = nodes.find(node => node.getName() === `${name} lamp`)!;
        const actualInstances = mesh.getExtension<InstancedMesh>(EXTMeshGPUInstancing.EXTENSION_NAME)!;
        expect([...actualInstances.getAttribute("TRANSLATION")!.getArray()!]).toEqual(instances.flat());
        expect(lamp.getExtension<Light>(KHRLightsPunctual.EXTENSION_NAME)!.getIntensity()).toBe(intensity);
        const primitive = mesh.getMesh()!.listPrimitives()[0]!;
        const mapping = primitive.getExtension<MappingList>(KHRMaterialsVariants.EXTENSION_NAME)!.listMappings()[0]!;
        expect(mapping.listVariants()[0]?.getName()).toBe(variant);
        expect(mapping.getMaterial()?.getName()).toBe(`${name} alternate`);
        expect([...primitive.getAttribute("TEXCOORD_1")!.getArray()!]).toEqual(indexedExtensions.materialUv);
        const material = primitive.getMaterial()!;
        expect(material.getExtras()).toEqual({ applicationTexture: { index: metadataIndex } });
        const info = material.getBaseColorTextureInfo()!;
        expect(info.getTexCoord()).toBe(1);
        expect(Number(info.getWrapS())).toBe(wrap);
        expect(Array.from(info.getExtension<Transform>(KHRTextureTransform.EXTENSION_NAME)!.getOffset())).toEqual(offset);
      }
    });
  }

  it("paints a black unauthored material as the theme surface, lit from above, outlined and smoothed on a transparent ground", async () => {
    sources.set("unpainted", await glb(new Mesh(new BoxGeometry(4, 4, 4), new MeshStandardMaterial({ color: 0x000000, metalness: 1, roughness: 1 }))));
    const rows = [{ name: "block", source: "unpainted", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }] as Row[];
    const { width, height, at } = await picture(await writeMeshPartsV1(planned("png", rows), { read, ...control() }));
    expect(Math.max(width, height)).toBeGreaterThanOrEqual(1600);
    expect(at(0, 0)[3]).toBe(0);
    const counted = new Map<string, number>();
    let drawn = 0, soft = 0, ink = 0;
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const [r, g, b, a] = at(x, y);
        if (a === 0) continue;
        if (a < 255) soft++;
        drawn++;
        if (r === 0x1a && g === 0x1a && b === 0x1a) ink++;
        else if (a === 255) counted.set(`${r},${g},${b}`, (counted.get(`${r},${g},${b}`) ?? 0) + 1);
      }
    }
    const faces = [...counted].filter(([, count]) => count > drawn / 10).map(([color]) => Number(color.split(",")[0]));
    expect(faces.length).toBe(3);
    expect(new Set(faces).size).toBe(3);
    expect(ink).toBeGreaterThan(1000);
    expect(soft).toBeGreaterThan(100);
    let first = 0;
    while (at(width / 2, first)[3] === 0) first++;
    expect(at(width / 2 + 40, first + 120)[0]).toBe(Math.max(...faces));
  });

  it("keeps an authored colour", async () => {
    sources.set("red", await glb(new Mesh(new BoxGeometry(1, 1, 1), new MeshStandardMaterial({ color: 0xff0000, metalness: 0 }))));
    const rows = [{ name: "block", source: "red", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }] as Row[];
    const { width, height, at } = await picture(await writeMeshPartsV1(planned("png", rows), { read, ...control() }));
    const [r, g, b] = at(width / 2 + 200, height / 2 + 100);
    expect(r).toBeGreaterThan(60);
    expect(Math.max(g, b)).toBeLessThan(r / 3);
  });

  for (const { format } of [...fixture.formats, { format: "png" as const }]) {
    it(`writes ${fixture.largeTriangles} triangles as ${format} in slices`, async () => {
      const plane = new PlaneGeometry(4, 2, fixture.largeSegments, fixture.largeSegments);
      sources.set("large", sources.get("large") ?? (await glb(new Mesh(plane, new MeshStandardMaterial()))));
      const steps: number[] = [];
      const parts = [{ name: "large", source: "large", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [2, 1, 1] }] as Row[];
      const file = await writeMeshPartsV1(planned(format, parts), { read, signal: control().signal, progress: (completed, total) => steps.push(completed / total), paint });
      expect(steps.at(-1)).toBe(1);
      expect(steps).toEqual([...steps].sort((left, right) => left - right));
      if (format !== "png") expect(measured(await written(format, file)).triangles).toBe(fixture.largeTriangles);
    }, 120_000);
  }

  it("stops a picture when cancelled", async () => {
    const cancel = new AbortController();
    const running = writeMeshPartsV1(planned("png", [{ name: "large", source: "large", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }]), { read, signal: cancel.signal, progress: () => cancel.abort(), paint });
    await expect(running).rejects.toThrow("abort");
  });

  it("stops when cancelled", async () => {
    const cancel = new AbortController();
    const running = writeMeshPartsV1(planned("obj", [{ name: "large", source: "large", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }]), { read, signal: cancel.signal, progress: () => cancel.abort(), paint });
    await expect(running).rejects.toThrow("abort");
  });

  it("names the part whose geometry is missing or damaged and writes nothing", async () => {
    sources.set("damaged", new TextEncoder().encode("glTF but nothing else at all"));
    for (const source of ["gone", "damaged"]) {
      for (const format of ["glb", "obj"] as const) {
        const rows = [...fixture.cases[0]!.parts, { ...fixture.cases[0]!.parts[0]!, name: "Tower roof", source }];
        const failure = await writeMeshPartsV1(planned(format, rows), { read, ...control() }).then(() => undefined, (error: unknown) => error);
        expect(failure).toBeInstanceOf(MeshPartFaultV1);
        expect((failure as MeshPartFaultV1).part).toBe("Tower roof");
      }
    }
    expect(() => decodeMeshPartsV1(JSON.stringify({ version: 1, format: "exe", parts: [] }))).toThrow("mesh-parts.invalid-plan");
  });

  it("takes the parts list from an inline or a segmented export and says in the person's language which part is missing", async () => {
    const plan = JSON.stringify({ version: 1, format: "obj", parts: [{ name: "Tower roof", url: "data:model/gltf-binary;base64,AAAA", translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }] });
    for (const [locale, words] of [["en", "Nothing was exported: the geometry of “Tower roof” is missing or unreadable."], ["de", "Nichts wurde exportiert: Die Geometrie von „Tower roof“ fehlt oder ist unlesbar."]]) {
      for (const segmented of [false, true]) {
        const told: string[] = [];
        let finished = 0;
        const pages = [new TextEncoder().encode(plan)];
        await applyDownloadMediaExportEffect({
          segmentedDownloadAbortRef: { current: new AbortController() },
          uiLocaleRef: { current: locale },
          showTransientNoticeRef: { current: (text: string) => void told.push(text) },
          isCurrentEffectOwner: () => true,
          documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => { finished++; } }) } },
          effect: { downloadMediaExport: { filename: "block.obj", mimeType: MESH_PARTS_MEDIA_TYPE, ...(segmented ? { encoding: "semio-segmented-handle-v1:identity", data: "7" } : { encoding: "utf-8", data: plan }) } },
          baseSession: { pluginId: "block", instanceId: 1 },
          effectOwner: { plugin: { takeSegmentedDownloadChunk: async () => pages.shift() } },
        } as unknown as Parameters<typeof applyDownloadMediaExportEffect>[0]);
        expect(told).toEqual([words!]);
        expect(finished).toBe(1);
      }
    }
  });

  it("logs no error when the person cancels an export and still logs a real one", async () => {
    const rows = [{ name: "box", url: "data:model/gltf-binary;base64," + Buffer.from(sources.get("box")!).toString("base64"), translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }];
    const plan = JSON.stringify({ version: 1, format: "obj", parts: rows });
    const logged: unknown[][] = [];
    const kept = console.error;
    console.error = (...entry: unknown[]) => void logged.push(entry);
    try {
      for (const failure of ["cancel", "real"] as const) {
        const cancel = new AbortController(), told: string[] = [];
        await applyDownloadMediaExportEffect({
          segmentedDownloadAbortRef: { current: new AbortController() },
          uiLocaleRef: { current: "en" },
          showTransientNoticeRef: { current: (text: string) => void told.push(text) },
          isCurrentEffectOwner: () => true,
          documentTransferRef: { current: { trackDocumentTransfer: () => {
            if (failure === "cancel") cancel.abort();
            return { signal: cancel.signal, progress: () => {}, finish: () => {} };
          } } },
          effect: { downloadMediaExport: { filename: "block.obj", mimeType: MESH_PARTS_MEDIA_TYPE, encoding: "utf-8", data: failure === "cancel" ? plan : "not a parts list" } },
          baseSession: { pluginId: "block", instanceId: 1 },
          effectOwner: { plugin: null },
        } as unknown as Parameters<typeof applyDownloadMediaExportEffect>[0]);
        expect(told).toHaveLength(1);
        expect(logged.length).toBe(failure === "cancel" ? 0 : 1);
        expect(String(logged[0]?.[0] ?? "")).not.toContain("DEBUG");
      }
    } finally {
      console.error = kept;
    }
  });
});

